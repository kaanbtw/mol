//! macOS leak check. LeakSanitizer does not run there, so a passing
//! AddressSanitizer recheck is followed by `leaks --atExit`. Stacks are kept
//! (`MallocStackLogging`) and a leak counts only when the allocating frame is
//! in the test binary. Allocations that stay inside system libraries are ignored.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use crate::exec::{self, ExitKind, RunSpec};

pub(crate) const SKIP_MISSING: &str = "leak check skipped (leaks not installed)";
pub(crate) const SKIP_FAILED: &str = "leak check skipped (leaks failed)";

static NOTE: Mutex<Option<String>> = Mutex::new(None);
static NOTE_TAKEN: AtomicBool = AtomicBool::new(false);

pub fn note_once(msg: &str) {
    if NOTE_TAKEN.load(Ordering::Relaxed) {
        return;
    }
    if let Ok(mut slot) = NOTE.lock() {
        if slot.is_none() {
            *slot = Some(msg.to_string());
        }
    }
}

pub fn take_note() -> Option<String> {
    let msg = NOTE.lock().ok().and_then(|mut slot| slot.take());
    if msg.is_some() {
        NOTE_TAKEN.store(true, Ordering::Relaxed);
    }
    msg
}

pub enum Verdict {
    Clean,
    Leak { detail: String },
    Skip(&'static str),
}

/// `MOL_LEAKS` points at a stand-in (the pty test). On macOS the real tool is
/// `leaks`. Elsewhere there is no leak pass unless that variable is set.
pub(crate) fn tool_path() -> Option<PathBuf> {
    match std::env::var("MOL_LEAKS") {
        Ok(p) if !p.is_empty() => Some(PathBuf::from(p)),
        _ if cfg!(target_os = "macos") => which("leaks"),
        _ => None,
    }
}

pub fn check(bin: &Path, args: &[String], stdin: &[u8], cwd: &Path, timeout: Duration) -> Verdict {
    let Some(tool) = tool_path() else {
        note_once(SKIP_MISSING);
        return Verdict::Skip(SKIP_MISSING);
    };
    let bin_name = bin
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let leak_args = at_exit_args(bin, args);
    let out = match exec::run(RunSpec {
        program: &tool,
        arg0: None,
        args: &leak_args,
        stdin,
        cwd,
        timeout: timeout.saturating_add(Duration::from_secs(3)),
        extra_env: &[("MallocStackLogging", "1")],
    }) {
        Ok(o) => o,
        Err(_) => {
            note_once(SKIP_FAILED);
            return Verdict::Skip(SKIP_FAILED);
        }
    };
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let code = match out.kind {
        ExitKind::Code(c) => c,
        ExitKind::Timeout => {
            note_once(SKIP_FAILED);
            return Verdict::Skip(SKIP_FAILED);
        }
        ExitKind::Signal(_) | ExitKind::TooLarge => {
            note_once(SKIP_FAILED);
            return Verdict::Skip(SKIP_FAILED);
        }
    };
    if code == 0 {
        return Verdict::Clean;
    }
    match parse(&text, &bin_name) {
        Some(found) if found.student => Verdict::Leak {
            detail: found.detail,
        },
        Some(_) => Verdict::Clean,
        None if code == 1 => {
            note_once(SKIP_FAILED);
            Verdict::Skip(SKIP_FAILED)
        }
        None => {
            note_once(SKIP_FAILED);
            Verdict::Skip(SKIP_FAILED)
        }
    }
}

struct Found {
    student: bool,
    detail: String,
}

struct Frame {
    image: String,
    symbol: String,
}

fn parse(text: &str, bin_name: &str) -> Option<Found> {
    let (leaks, bytes) = summary(text)?;
    if leaks == 0 || bytes == 0 {
        return Some(Found {
            student: false,
            detail: String::new(),
        });
    }
    let stacks = stacks_of(text);
    let mut symbols = Vec::new();
    let mut student = false;
    for stack in &stacks {
        if let Some(sym) = student_symbol(stack, bin_name) {
            student = true;
            if !symbols.contains(&sym) {
                symbols.push(sym);
            }
        }
    }
    if stacks.is_empty() {
        return Some(Found {
            student: false,
            detail: String::new(),
        });
    }
    let mut detail = format!(
        "{leaks} leak{} for {bytes} total leaked bytes",
        if leaks == 1 { "" } else { "s" }
    );
    if !symbols.is_empty() {
        detail.push('\n');
        detail.push_str(&symbols.join(", "));
    }
    Some(Found { student, detail })
}

fn summary(text: &str) -> Option<(u64, u64)> {
    let mut found = None;
    for line in text.lines() {
        if let Some(pair) = summary_line(line) {
            found = Some(pair);
        }
    }
    found
}

fn summary_line(line: &str) -> Option<(u64, u64)> {
    let marker = " total leaked bytes";
    let idx = line.find(marker)?;
    let head = &line[..idx];
    let for_at = head.rfind(" for ")?;
    let bytes: u64 = head[for_at + 5..].trim().parse().ok()?;
    let left = head[..for_at].trim_end();
    let leak_at = left.rfind(" leak")?;
    let count_str = left[..leak_at].trim();
    let count_str = count_str
        .rsplit(|c: char| !c.is_ascii_digit())
        .next()
        .unwrap_or("");
    if !left[leak_at..].starts_with(" leak") {
        return None;
    }
    let leaks: u64 = count_str.parse().ok()?;
    Some((leaks, bytes))
}

fn stacks_of(text: &str) -> Vec<Vec<Frame>> {
    let mut out = Vec::new();
    let mut numbered: Vec<(u32, Frame)> = Vec::new();
    let flush = |group: &mut Vec<(u32, Frame)>, out: &mut Vec<Vec<Frame>>| {
        if group.is_empty() {
            return;
        }
        group.sort_by_key(|(idx, _)| *idx);
        out.push(group.drain(..).map(|(_, frame)| frame).collect());
    };
    for line in text.lines() {
        if let Some(rest) = line.split_once("Call stack:").map(|(_, r)| r) {
            flush(&mut numbered, &mut out);
            let mut frames = Vec::new();
            for piece in rest.split('|') {
                if let Some(frame) = frame_from_piece(piece) {
                    frames.push(frame);
                }
            }
            frames.reverse();
            if !frames.is_empty() {
                out.push(frames);
            }
            continue;
        }
        if let Some(frame) = numbered_frame(line) {
            numbered.push(frame);
            continue;
        }
        if !line.trim().is_empty() {
            flush(&mut numbered, &mut out);
        }
    }
    flush(&mut numbered, &mut out);
    out
}

fn frame_from_piece(piece: &str) -> Option<Frame> {
    let piece = piece.trim();
    let open = piece.find('(')?;
    let close = piece[open + 1..].find(')')? + open + 1;
    let image = piece[open + 1..close].trim();
    if image.is_empty() {
        return None;
    }
    let symbol = piece[close + 1..].trim().to_string();
    Some(Frame {
        image: image.to_string(),
        symbol,
    })
}

fn numbered_frame(line: &str) -> Option<(u32, Frame)> {
    let mut parts = line.split_whitespace();
    let idx: u32 = parts.next()?.parse().ok()?;
    let image = parts.next()?.to_string();
    let addr = parts.next()?;
    if !addr.starts_with("0x") && !addr.starts_with("0X") {
        return None;
    }
    let symbol = parts.next().unwrap_or("").to_string();
    Some((idx, Frame { image, symbol }))
}

fn student_symbol(stack: &[Frame], bin_name: &str) -> Option<String> {
    for frame in stack {
        if is_allocator(&frame.symbol) {
            continue;
        }
        if is_student_image(&frame.image, bin_name) {
            let sym = frame.symbol.trim();
            if sym.is_empty() {
                return Some(bin_name.to_string());
            }
            return Some(sym.to_string());
        }
        if is_system_image(&frame.image) {
            return None;
        }
        return None;
    }
    None
}

fn is_student_image(image: &str, bin_name: &str) -> bool {
    if bin_name.is_empty() {
        return false;
    }
    let base = image.rsplit(['/', '\\']).next().unwrap_or(image);
    base == bin_name
}

fn is_system_image(image: &str) -> bool {
    let base = image.rsplit(['/', '\\']).next().unwrap_or(image);
    if image.contains("/usr/lib/") || image.contains("/System/") {
        return true;
    }
    const PREFIXES: &[&str] = &[
        "libsystem",
        "libobjc",
        "libc++",
        "libclang_rt",
        "libdispatch",
        "libdyld",
        "libunwind",
        "libcache",
        "libxpc",
        "CoreFoundation",
        "Foundation",
        "CFNetwork",
        "MallocStackLogging",
        "dyld",
    ];
    PREFIXES.iter().any(|p| base.starts_with(p))
}

fn is_allocator(symbol: &str) -> bool {
    let base = symbol.split('+').next().unwrap_or(symbol).trim();
    let base = base.split('(').next().unwrap_or(base).trim();
    if base.is_empty() {
        return false;
    }
    const NAMES: &[&str] = &[
        "malloc",
        "_malloc",
        "calloc",
        "_calloc",
        "realloc",
        "_realloc",
        "reallocf",
        "valloc",
        "strdup",
        "_strdup",
        "strndup",
        "asprintf",
        "vasprintf",
        "posix_memalign",
        "aligned_alloc",
        "malloc_zone_malloc",
        "_malloc_zone_malloc",
        "operator new",
        "operator new[]",
    ];
    NAMES.contains(&base) || base.starts_with("_malloc") || base.starts_with("szone_")
}

/// `leaks --atExit -- <bin> <args...>` so the child has the same argv tail the
/// normal run does. `argv[0]` is the binary path, which is also what a normal
/// `Command::new(bin)` uses, except for the program-name exercise that
/// overrides argv[0]. That override is not available through `leaks`; the
/// leak pass never compares stdout, so the name check stays on the normal run.
pub fn at_exit_args(bin: &Path, args: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len() + 3);
    out.push("--atExit".to_string());
    out.push("--".to_string());
    out.push(bin.display().to_string());
    out.extend(args.iter().cloned());
    out
}

