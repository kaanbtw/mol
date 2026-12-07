//! One-line terminal progress for a grade.
//!
//! The report is written only after grading returns. A first run compiles every
//! uncached test main before that, and a warm run still links and executes the
//! suite, so a terminal would otherwise look frozen. A background thread
//! redraws a single stderr line a few times a second. Grading threads only
//! store counters. Stderr that is not a terminal gets nothing. A non-empty
//! `NO_COLOR` skips ANSI erase sequences and overwrites with spaces instead.

use std::ffi::c_void;
use std::io::{self, IsTerminal};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::lang::{tr, Lang};

const SHOW_AFTER: Duration = Duration::from_millis(200);
const FRAME: Duration = Duration::from_millis(80);
const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

static LOCK: Mutex<()> = Mutex::new(());
static WRITE: Mutex<()> = Mutex::new(());
static ENABLED: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
static INTERRUPT: AtomicBool = AtomicBool::new(false);
static PLAIN: AtomicBool = AtomicBool::new(false);
static SHOWN: AtomicBool = AtomicBool::new(false);
static WIDTH: AtomicUsize = AtomicUsize::new(0);

static CHECKING: AtomicBool = AtomicBool::new(false);
static PREP_DONE: AtomicUsize = AtomicUsize::new(0);
static PREP_TOTAL: AtomicUsize = AtomicUsize::new(0);
static PREP_COMPILED: AtomicUsize = AtomicUsize::new(0);
static PREP_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static LEAK_DONE: AtomicUsize = AtomicUsize::new(0);
static LEAK_TOTAL: AtomicUsize = AtomicUsize::new(0);
static LEAK_COMPILED: AtomicUsize = AtomicUsize::new(0);
static LEAK_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static EX_DONE: AtomicUsize = AtomicUsize::new(0);
static EX_TOTAL: AtomicUsize = AtomicUsize::new(0);
static LEAK_TOOL: AtomicUsize = AtomicUsize::new(0);
static MODULE: Mutex<String> = Mutex::new(String::new());

const POLLOUT: i16 = 0x4;

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

unsafe extern "C" {
    fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
    fn poll(fds: *mut PollFd, nfds: usize, timeout: i32) -> i32;
}

fn lock(m: &Mutex<()>) -> MutexGuard<'_, ()> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub struct Session {
    active: bool,
    stop: Option<Sender<()>>,
    handle: Option<JoinHandle<()>>,
}

impl Session {
    pub fn begin(lang: Lang) -> Self {
        if !io::stderr().is_terminal() {
            return Self::off();
        }
        let _guard = lock(&LOCK);
        if ENABLED.load(Ordering::Relaxed) {
            return Self::off();
        }
        reset_state();
        STOP.store(false, Ordering::Relaxed);
        PLAIN.store(no_color_enabled(), Ordering::Relaxed);
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || spinner(rx, lang));
        ENABLED.store(true, Ordering::Relaxed);
        Self {
            active: true,
            stop: Some(tx),
            handle: Some(handle),
        }
    }

    fn off() -> Self {
        Self {
            active: false,
            stop: None,
            handle: None,
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        STOP.store(true, Ordering::Relaxed);
        ENABLED.store(false, Ordering::Relaxed);
        if let Some(tx) = self.stop.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        let _guard = lock(&LOCK);
        if !ENABLED.load(Ordering::Relaxed) {
            erase_shown();
            reset_state();
        }
    }
}

/// Clear the spinner line. Called from the signal thread before exit 130.
pub fn on_interrupt() {
    INTERRUPT.store(true, Ordering::Relaxed);
    STOP.store(true, Ordering::Relaxed);
    if !ENABLED.load(Ordering::Relaxed) && !SHOWN.load(Ordering::Relaxed) {
        return;
    }
    // Never block the signal thread behind a terminal write. Ctrl-C still exits 130.
    let Ok(_guard) = WRITE.try_lock() else {
        return;
    };
    erase_shown();
}

pub fn checking_compiler() {
    if enabled() {
        CHECKING.store(true, Ordering::Relaxed);
    }
}

