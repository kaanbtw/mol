//! Terminal progress for a grade.
//!
//! On a color terminal, every exercise is listed as soon as the run knows it.
//! A spinner sits beside the ones being tested, queued rows stay dim, and a
//! finished row becomes a pass or fail in place. Failure details grow under
//! that list. The whole block is erased when grading returns so the report can
//! take its place. `NO_COLOR` keeps the single-line status (no ANSI). Stderr
//! that is not a terminal gets none of this; result lines are printed instead.

use std::ffi::{c_ulong, c_void};
use std::io::{self, IsTerminal};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::lang::{tr, Lang};

const SHOW_AFTER: Duration = Duration::from_millis(20);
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
static BOARD: Mutex<Vec<Row>> = Mutex::new(Vec::new());
static LIVE: AtomicUsize = AtomicUsize::new(0);
/// Terminal width the live frame was last drawn at.
static COLS: AtomicUsize = AtomicUsize::new(0);
static STREAMED: AtomicBool = AtomicBool::new(false);

#[derive(Clone)]
struct Row {
    module: String,
    id: String,
    name: String,
    name_w: usize,
    /// 0 pending, 1 running, 2 finished.
    state: u8,
    summary: String,
    detail: String,
}

unsafe extern "C" {
    fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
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
    if !ENABLED.load(Ordering::Relaxed)
        && !SHOWN.load(Ordering::Relaxed)
        && LIVE.load(Ordering::Relaxed) == 0
    {
        return;
    }
    // Never block the signal thread behind a terminal write. Ctrl-C still exits 130.
    let Ok(_guard) = WRITE.try_lock() else {
        return;
    };
    erase_live_locked();
}

/// The process already wrote the report to stdout, so `main` must not write it again.
pub fn streamed() -> bool {
    STREAMED.load(Ordering::Relaxed)
}

pub fn mark_streamed() {
    STREAMED.store(true, Ordering::Relaxed);
}

/// Color terminal: the exercise list is redrawn in place.
pub fn board_on() -> bool {
    enabled() && !PLAIN.load(Ordering::Relaxed)
}

pub fn arm_roster(items: &[(&str, &str, &str)]) {
    if !board_on() {
        return;
    }
    let mut width: Vec<(String, usize)> = Vec::new();
    for (module, _, name) in items {
        let n = name.chars().count();
        if let Some(slot) = width.iter_mut().find(|(m, _)| m == module) {
            slot.1 = slot.1.max(n);
        } else {
            width.push(((*module).to_string(), n));
        }
    }
    let rows = items
        .iter()
        .map(|(module, id, name)| Row {
            name_w: width
                .iter()
                .find(|(m, _)| m == module)
                .map(|(_, w)| *w)
                .unwrap_or(0),
            module: (*module).to_string(),
            id: (*id).to_string(),
            name: (*name).to_string(),
            state: 0,
            summary: String::new(),
            detail: String::new(),
        })
        .collect();
    if let Ok(mut board) = BOARD.lock() {
        *board = rows;
    }
}

pub fn exercise_begin(module: &str, id: &str) {
    if !board_on() {
        return;
    }
    if let Ok(mut board) = BOARD.lock() {
        if let Some(row) = board.iter_mut().find(|r| r.module == module && r.id == id) {
            row.state = 1;
        }
    }
}

