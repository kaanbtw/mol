//! Child processes in a new session, with a timeout.
//! Scratch directories are removed on drop. The `mol` binary also installs a
//! SIGINT/SIGTERM handler that SIGTERMs those groups, then SIGKILLs them, then
//! exits 130.

use std::ffi::c_void;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{Mutex, Once};
use std::thread;
use std::time::{Duration, Instant};

use std::os::unix::process::{CommandExt, ExitStatusExt};

/// `signal`'s handler argument. A real function, never an integer cast.
type SigHandler = extern "C" fn(i32);

// Signatures match the libc prototypes the standard library uses for these
// symbols (`*const c_void` / `*mut c_void`). A mismatched `write` or `read`
// declaration is a suspicious runtime-symbol definition.
unsafe extern "C" {
    fn setsid() -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
    fn signal(sig: i32, handler: SigHandler) -> SigHandler;
    fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
    fn read(fd: i32, buf: *mut c_void, n: usize) -> isize;
    fn pipe(fds: *mut i32) -> i32;
    fn _exit(code: i32) -> !;
    // Variadic in C: on Apple Silicon a fixed-arity declaration passes `arg`
    // in a register while fcntl reads it from the stack.
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
}

const SIGINT: i32 = 2;
const SIGKILL: i32 = 9;
const SIGTERM: i32 = 15;
const SIGHUP: i32 = 1;
const SIGPIPE: i32 = 13;
const F_SETFD: i32 = 2;
const FD_CLOEXEC: i32 = 1;

static PIDS: Mutex<Vec<i32>> = Mutex::new(Vec::new());
static SCRATCHES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static WAKE: AtomicI32 = AtomicI32::new(-1);
static INSTALLED: Once = Once::new();
static STOPPED: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);

extern "C" fn on_signal(_: i32) {
    let fd = WAKE.load(Ordering::Relaxed);
    if fd >= 0 {
        let b = [1u8];
        unsafe {
            write(fd, b.as_ptr().cast(), 1);
        }
    }
}

extern "C" fn ignore_signal(_: i32) {}

pub fn install_signal_handler() {
    INSTALLED.call_once(|| {
        let mut fds = [0i32; 2];
        unsafe {
            if pipe(fds.as_mut_ptr()) != 0 {
                return;
            }
            fcntl(fds[0], F_SETFD, FD_CLOEXEC);
            fcntl(fds[1], F_SETFD, FD_CLOEXEC);
        }
        WAKE.store(fds[1], Ordering::Relaxed);
        let read_fd = fds[0];
        thread::spawn(move || {
            let mut buf = [0u8; 8];
            unsafe {
                read(read_fd, buf.as_mut_ptr().cast(), buf.len());
            }
            crate::progress::on_interrupt();
            STOPPED.store(true, Ordering::Relaxed);
            signal_tracked(SIGTERM);
            thread::sleep(Duration::from_millis(200));
            signal_tracked(SIGKILL);
            // Hold both locks across the last kill and _exit. Spawn sites take
            // the pid lock before they create a process, and scratch creation
            // takes the scratch lock, so nothing new can appear after this.
            let pids = PIDS.lock();
            if let Ok(pids) = &pids {
                for pid in pids.iter().copied() {
                    unsafe {
                        kill(-pid, SIGKILL);
                        kill(pid, SIGKILL);
                    }
                }
            }
            thread::sleep(Duration::from_millis(50));
            let dirs = SCRATCHES.lock();
            if let Ok(dirs) = &dirs {
                for d in dirs.iter() {
                    let _ = fs::remove_dir_all(d);
                }
                let prefix = format!("mol-{}-", std::process::id());
                if let Ok(rd) = fs::read_dir(std::env::temp_dir()) {
                    for ent in rd.flatten() {
                        let name = ent.file_name();
                        if name.to_string_lossy().starts_with(&prefix) {
                            let _ = fs::remove_dir_all(ent.path());
                        }
                    }
                }
                unsafe { _exit(130) };
            }
            sweep_owned_temps();
            unsafe { _exit(130) };
        });
        unsafe {
            signal(SIGINT, on_signal);
            signal(SIGTERM, on_signal);
            signal(SIGHUP, on_signal);
            signal(SIGPIPE, ignore_signal);
        }
    });
}