pub fn compiler_ready() {
    if enabled() {
        CHECKING.store(false, Ordering::Relaxed);
    }
}

pub fn set_prepare_total(n: usize) {
    if enabled() {
        PREP_TOTAL.store(n, Ordering::Relaxed);
    }
}

pub fn begin_module(name: &str, exercises: usize) {
    if !enabled() {
        return;
    }
    if let Ok(mut slot) = MODULE.lock() {
        slot.clear();
        slot.push_str(name);
    }
    EX_DONE.store(0, Ordering::Relaxed);
    EX_TOTAL.store(exercises, Ordering::Relaxed);
}

pub fn exercise_done() {
    if enabled() {
        EX_DONE.fetch_add(1, Ordering::Relaxed);
    }
}

pub fn add_leak_total(n: usize) {
    if enabled() && n > 0 {
        LEAK_TOTAL.fetch_add(n, Ordering::Relaxed);
    }
}

pub fn object_finished(asan: bool) {
    if !enabled() {
        return;
    }
    if asan {
        LEAK_DONE.fetch_add(1, Ordering::Relaxed);
    } else {
        PREP_DONE.fetch_add(1, Ordering::Relaxed);
    }
}

/// In-flight macOS `leaks` invocation. Separate from compiling sanitizer mains.
pub struct LeakTool {
    live: bool,
}

impl LeakTool {
    pub fn enter() -> Self {
        if !enabled() {
            return Self { live: false };
        }
        LEAK_TOOL.fetch_add(1, Ordering::Relaxed);
        Self { live: true }
    }
}