pub fn exercise_scored(module: &str, id: &str, summary: String, detail: String) {
    if !board_on() {
        return;
    }
    if let Ok(mut board) = BOARD.lock() {
        if let Some(row) = board.iter_mut().find(|r| r.module == module && r.id == id) {
            row.state = 2;
            row.summary = summary;
            row.detail = detail;
        }
    }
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
    let frame = FRAMES[mem.frame % FRAMES.len()];
    let size = term_cells();
    let board = match size {
        Some(size) if board_lines_ready() => {
            mem.frame = mem.frame.wrapping_add(1);
            Some((size, compose_board(lang, frame, body.as_deref())))
        }
        _ => None,
    };
    let _guard = lock(&WRITE);
    if STOP.load(Ordering::Relaxed) {
        return;
    }
    if prep_note {
        erase_live_locked();
        emit_line(&prepared_line(lang, view.prep_compiled, false));
        mem.prep_announced = true;
    }
    if leak_note {
        erase_live_locked();
        emit_line(&prepared_line(lang, view.leak_compiled, true));
        mem.leak_announced = true;
    }
    if let Some((size, lines)) = board {
        paint_board_locked(size, &lines);
    } else if let Some(body) = body {
        mem.frame = mem.frame.wrapping_add(1);
        if LIVE.load(Ordering::Relaxed) > 0 {
            // The size stopped being readable: drop the board for the status line.
            erase_live_locked();
        }
        paint(&frame_line(frame, &body));
    } else {
        erase_shown();
    }
}

fn settle(lang: Lang, mem: &mut Memory) {
    if INTERRUPT.load(Ordering::Relaxed) {
        let _guard = lock(&WRITE);
        erase_live_locked();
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
        erase_live_locked();
        emit_line(&prepared_line(lang, view.prep_compiled, false));
        mem.prep_announced = true;
    }
    if leak_note {
        erase_live_locked();
        emit_line(&prepared_line(lang, view.leak_compiled, true));
        mem.leak_announced = true;
    }
    erase_live_locked();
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

fn board_lines_ready() -> bool {
    if !board_on() {
        return false;
    }
    BOARD.lock().map(|b| !b.is_empty()).unwrap_or(false)
}

fn compose_board(lang: Lang, frame: char, status: Option<&str>) -> (Vec<String>, Vec<String>) {
    let rows = BOARD.lock().map(|b| b.clone()).unwrap_or_default();
    let mut main = Vec::new();
    if let Some(status) = status {
        main.push(frame_line(frame, status));
    }
    let mut module = String::new();
    let mut details = Vec::new();
    let mut any_detail = false;
    for row in &rows {
        if row.module != module {
            module.clone_from(&row.module);
            main.push(format!(
                "\x1b[1m{}\x1b[0m",
                crate::render::module_title(&module)
            ));
        }
        main.push(row_text(row, frame));
        if row.detail.trim().is_empty() {
            continue;
        }
        if !any_detail {
            details.push(String::new());
            details.push(format!("\x1b[1m{}\x1b[0m", tr(lang, "details")));
            any_detail = true;
        }
        for line in row.detail.trim_end_matches('\n').split('\n') {
            details.push(line.to_string());
        }
    }
    (main, details)
}

fn row_text(row: &Row, frame: char) -> String {
    if row.state == 2 && !row.summary.is_empty() {
        return row.summary.clone();
    }
    let name = pad_cols(&row.name, row.name_w);
    if row.state == 1 {
        format!("  {frame:<4}  \x1b[2m{}  {name}\x1b[0m", row.id)
    } else {
        format!("\x1b[2m  {:<4}  {}  {name}\x1b[0m", "·", row.id)
    }
}

fn pad_cols(text: &str, width: usize) -> String {
    let n = text.chars().count();
    if n >= width {
        text.to_string()
    } else {
        format!("{text}{}", " ".repeat(width - n))
    }
}

fn arrange(main: &[String], details: &[String], cols: usize, rows: usize) -> Vec<String> {
    let cols = cols.max(8);
    let budget = rows.saturating_sub(1).max(1);
    let main_budget = budget.min(main.len().max(1));
    let mut out = window(main, cols, main_budget);
    let rest = budget.saturating_sub(out.len());
    if rest == 0 || details.is_empty() {
        return out;
    }
    let clipped: Vec<String> = details.iter().map(|l| clip_visible(l, cols)).collect();
    if clipped.len() <= rest {
        out.extend(clipped);
    } else if rest == 1 {
        out.push(clip_visible("  …", cols));
    } else {
        out.extend(clipped.into_iter().take(rest - 1));
        out.push(clip_visible("  …", cols));
    }
    out
}

fn window(lines: &[String], cols: usize, budget: usize) -> Vec<String> {
    if lines.is_empty() || budget == 0 {
        return Vec::new();
    }
    let clipped: Vec<String> = lines.iter().map(|l| clip_visible(l, cols)).collect();
    if clipped.len() <= budget {
        return clipped;
    }
    let pin = usize::from(clipped[0].contains("..."));
    let body_budget = budget.saturating_sub(pin);
    if body_budget == 0 {
        return clipped.into_iter().take(budget).collect();
    }
    let body = &clipped[pin..];
    let focus = body
        .iter()
        .position(|l| FRAMES.iter().any(|frame| l.contains(*frame)))
        .or_else(|| body.iter().position(|l| l.contains('·')))
        .unwrap_or(0);
    let mut start = focus.saturating_sub(body_budget / 2);
    if start + body_budget > body.len() {
        start = body.len().saturating_sub(body_budget);
    }
    let mut end = (start + body_budget).min(body.len());
    if start > 0 {
        end = end.saturating_sub(1);
    }
    if end < body.len() && end > start {
        end -= 1;
    }
    if end <= start {
        end = (start + 1).min(body.len());
    }
    let mut out = Vec::new();
    if pin == 1 {
        out.push(clipped[0].clone());
    }
    if start > 0 {
        out.push(format!("  … {start} more"));
    }
    out.extend(body[start..end].iter().cloned());
    if end < body.len() {
        out.push(format!("  … {} more", body.len() - end));
    }
    out.truncate(budget.max(1));
    out
}

/// Clip a line to `cols - 1` terminal cells, so every live line fills exactly
/// one row and never reaches the last column. Tabs are expanded and other
/// control characters dropped first (see `sanitize`).
fn clip_visible(text: &str, cols: usize) -> String {
    let limit = cols.saturating_sub(1).max(1);
    let clean = sanitize(text);
    if visual_width(&clean) <= limit {
        return clean;
    }
    // The ellipsis goes inside the limit, so a clipped line is still at most
    // `cols - 1` wide. A line that reached the last column wraps at once on
    // some terminals, and the frame then grew by a row on every redraw.
    let keep = limit - 1;
    let mut out = String::new();
    let mut vis = 0usize;
    let mut chars = clean.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // `sanitize` left only CSI sequences: ESC '[' params final.
            out.push(c);
            if let Some(open) = chars.next() {
                out.push(open);
            }
            for d in chars.by_ref() {
                out.push(d);
                if ('@'..='~').contains(&d) {
                    break;
                }
            }
            continue;
        }
        let w = char_width(c);
        if vis + w > keep {
            break;
        }
        out.push(c);
        vis += w;
    }
    out.push('…');
    out.push_str("\x1b[0m");
    out
}