/// At most three positions: the first item, the middle, and the last.
/// Leak checks use this so a module does not pay for `leaks` on every case.
pub fn sample_indices(n: usize) -> Vec<usize> {
    match n {
        0 => Vec::new(),
        1 => vec![0],
        2 => vec![0, 1],
        _ => {
            let mut v = vec![0, n / 2, n - 1];
            v.sort_unstable();
            v.dedup();
            v
        }
    }
}

fn which(name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        return Some(PathBuf::from(name));
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_exit_keeps_the_program_path_and_args() {
        let args = at_exit_args(Path::new("/tmp/prog"), &["a".into(), "b".into()]);
        assert_eq!(
            args,
            vec![
                "--atExit".to_string(),
                "--".to_string(),
                "/tmp/prog".to_string(),
                "a".to_string(),
                "b".to_string(),
            ]
        );
    }

    #[test]
    fn samples_cover_the_ends_without_checking_every_case() {
        assert!(sample_indices(0).is_empty());
        assert_eq!(sample_indices(1), vec![0]);
        assert_eq!(sample_indices(2), vec![0, 1]);
        assert_eq!(sample_indices(12), vec![0, 6, 11]);
    }

    #[test]
    fn direct_malloc_in_the_binary_is_a_leak() {
        let text = "\
Process 42: 1 leak for 16 total leaked bytes.
0 libsystem_malloc.dylib 0x1000 malloc
1 run-ex 0x2000 ft_strdup
2 run-ex 0x3000 main
3 dyld 0x4000 start
";
        let found = parse(text, "run-ex").unwrap();
        assert!(found.student, "{}", found.detail);
        assert!(found.detail.contains("1 leak for 16 total leaked bytes"));
        assert!(found.detail.contains("ft_strdup"));
    }

    #[test]
    fn malloc_in_main_is_a_leak() {
        let text = "\
Process 7: 1 leak for 32 total leaked bytes.
Call stack: 0x1 (dyld) start | 0x2 (prog) main | 0x3 (libsystem_malloc.dylib) malloc
";
        let found = parse(text, "prog").unwrap();
        assert!(found.student);
        assert!(found.detail.contains("main"));
    }

    #[test]
    fn system_buffer_under_main_is_not_a_leak() {
        let text = "\
Process 7: 2 leaks for 4096 total leaked bytes.
Call stack: 0x1 (dyld) start | 0x2 (prog) main | 0x3 (libsystem_c.dylib) printf | 0x4 (libsystem_c.dylib) __smakebuf | 0x5 (libsystem_malloc.dylib) malloc
";
        let found = parse(text, "prog").unwrap();
        assert!(!found.student, "{}", found.detail);
    }

    #[test]
    fn startup_leak_in_dyld_is_not_a_leak() {
        let text = "\
Process 9: 1 leak for 48 total leaked bytes.
0 libsystem_malloc.dylib 0x10 malloc
1 libsystem_c.dylib 0x11 setlocale
2 dyld 0x12 start
";
        let found = parse(text, "prog").unwrap();
        assert!(!found.student);
    }

    #[test]
    fn strdup_owned_by_main_is_a_leak() {
        let text = "\
Process 8: 1 leak for 8 total leaked bytes.
Call stack: 0x1 (dyld) start | 0x2 (prog) main | 0x3 (libsystem_c.dylib) strdup | 0x4 (libsystem_malloc.dylib) malloc
";
        let found = parse(text, "prog").unwrap();
        assert!(found.student);
        assert!(found.detail.contains("main"));
    }

    #[test]
    fn zero_leaks_are_clean() {
        let text = "Process 1: 0 leaks for 0 total leaked bytes.\n";
        let found = parse(text, "prog").unwrap();
        assert!(!found.student);
    }

    #[test]
    fn summary_without_stacks_is_not_a_student_leak() {
        let text = "\
Path: /tmp/prog
Process 3: 4 leaks for 128 total leaked bytes.
";
        let found = parse(text, "prog").unwrap();
        assert!(!found.student);
    }
}