impl Drop for LeakTool {
    fn drop(&mut self) {
        if self.live {
            LEAK_TOOL.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

pub struct CompileFlight {
    asan: bool,
    live: bool,
}

impl CompileFlight {
    pub fn enter(asan: bool) -> Self {
        if !enabled() {
            return Self { asan, live: false };
        }
        if asan {
            LEAK_FLIGHT.fetch_add(1, Ordering::Relaxed);
            LEAK_COMPILED.fetch_add(1, Ordering::Relaxed);
        } else {
            PREP_FLIGHT.fetch_add(1, Ordering::Relaxed);
            PREP_COMPILED.fetch_add(1, Ordering::Relaxed);
        }
        Self { asan, live: true }
    }
}

impl Drop for CompileFlight {
    fn drop(&mut self) {
        if !self.live {
            return;
        }
        if self.asan {
            LEAK_FLIGHT.fetch_sub(1, Ordering::Relaxed);
        } else {
            PREP_FLIGHT.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct View {
    checking: bool,
    prep_done: usize,
    prep_total: usize,
    prep_compiled: usize,
    prep_flight: usize,
    leak_done: usize,
    leak_total: usize,
    leak_compiled: usize,
    leak_flight: usize,
    ex_done: usize,
    ex_total: usize,
    leak_tool: usize,
    module: String,
}

fn snapshot() -> View {
    let module = MODULE.lock().map(|g| g.clone()).unwrap_or_default();
    View {
        checking: CHECKING.load(Ordering::Relaxed),
        prep_done: PREP_DONE.load(Ordering::Relaxed),
        prep_total: PREP_TOTAL.load(Ordering::Relaxed),
        prep_compiled: PREP_COMPILED.load(Ordering::Relaxed),
        prep_flight: PREP_FLIGHT.load(Ordering::Relaxed),
        leak_done: LEAK_DONE.load(Ordering::Relaxed),
        leak_total: LEAK_TOTAL.load(Ordering::Relaxed),
        leak_compiled: LEAK_COMPILED.load(Ordering::Relaxed),
        leak_flight: LEAK_FLIGHT.load(Ordering::Relaxed),
        ex_done: EX_DONE.load(Ordering::Relaxed),
        ex_total: EX_TOTAL.load(Ordering::Relaxed),
        leak_tool: LEAK_TOOL.load(Ordering::Relaxed),
        module,
    }
}

fn status_body(lang: Lang, v: &View) -> Option<String> {
    if v.checking {
        return Some(tr(lang, "compiler").to_string());
    }
    // Stay on the compile line between compiler processes. Flight drops to
    // zero for a moment while the next main is queued, and flipping to
    // "Grading" for one frame looks like the run stalled.
    if v.prep_total > 0 && v.prep_done < v.prep_total && (v.prep_flight > 0 || v.prep_compiled > 0)
    {
        let done = v.prep_done.min(v.prep_total);
        return Some(format!(
            "{} ({done}/{})",
            tr(lang, "preparing"),
            v.prep_total
        ));
    }
    if v.leak_total > 0 && v.leak_done < v.leak_total && (v.leak_flight > 0 || v.leak_compiled > 0)
    {
        let done = v.leak_done.min(v.leak_total);
        return Some(format!("{} ({done}/{})", tr(lang, "leaks"), v.leak_total));
    }
    if v.prep_flight > 0 {
        return Some(tr(lang, "preparing").to_string());
    }
    if v.leak_flight > 0 {
        return Some(tr(lang, "leaks").to_string());
    }
    if v.leak_tool > 0 {
        return Some(tr(lang, "leaktool").to_string());
    }
    if v.ex_total > 0 {
        let done = v.ex_done.min(v.ex_total);
        return Some(format!(
            "{} {} ({done}/{})",
            tr(lang, "grading"),
            v.module,
            v.ex_total
        ));
    }
    None
}

fn frame_line(frame: char, body: &str) -> String {
    format!("{frame} {body}...")
}

fn prepared_line(lang: Lang, n: usize, leaks: bool) -> String {
    match (lang, leaks) {
        (Lang::En, false) => format!("Prepared {n} tests"),
        (Lang::Fr, false) => format!("{n} tests prepares"),
        (Lang::Es, false) => format!("{n} pruebas preparadas"),
        (Lang::En, true) => format!("Prepared {n} leak checks"),
        (Lang::Fr, true) => format!("{n} controles de fuites prepares"),
        (Lang::Es, true) => format!("{n} controles de fugas preparados"),
    }
}

fn notice_ready(
    seen: bool,
    announced: bool,
    done: usize,
    total: usize,
    flight: usize,
    compiled: usize,
) -> bool {
    seen && !announced && total > 0 && flight == 0 && done >= total && compiled > 0
}

struct Memory {
    frame: usize,
    prep_seen: bool,
    leak_seen: bool,
    prep_announced: bool,
    leak_announced: bool,
}

fn spinner(rx: Receiver<()>, lang: Lang) {
    let mut delay = SHOW_AFTER;
    let mut mem = Memory {
        frame: 0,
        prep_seen: false,
        leak_seen: false,
        prep_announced: false,
        leak_announced: false,
    };
    loop {
        match rx.recv_timeout(delay) {
            Ok(()) | Err(RecvTimeoutError::Disconnected) => {
                settle(lang, &mut mem);
                break;
            }
            Err(RecvTimeoutError::Timeout) => {
                delay = FRAME;
                if STOP.load(Ordering::Relaxed) {
                    settle(lang, &mut mem);
                    break;
                }
                redraw(lang, &mut mem);
            }
        }
    }
}

fn redraw(lang: Lang, mem: &mut Memory) {
    let view = snapshot();
    let body = status_body(lang, &view);
    remember(lang, body.as_deref(), mem);
    let prep_note = notice_ready(
        mem.prep_seen,
        mem.prep_announced,
        view.prep_done,
        view.prep_total,
        view.prep_flight,
        view.prep_compiled,
    );
    let leak_note = notice_ready(
        mem.leak_seen,
        mem.leak_announced,
        view.leak_done,
        view.leak_total,
        view.leak_flight,
        view.leak_compiled,
    );
    let _guard = lock(&WRITE);
    if STOP.load(Ordering::Relaxed) {
        return;
    }
    if prep_note {
        erase_shown();
        emit_line(&prepared_line(lang, view.prep_compiled, false));
        mem.prep_announced = true;
    }
    if leak_note {
        erase_shown();
        emit_line(&prepared_line(lang, view.leak_compiled, true));
        mem.leak_announced = true;
    }
    if let Some(body) = body {
        let frame = FRAMES[mem.frame % FRAMES.len()];
        mem.frame = mem.frame.wrapping_add(1);
        paint(&frame_line(frame, &body));
    } else {
        erase_shown();
    }
}

fn settle(lang: Lang, mem: &mut Memory) {
    if INTERRUPT.load(Ordering::Relaxed) {
        let _guard = lock(&WRITE);
        erase_shown();
        return;
    }
    let view = snapshot();
    let body = status_body(lang, &view);
    remember(lang, body.as_deref(), mem);
    let prep_note = notice_ready(
        mem.prep_seen,
        mem.prep_announced,
        view.prep_done,
        view.prep_total,
        view.prep_flight,
        view.prep_compiled,
    );
    let leak_note = notice_ready(
        mem.leak_seen,
        mem.leak_announced,
        view.leak_done,
        view.leak_total,
        view.leak_flight,
        view.leak_compiled,
    );
    let _guard = lock(&WRITE);
    if prep_note {
        erase_shown();
        emit_line(&prepared_line(lang, view.prep_compiled, false));
        mem.prep_announced = true;
    }
    if leak_note {
        erase_shown();
        emit_line(&prepared_line(lang, view.leak_compiled, true));
        mem.leak_announced = true;
    }
    erase_shown();
}

fn remember(lang: Lang, body: Option<&str>, mem: &mut Memory) {
    if body.is_some_and(|s| s.starts_with(tr(lang, "preparing"))) {
        mem.prep_seen = true;
    }
    if body.is_some_and(|s| s.starts_with(tr(lang, "leaks"))) {
        mem.leak_seen = true;
    }
}

fn paint(text: &str) {
    let plain = PLAIN.load(Ordering::Relaxed);
    let width = WIDTH.load(Ordering::Relaxed);
    let mut buf = erase_bytes(plain, width);
    buf.extend(text.as_bytes());
    WIDTH.store(text.chars().count(), Ordering::Relaxed);
    raw_write(&buf);
    SHOWN.store(true, Ordering::Relaxed);
}

fn emit_line(text: &str) {
    let mut buf = text.as_bytes().to_vec();
    buf.push(b'\n');
    raw_write(&buf);
    SHOWN.store(false, Ordering::Relaxed);
    WIDTH.store(0, Ordering::Relaxed);
}

fn erase_shown() {
    if !SHOWN.load(Ordering::Relaxed) {
        return;
    }
    let buf = erase_bytes(PLAIN.load(Ordering::Relaxed), WIDTH.load(Ordering::Relaxed));
    raw_write(&buf);
    SHOWN.store(false, Ordering::Relaxed);
    WIDTH.store(0, Ordering::Relaxed);
}

fn erase_bytes(plain: bool, width: usize) -> Vec<u8> {
    let mut buf = vec![b'\r'];
    if plain {
        buf.extend(std::iter::repeat(b' ').take(width));
        buf.push(b'\r');
    } else {
        buf.extend_from_slice(b"\x1b[2K");
    }
    buf
}

fn raw_write(buf: &[u8]) {
    let mut off = 0;
    while off < buf.len() {
        if !stderr_writable() {
            break;
        }
        let n = unsafe { write(2, buf[off..].as_ptr().cast(), buf.len() - off) };
        if n <= 0 {
            break;
        }
        off += n as usize;
    }
}

fn stderr_writable() -> bool {
    let mut fd = PollFd {
        fd: 2,
        events: POLLOUT,
        revents: 0,
    };
    let rc = unsafe { poll(&mut fd, 1, 0) };
    rc > 0 && (fd.revents & POLLOUT) != 0
}

fn reset_state() {
    INTERRUPT.store(false, Ordering::Relaxed);
    CHECKING.store(false, Ordering::Relaxed);
    PREP_DONE.store(0, Ordering::Relaxed);
    PREP_TOTAL.store(0, Ordering::Relaxed);
    PREP_COMPILED.store(0, Ordering::Relaxed);
    PREP_FLIGHT.store(0, Ordering::Relaxed);
    LEAK_DONE.store(0, Ordering::Relaxed);
    LEAK_TOTAL.store(0, Ordering::Relaxed);
    LEAK_COMPILED.store(0, Ordering::Relaxed);
    LEAK_FLIGHT.store(0, Ordering::Relaxed);
    EX_DONE.store(0, Ordering::Relaxed);
    EX_TOTAL.store(0, Ordering::Relaxed);
    LEAK_TOOL.store(0, Ordering::Relaxed);
    SHOWN.store(false, Ordering::Relaxed);
    WIDTH.store(0, Ordering::Relaxed);
    if let Ok(mut slot) = MODULE.lock() {
        slot.clear();
    }
}

fn no_color_enabled() -> bool {
    matches!(std::env::var("NO_COLOR"), Ok(v) if !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view_grading() -> View {
        View {
            ex_done: 3,
            ex_total: 9,
            module: "C07".into(),
            ..View::default()
        }
    }

    #[test]
    fn preparing_wins_while_test_mains_compile() {
        let v = View {
            prep_flight: 2,
            prep_done: 12,
            prep_total: 40,
            ..view_grading()
        };
        assert_eq!(
            status_body(Lang::En, &v).as_deref(),
            Some("Preparing tests (12/40)")
        );
    }

    #[test]
    fn preparing_stays_up_between_compiler_processes() {
        let v = View {
            prep_done: 12,
            prep_total: 40,
            prep_compiled: 12,
            ..view_grading()
        };
        assert_eq!(
            status_body(Lang::En, &v).as_deref(),
            Some("Preparing tests (12/40)")
        );
    }

    #[test]
    fn grading_shows_once_compiles_are_idle() {
        let v = View {
            prep_done: 40,
            prep_total: 40,
            ..view_grading()
        };
        assert_eq!(
            status_body(Lang::En, &v).as_deref(),
            Some("Grading C07 (3/9)")
        );
    }

    #[test]
    fn leak_checks_show_while_sanitizer_mains_compile() {
        let v = View {
            leak_flight: 1,
            leak_done: 2,
            leak_total: 10,
            ..view_grading()
        };
        assert_eq!(
            status_body(Lang::En, &v).as_deref(),
            Some("Preparing leak checks (2/10)")
        );
    }

    #[test]
    fn macos_leak_tool_shows_while_it_runs() {
        let v = View {
            leak_tool: 1,
            ..view_grading()
        };
        assert_eq!(status_body(Lang::En, &v).as_deref(), Some("Checking leaks"));
    }

    #[test]
    fn compiler_check_comes_before_grading() {
        let v = View {
            checking: true,
            ..view_grading()
        };
        assert_eq!(
            status_body(Lang::En, &v).as_deref(),
            Some("Checking compiler")
        );
    }

    #[test]
    fn spinner_line_shape() {
        assert_eq!(
            frame_line('⠋', "Preparing tests (12/40)"),
            "⠋ Preparing tests (12/40)..."
        );
    }

    #[test]
    fn plain_erase_has_no_ansi() {
        let bytes = erase_bytes(true, 4);
        assert_eq!(bytes, b"\r    \r");
        assert!(!bytes.contains(&0x1b));
        assert!(erase_bytes(false, 4).windows(4).any(|w| w == b"\x1b[2K"));
    }

    #[test]
    fn done_line_only_after_a_visible_compile_batch() {
        assert!(!notice_ready(false, false, 40, 40, 0, 40));
        assert!(!notice_ready(true, false, 40, 40, 0, 0));
        assert!(!notice_ready(true, false, 39, 40, 0, 39));
        assert!(!notice_ready(true, false, 40, 40, 1, 40));
        assert!(notice_ready(true, false, 40, 40, 0, 12));
        assert!(!notice_ready(true, true, 40, 40, 0, 12));
        assert_eq!(prepared_line(Lang::En, 12, false), "Prepared 12 tests");
    }

    #[test]
    fn quiet_session_when_stderr_is_not_a_terminal() {
        if io::stderr().is_terminal() {
            return;
        }
        let session = Session::begin(Lang::En);
        assert!(!session.active);
        assert!(!enabled());
    }
}