/// Make a line safe to measure: expand tabs to spaces, keep CSI color
/// sequences, drop every other control character. Compiler output in the
/// details carries real tabs (42 code is tab-indented) and `\r`. A tab was
/// counted as one cell but drawn as up to eight, the line wrapped, the frame
/// took more rows than `LIVE` recorded, the cursor-up fell short, and every
/// redraw was printed below the previous one.
fn sanitize(text: &str) -> String {
    const TAB: usize = 8;
    let mut out = String::with_capacity(text.len());
    let mut vis = 0usize;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.peek() == Some(&'[') {
                out.push(c);
                out.push('[');
                chars.next();
                for d in chars.by_ref() {
                    out.push(d);
                    if ('@'..='~').contains(&d) {
                        break;
                    }
                }
            } else {
                chars.next();
            }
            continue;
        }
        if c == '\t' {
            let spaces = TAB - vis % TAB;
            out.extend(std::iter::repeat(' ').take(spaces));
            vis += spaces;
            continue;
        }
        if c.is_control() {
            continue;
        }
        out.push(c);
        vis += char_width(c);
    }
    out
}

/// Terminal cells a character takes: 0 for combining marks and zero-width
/// characters, 2 for East Asian wide characters and emoji, 1 otherwise.
/// A small table, not full Unicode: enough that a wide character in a name
/// or an output cannot wrap a live line behind the row count.
fn char_width(c: char) -> usize {
    let u = c as u32;
    match u {
        0x0300..=0x036F | 0x200B..=0x200F | 0x2060..=0x2064 | 0xFE00..=0xFE0F | 0xFEFF => 0,
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F680..=0x1F6FF
        | 0x1F900..=0x1F9FF
        | 0x1FA70..=0x1FAFF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

fn paint_board_locked((cols, rows): (usize, usize), parts: &(Vec<String>, Vec<String>)) {
    let lines = arrange(&parts.0, &parts.1, cols, rows);
    if lines.is_empty() {
        erase_live_locked();
        return;
    }
    let prev = LIVE.load(Ordering::Relaxed);
    if prev == 0 {
        // The single-line status spinner may still be on this row.
        erase_shown();
    }
    let last = COLS.swap(cols, Ordering::Relaxed);
    let (buf, occupied) = frame_bytes(prev, last, &lines, cols);
    raw_write(&buf);
    LIVE.store(occupied, Ordering::Relaxed);
    SHOWN.store(false, Ordering::Relaxed);
    WIDTH.store(0, Ordering::Relaxed);
}

fn erase_live_locked() {
    let n = LIVE.load(Ordering::Relaxed);
    if n == 0 {
        erase_shown();
        return;
    }
    let last = COLS.swap(0, Ordering::Relaxed);
    if term_cells().is_some_and(|(cols, _)| shrunk(last, cols)) {
        // The frame was rewrapped by the resize: its row count is unknown.
        raw_write(b"\r\x1b[H\x1b[J\x1b[?25h");
    } else {
        raw_write(&erase_board(n));
    }
    LIVE.store(0, Ordering::Relaxed);
}

/// The terminal got narrower since the last frame. Terminals rewrap the rows
/// already on screen, so the previous frame now covers more rows than `LIVE`
/// says, and a cursor-up of `LIVE` rows would leave its top part behind.
fn shrunk(last_cols: usize, cols: usize) -> bool {
    last_cols > 0 && cols < last_cols
}

/// Bytes for one frame, given the width the previous frame was drawn at.
/// After a shrink the screen is cleared and the frame drawn from the top,
/// the only position still known.
fn frame_bytes(
    prev_rows: usize,
    last_cols: usize,
    lines: &[String],
    cols: usize,
) -> (Vec<u8>, usize) {
    if prev_rows > 0 && shrunk(last_cols, cols) {
        let mut buf = b"\r\x1b[H\x1b[J".to_vec();
        let (rest, occupied) = repaint(0, lines, cols);
        buf.extend(rest);
        return (buf, occupied);
    }
    repaint(prev_rows, lines, cols)
}

/// Bytes for one live frame.
///
/// Every row ends with `\r\n`, so the cursor sits on the next row and the
/// upward move is exactly the number of rows occupied. Carriage return comes
/// before cursor-up: Terminal.app and iTerm ignore `CSI A` while the cursor
/// is in the deferred-wrap state at the last column, and the next frame is
/// then printed under the previous one. `\x1b[J` clears whatever that move
/// leaves below. Lines are clipped to `cols - 1` so a frame never ends in
/// that wrap state.
fn repaint(prev_rows: usize, lines: &[String], cols: usize) -> (Vec<u8>, usize) {
    let cols = cols.max(2);
    let clipped: Vec<String> = lines.iter().map(|line| clip_visible(line, cols)).collect();
    let occupied = clipped
        .iter()
        .map(|line| row_span(line, cols))
        .sum::<usize>()
        .max(1);
    let mut buf = Vec::new();
    if prev_rows == 0 {
        buf.extend_from_slice(b"\x1b[?25l");
    } else {
        buf.push(b'\r');
        buf.extend(format!("\x1b[{prev_rows}A").as_bytes());
        buf.extend_from_slice(b"\r\x1b[J");
    }
    for line in &clipped {
        buf.extend(line.as_bytes());
        buf.extend_from_slice(b"\r\n");
    }
    (buf, occupied)
}

fn erase_board(rows: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.push(b'\r');
    if rows > 0 {
        buf.extend(format!("\x1b[{rows}A").as_bytes());
    }
    buf.extend_from_slice(b"\r\x1b[J\x1b[?25h");
    buf
}

fn row_span(line: &str, cols: usize) -> usize {
    let cols = cols.max(1);
    let width = visual_width(line);
    if width == 0 {
        1
    } else {
        width.div_ceil(cols).max(1)
    }
}

fn visual_width(text: &str) -> usize {
    let mut n = 0usize;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.next() == Some('[') {
                for d in chars.by_ref() {
                    if ('@'..='~').contains(&d) {
                        break;
                    }
                }
            }
            continue;
        }
        n += char_width(c);
    }
    n
}