pub fn interrupted() -> bool {
    STOPPED.load(Ordering::Relaxed)
}

/// Block until the signal handler exits the process. Callers that notice an
/// interrupt must not return into `main`, or the process exits with a grade
/// status before scratch directories are removed.
pub fn park_until_exit() -> ! {
    loop {
        thread::park_timeout(Duration::from_secs(3600));
    }
}

fn signal_tracked(sig: i32) {
    if let Ok(pids) = PIDS.lock() {
        for pid in pids.iter().copied() {
            unsafe {
                kill(-pid, sig);
                kill(pid, sig);
            }
        }
    }
}

fn temp_name_is_ours(name: &str, pid: &str) -> bool {
    let mut parts = name.split('-');
    if parts.next() != Some("mol") {
        return false;
    }
    parts.any(|part| part == pid)
}

fn sweep_owned_temps() {
    let pid = std::process::id().to_string();
    let Ok(rd) = fs::read_dir(std::env::temp_dir()) else {
        return;
    };
    for ent in rd.flatten() {
        let name = ent.file_name();
        if !temp_name_is_ours(&name.to_string_lossy(), &pid) {
            continue;
        }
        let path = ent.path();
        if path.is_dir() {
            let _ = fs::remove_dir_all(&path);
        } else {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Spawn `cmd` with no controlling terminal and remember the pid so Ctrl-C
/// can kill its group before scratch directories are removed. The pid lock is
/// held across the spawn, which closes the gap where a signal handler would
/// miss it.
pub fn tracked_output(cmd: &mut Command) -> std::io::Result<std::process::Output> {
    let mut pids = PIDS.lock().map_err(|_| std::io::Error::other("pid lock"))?;
    if STOPPED.load(Ordering::Relaxed) {
        drop(pids);
        park_until_exit();
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    detach(cmd);
    let child = cmd.spawn()?;
    let pid = child.id() as i32;
    pids.push(pid);
    drop(pids);
    if STOPPED.load(Ordering::Relaxed) {
        unsafe {
            kill(-pid, SIGKILL);
            kill(pid, SIGKILL);
        }
    }
    let out = child.wait_with_output();
    if let Ok(mut g) = PIDS.lock() {
        g.retain(|p| *p != pid);
    }
    if STOPPED.load(Ordering::Relaxed) {
        park_until_exit();
    }
    out
}

pub struct Scratch {
    path: PathBuf,
}

impl Scratch {
    pub fn new() -> std::io::Result<Self> {
        let path = std::env::temp_dir().join(format!(
            "mol-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        // Create and register under the same lock the signal handler holds
        // until it exits, so a directory cannot appear after cleanup.
        let mut guard = SCRATCHES
            .lock()
            .map_err(|_| std::io::Error::other("scratch lock"))?;
        fs::create_dir_all(&path)?;
        guard.push(path.clone());
        drop(guard);
        Ok(Self { path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
        if let Ok(mut g) = SCRATCHES.lock() {
            g.retain(|p| p != &self.path);
        }
    }
}

#[derive(Debug)]
pub enum ExitKind {
    Code(i32),
    Signal(i32),
    Timeout,
    TooLarge,
}

pub struct Output {
    pub kind: ExitKind,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub struct RunSpec<'a> {
    pub program: &'a Path,
    pub arg0: Option<&'a str>,
    pub args: &'a [String],
    pub stdin: &'a [u8],
    pub cwd: &'a Path,
    pub timeout: Duration,
    pub extra_env: &'a [(&'a str, &'a str)],
}

const MAX_OUT: usize = 8 * 1024 * 1024;

pub fn run(spec: RunSpec<'_>) -> Result<Output, String> {
    let mut cmd = Command::new(spec.program);
    if let Some(a0) = spec.arg0 {
        cmd.arg0(a0);
    }
    cmd.args(spec.args)
        .current_dir(spec.cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("TMPDIR", spec.cwd)
        .env("TMP", spec.cwd);
    detach(&mut cmd);
    for (k, v) in spec.extra_env {
        cmd.env(k, v);
    }
    let mut pids = PIDS.lock().map_err(|_| "pid lock".to_string())?;
    if STOPPED.load(Ordering::Relaxed) {
        drop(pids);
        park_until_exit();
    }
    let mut child = cmd.spawn().map_err(|e| format!("spawn: {e}"))?;
    let pid = child.id() as i32;
    pids.push(pid);
    drop(pids);
    let mut guard = PidGuard { pid };
    if let Some(mut sin) = child.stdin.take() {
        let data = spec.stdin.to_vec();
        thread::spawn(move || {
            let _ = sin.write_all(&data);
        });
    }
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let (tx_out, rx_out) = std::sync::mpsc::channel();
    let (tx_err, rx_err) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let _ = tx_out.send(read_capped(stdout, MAX_OUT));
    });
    thread::spawn(move || {
        let _ = tx_err.send(read_capped(stderr, MAX_OUT));
    });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Ok(st),
            Ok(None) if start.elapsed() > spec.timeout => {
                unsafe { kill(-pid, SIGTERM) };
                thread::sleep(Duration::from_millis(150));
                unsafe { kill(-pid, SIGKILL) };
                let _ = child.wait();
                break Err(ExitKind::Timeout);
            }
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(e) => {
                guard.disarm();
                return Err(format!("wait: {e}"));
            }
        }
    };
    guard.disarm();
    if let Ok(mut g) = PIDS.lock() {
        g.retain(|p| *p != pid);
    }
    if STOPPED.load(Ordering::Relaxed) {
        park_until_exit();
    }
    let out_res = rx_out.recv().unwrap_or(Ok(Vec::new()));
    let err_res = rx_err.recv().unwrap_or(Ok(Vec::new()));
    let (stdout, out_big) = match out_res {
        Ok(v) => (v, false),
        Err(v) => (v, true),
    };
    let (stderr, err_big) = match err_res {
        Ok(v) => (v, false),
        Err(v) => (v, true),
    };
    if out_big || err_big {
        return Ok(Output {
            kind: ExitKind::TooLarge,
            stdout,
            stderr,
        });
    }
    match status {
        Err(kind) => Ok(Output {
            kind,
            stdout,
            stderr,
        }),
        Ok(st) => {
            let kind = if let Some(sig) = st.signal() {
                ExitKind::Signal(sig)
            } else {
                ExitKind::Code(st.code().unwrap_or(1))
            };
            Ok(Output {
                kind,
                stdout,
                stderr,
            })
        }
    }
}

/// New session, so the child cannot open the user's terminal as `/dev/tty`.
/// `setsid` makes the child its own process-group leader (`pgid == pid`),
/// which is what `kill(-pid)` already targets. A prior `setpgid` would make
/// `setsid` fail.
fn detach(cmd: &mut Command) {
    unsafe {
        cmd.pre_exec(|| {
            if setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

struct PidGuard {
    pid: i32,
}
impl PidGuard {
    fn disarm(&mut self) {
        self.pid = 0;
    }
}
impl Drop for PidGuard {
    fn drop(&mut self) {
        if self.pid != 0 {
            unsafe { kill(-(self.pid), SIGKILL) };
            if let Ok(mut g) = PIDS.lock() {
                g.retain(|p| *p != self.pid);
            }
        }
    }
}

fn read_capped(mut r: Option<impl Read>, max: usize) -> Result<Vec<u8>, Vec<u8>> {
    let Some(ref mut r) = r else {
        return Ok(Vec::new());
    };
    let mut buf = Vec::new();
    let mut tmp = [0u8; 8192];
    loop {
        match r.read(&mut tmp) {
            Ok(0) => return Ok(buf),
            Ok(n) => {
                if buf.len() + n > max {
                    buf.extend_from_slice(&tmp[..max.saturating_sub(buf.len())]);
                    return Err(buf);
                }
                buf.extend_from_slice(&tmp[..n]);
            }
            // A signal during `leaks` (or any other child) interrupts the
            // read. That is not EOF: treating it as one dropped the program's
            // stdout and graded a correct run as empty output.
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return Ok(buf),
        }
    }
}

pub fn remove_dsym(dir: &Path) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let n = ent.file_name();
        let n = n.to_string_lossy();
        if n.ends_with(".dSYM") {
            let p = ent.path();
            if p.is_dir() {
                let _ = fs::remove_dir_all(&p);
            } else {
                let _ = fs::remove_file(&p);
            }
        }
    }
}