#[cfg(target_os = "linux")]
const TIOCGWINSZ: c_ulong = 0x5413;
#[cfg(target_os = "macos")]
const TIOCGWINSZ: c_ulong = 0x40087468;

#[repr(C)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

unsafe extern "C" {
    // `int ioctl(int, unsigned long, ...)` is variadic. On Apple Silicon
    // variadic arguments are passed on the stack, so the old fixed-arity
    // declaration handed ioctl a garbage pointer: the size read failed (or
    // wrote to a random address), the board assumed 80x24, and in a shorter
    // window the frame scrolled off the top, out of reach of the cursor-up,
    // so every redraw was printed under the previous one.
    fn ioctl(fd: i32, req: c_ulong, ...) -> i32;
}

fn winsize(fd: i32) -> Option<(usize, usize)> {
    let mut ws = Winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    let rc = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws as *mut Winsize) };
    (rc == 0 && ws.ws_col >= 20 && ws.ws_row >= 4).then(|| (ws.ws_col as usize, ws.ws_row as usize))
}

/// Columns and rows of the terminal, or `None` when no standard stream can
/// tell. Without a known height the board cannot be kept on screen, so the
/// single status line is used instead.
fn term_cells() -> Option<(usize, usize)> {
    [2, 1, 0].into_iter().find_map(winsize)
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
        let n = unsafe { write(2, buf[off..].as_ptr().cast(), buf.len() - off) };
        if n > 0 {
            off += n as usize;
            continue;
        }
        if n < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
        }
        break;
    }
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
    LIVE.store(0, Ordering::Relaxed);
    COLS.store(0, Ordering::Relaxed);
    STREAMED.store(false, Ordering::Relaxed);
    if let Ok(mut slot) = MODULE.lock() {
        slot.clear();
    }
    if let Ok(mut board) = BOARD.lock() {
        board.clear();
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

    #[test]
    fn a_short_terminal_keeps_the_running_exercise() {
        let mut lines = vec!["⠋ Preparing tests (1/40)...".to_string()];
        for i in 0..30 {
            let mark = if i == 20 { '⠋' } else { '·' };
            lines.push(format!("  {mark}  ex{i:02}  name"));
        }
        let shown = window(&lines, 80, 8);
        assert!(shown.len() <= 8, "{shown:?}");
        assert!(shown[0].contains("Preparing tests"), "{shown:?}");
        assert!(
            shown.iter().any(|l| l.contains('⠋') && l.contains("ex20")),
            "{shown:?}"
        );
        assert!(shown.iter().any(|l| l.contains("more")), "{shown:?}");
    }

    #[test]
    fn repaint_replaces_the_previous_frame() {
        let first = vec!["alpha".to_string(), "beta".to_string(), "gamma".to_string()];
        let (bytes, rows) = repaint(0, &first, 40);
        assert_eq!(rows, 3);
        assert!(bytes.windows(6).any(|w| w == b"\x1b[?25l"));
        let second = vec!["ALPHA".to_string(), "BETA".to_string(), "GAMMA".to_string()];
        let (next, rows) = repaint(rows, &second, 40);
        assert_eq!(rows, 3);
        assert!(
            next.windows(4).any(|w| w == b"\x1b[3A"),
            "cursor-up missing: {next:?}"
        );
        assert!(
            next.windows(3).any(|w| w == b"\x1b[J"),
            "erase-down missing: {next:?}"
        );
        // Carriage return before cursor-up, so a deferred wrap cannot swallow it.
        let up = next.windows(4).position(|w| w == b"\x1b[3A").unwrap();
        assert_eq!(next[up - 1], b'\r');
        let mut stream = bytes;
        stream.extend(next);
        for _ in 0..6 {
            let (again, _) = repaint(3, &second, 40);
            stream.extend(again);
        }
        let screen = emulate(&stream, 40, 24);
        let text = screen_text(&screen);
        assert_eq!(text.matches("ALPHA").count(), 1, "{text}");
        assert_eq!(text.matches("alpha").count(), 0, "{text}");
        assert_eq!(
            screen.scrollback, 0,
            "frames scrolled instead of overwriting"
        );
        assert!(text.contains("BETA") && text.contains("GAMMA"), "{text}");
    }

    #[test]
    fn a_full_width_line_is_clipped_before_it_can_stick_the_cursor() {
        let long = "x".repeat(40);
        let (bytes, rows) = repaint(0, &[long], 10);
        assert_eq!(rows, 1, "a clipped line occupies one row");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains('…'), "{text}");
        assert_eq!(row_span(&clip_visible(&"y".repeat(30), 10), 10), 1);
    }

    #[test]
    fn clip_keeps_short_lines_and_marks_long_ones() {
        assert_eq!(clip_visible("abcd", 20), "abcd");
        let long = clip_visible(&"x".repeat(40), 10);
        assert!(long.contains('…'), "{long}");
        assert!(long.len() < 40, "{long}");
    }

    /// The size must come back through the variadic `ioctl`. With the old
    /// fixed-arity declaration this read failed on Apple Silicon and the
    /// board assumed 80x24 in any window.
    #[test]
    fn terminal_size_is_read_from_a_real_pty() {
        unsafe extern "C" {
            fn openpty(
                amaster: *mut i32,
                aslave: *mut i32,
                name: *mut i8,
                termp: *const c_void,
                winp: *const Winsize,
            ) -> i32;
            fn close(fd: i32) -> i32;
        }
        for (cols, rows) in [(37u16, 11u16), (132, 9)] {
            let ws = Winsize {
                ws_row: rows,
                ws_col: cols,
                ws_xpixel: 0,
                ws_ypixel: 0,
            };
            let (mut master, mut slave) = (-1, -1);
            let rc = unsafe {
                openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null(),
                    &ws,
                )
            };
            assert_eq!(rc, 0, "openpty");
            let got = winsize(slave);
            unsafe {
                close(slave);
                close(master);
            }
            assert_eq!(got, Some((cols as usize, rows as usize)));
        }
        // A pipe or file is not a terminal: no size, so no board.
        let file = std::fs::File::open("Cargo.toml").unwrap();
        assert_eq!(winsize(std::os::unix::io::AsRawFd::as_raw_fd(&file)), None);
    }

    #[test]
    fn tabs_and_carriage_returns_in_details_stay_on_one_row() {
        let detail = "main.c:3:5: error\r\n\t\t\tint\tx = ft_strlen(\"a\");\t\t\t\t\t\t// x";
        let lines: Vec<String> = detail.split('\n').map(str::to_string).collect();
        for line in &lines {
            let clipped = clip_visible(line, 40);
            assert!(
                !clipped.contains('\t') && !clipped.contains('\r'),
                "{clipped:?}"
            );
            assert!(visual_width(&clipped) < 40, "{clipped:?}");
            assert_eq!(row_span(&clipped, 40), 1);
        }
        assert_eq!(clip_visible("a\tb", 40), "a       b");
        let (first, rows) = repaint(0, &lines, 40);
        let mut stream = first;
        for _ in 0..5 {
            let (again, n) = repaint(rows, &lines, 40);
            assert_eq!(n, rows);
            stream.extend(again);
        }
        let text = screen_text(&emulate(&stream, 40, 24));
        assert_eq!(text.matches("error").count(), 1, "{text}");
    }

    #[test]
    fn a_clipped_line_never_reaches_the_last_column() {
        for cols in [10, 20, 80] {
            let clipped = clip_visible(&"x".repeat(200), cols);
            assert_eq!(visual_width(&clipped), cols - 1, "{clipped:?}");
            let colored = clip_visible(&format!("\x1b[31m{}\x1b[0m", "y".repeat(200)), cols);
            assert_eq!(visual_width(&colored), cols - 1, "{colored:?}");
        }
        // Colors do not count as visible cells.
        assert_eq!(clip_visible("\x1b[1mabc\x1b[0m", 10), "\x1b[1mabc\x1b[0m");
    }

    #[test]
    fn wide_characters_count_two_cells() {
        assert_eq!(visual_width("漢字"), 4);
        assert_eq!(visual_width("ok 🚀"), 5);
        assert_eq!(visual_width("e\u{301}"), 1);
        let clipped = clip_visible(&"漢".repeat(50), 21);
        assert!(visual_width(&clipped) < 21, "{clipped:?}");
        assert_eq!(row_span(&clipped, 21), 1);
        // Tab stops after a wide character.
        assert_eq!(sanitize("漢\tx"), "漢      x");
        let lines = vec!["漢".repeat(40), "名前".repeat(30)];
        let (first, rows) = repaint(0, &lines, 30);
        assert_eq!(rows, 2);
        let mut stream = first;
        for _ in 0..4 {
            stream.extend(repaint(rows, &lines, 30).0);
        }
        let screen = emulate(&stream, 30, 10);
        assert_eq!(screen.scrollback, 0, "{}", screen_text(&screen));
        assert_eq!(
            screen_text(&screen)
                .lines()
                .filter(|l| !l.is_empty())
                .count(),
            2
        );
    }

    #[test]
    fn a_narrower_terminal_clears_and_redraws_from_the_top() {
        let lines: Vec<String> = (0..4)
            .map(|i| format!("row {i} {}", "z".repeat(40)))
            .collect();
        let (first, rows) = frame_bytes(0, 0, &lines, 80);
        assert!(!first.windows(3).any(|w| w == b"\x1b[H"));
        let (same, _) = frame_bytes(rows, 80, &lines, 80);
        assert!(same.windows(4).any(|w| w == b"\x1b[4A"));
        let (wider, _) = frame_bytes(rows, 60, &lines, 80);
        assert!(!wider.windows(3).any(|w| w == b"\x1b[H"));
        let (narrow, n) = frame_bytes(rows, 80, &lines, 30);
        assert!(narrow.windows(3).any(|w| w == b"\x1b[H"), "{narrow:?}");
        assert!(!narrow.windows(4).any(|w| w == b"\x1b[4A"));
        assert_eq!(n, 4);
        let mut stream = first;
        stream.extend(narrow);
        let text = screen_text(&emulate(&stream, 80, 24));
        assert_eq!(text.matches("row 0").count(), 1, "{text}");
        assert!(shrunk(80, 30) && !shrunk(80, 80) && !shrunk(30, 80) && !shrunk(0, 30));
    }

    #[test]
    fn long_details_on_a_short_terminal_never_scroll() {
        let (cols, height) = (50, 12);
        let mut main = vec!["⠋ Grading C00 (2/9)...".to_string()];
        for i in 0..9 {
            main.push(format!("  ·     ex{i:02}  ft_name_{i}"));
        }
        let mut stream = Vec::new();
        let mut prev = 0;
        for frame in 0..20 {
            // The details grow and shrink between frames, with tabs and long lines.
            let details: Vec<String> = (0..(frame * 3) % 17)
                .map(|i| format!("\t\tline {i} {}", "w".repeat(i * 7)))
                .collect();
            let lines = arrange(&main, &details, cols, height);
            assert!(lines.len() < height, "{} lines", lines.len());
            let (bytes, rows) = repaint(prev, &lines, cols);
            stream.extend(bytes);
            prev = rows;
        }
        let screen = emulate(&stream, cols, height);
        let text = screen_text(&screen);
        assert_eq!(screen.scrollback, 0, "{text}");
        assert_eq!(text.matches("Grading C00").count(), 1, "{text}");
    }

    #[test]
    fn a_shorter_frame_leaves_nothing_of_the_longer_one() {
        let long: Vec<String> = (0..8).map(|i| format!("old {i}")).collect();
        let short = vec!["new 0".to_string(), "new 1".to_string()];
        let (mut stream, rows) = repaint(0, &long, 40);
        stream.extend(repaint(rows, &short, 40).0);
        let text = screen_text(&emulate(&stream, 40, 24));
        assert!(!text.contains("old"), "{text}");
        assert!(text.contains("new 0") && text.contains("new 1"), "{text}");
    }

    /// Second cell of a wide character on the emulated screen.
    const WIDE_TAIL: char = '\u{0}';

    struct Term {
        cells: Vec<Vec<char>>,
        row: usize,
        col: usize,
        scrollback: usize,
        height: usize,
        width: usize,
    }

    fn emulate(bytes: &[u8], width: usize, height: usize) -> Term {
        let mut term = Term {
            cells: vec![Vec::new()],
            row: 0,
            col: 0,
            scrollback: 0,
            height,
            width,
        };
        let text = String::from_utf8_lossy(bytes);
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\u{1b}' {
                if chars.peek() == Some(&'[') {
                    chars.next();
                    let mut num = String::new();
                    let mut end = ' ';
                    for d in chars.by_ref() {
                        if d.is_ascii_digit() {
                            num.push(d);
                        } else if ('@'..='~').contains(&d) {
                            end = d;
                            break;
                        }
                    }
                    let n = num.parse::<usize>().unwrap_or(1);
                    if end == 'A' {
                        term.row = term.row.saturating_sub(n.max(1));
                    } else if end == 'H' {
                        term.row = 0;
                        term.col = 0;
                    } else if end == 'J' {
                        term.erase_down();
                    } else if end == 'K' && (num == "2" || num.is_empty()) {
                        if term.row < term.cells.len() {
                            term.cells[term.row].clear();
                        }
                        term.col = 0;
                    }
                }
                continue;
            }
            match c {
                '\r' => term.col = 0,
                '\n' => term.feed(),
                _ => term.put(c),
            }
        }
        term
    }

    impl Term {
        fn feed(&mut self) {
            self.row += 1;
            self.col = 0;
            while self.cells.len() <= self.row {
                self.cells.push(Vec::new());
            }
            if self.row >= self.height {
                let extra = self.row + 1 - self.height;
                self.cells.drain(0..extra);
                self.scrollback += extra;
                self.row = self.height - 1;
            }
        }

        /// Wraps as soon as a row is full (the strict model: some terminals
        /// do, others defer), and a wide character takes two cells.
        fn put(&mut self, c: char) {
            let w = char_width(c);
            if w == 0 {
                return;
            }
            if self.col + w > self.width {
                self.feed();
            }
            while self.cells.len() <= self.row {
                self.cells.push(Vec::new());
            }
            let line = &mut self.cells[self.row];
            for (k, cell) in std::iter::once(c)
                .chain(std::iter::repeat(WIDE_TAIL).take(w - 1))
                .enumerate()
            {
                let at = self.col + k;
                if at < line.len() {
                    line[at] = cell;
                } else {
                    line.resize(at, ' ');
                    line.push(cell);
                }
            }
            self.col += w;
            if self.col >= self.width {
                self.feed();
            }
        }

        fn erase_down(&mut self) {
            if self.row < self.cells.len() {
                if self.col < self.cells[self.row].len() {
                    self.cells[self.row].truncate(self.col);
                }
                self.cells.truncate(self.row + 1);
            }
        }
    }

    fn screen_text(term: &Term) -> String {
        term.cells
            .iter()
            .map(|line| line.iter().filter(|&&c| c != WIDE_TAIL).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
}
