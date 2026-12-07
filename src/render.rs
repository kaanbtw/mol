//! The grade report: a short line per exercise, then the problems.

use crate::lang::{tr, Lang};
use crate::model::{ExReport, ModuleReport, Status, TestReport};
use std::io::IsTerminal;

/// Whether the report may use color. Plain text stays the default so pipes and
/// tests keep a stable, colorless transcript.
#[derive(Clone, Copy)]
pub struct Theme {
    color: bool,
}

impl Theme {
    pub const fn plain() -> Self {
        Self { color: false }
    }

    pub const fn color() -> Self {
        Self { color: true }
    }

    /// Color only on a terminal, and only when `NO_COLOR` is unset or empty.
    pub fn detect() -> Self {
        let allowed = match std::env::var("NO_COLOR") {
            Ok(value) => value.is_empty(),
            Err(_) => true,
        };
        Self {
            color: allowed && std::io::stdout().is_terminal(),
        }
    }
}

pub fn render(lang: Lang, reports: &[ModuleReport]) -> String {
    render_with(lang, reports, Theme::plain())
}

pub(crate) fn exercise_summary(lang: Lang, theme: Theme, ex: &ExReport, name_w: usize) -> String {
    summary_line(lang, theme, ex, name_w)
}

/// Detail blocks for one exercise, without the "details" heading.
/// Empty when the exercise has nothing to expand.
pub(crate) fn exercise_detail(lang: Lang, theme: Theme, ex: &ExReport) -> String {
    let mut out = String::new();
    for block in blocks_for(ex) {
        out.push('\n');
        push_block(&mut out, lang, theme, &block);
    }
    out
}

/// The details section and the totals line. The summary lines are not included.
pub(crate) fn after_summaries(lang: Lang, theme: Theme, report: &ModuleReport) -> String {
    let mut out = String::new();
    push_rest(&mut out, lang, theme, report);
    out
}

pub(crate) fn grand_suffix(lang: Lang, theme: Theme, reports: &[ModuleReport]) -> String {
    if reports.len() < 2 {
        return String::new();
    }
    format!(
        "\n{}\n",
        totals_line(
            lang,
            theme,
            "grand",
            Count {
                passed: reports.iter().map(passed_count).sum(),
                failed: reports.iter().map(failed_count).sum(),
                warnings: reports.iter().map(|r| r.warnings().len()).sum(),
            },
            &fmt_percent(grand_percent(reports)),
            &fmt_time(reports.iter().map(|r| r.elapsed_ms).sum()),
        )
    )
}

pub fn render_with(lang: Lang, reports: &[ModuleReport], theme: Theme) -> String {
    let mut out = String::new();
    for (i, report) in reports.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        push_module(&mut out, lang, report, theme);
    }
    out.push_str(&grand_suffix(lang, theme, reports));
    out
}

pub(crate) fn module_title(module: &str) -> String {
    format!("mol {} · {module}", env!("CARGO_PKG_VERSION"))
}

fn push_module(out: &mut String, lang: Lang, report: &ModuleReport, theme: Theme) {
    line(out, &paint(theme, "1", &module_title(&report.module)));
    if report.stopped_early {
        line(
            out,
            &paint(theme, "2", &format!("  {}", tr(lang, "stopped"))),
        );
    }
    out.push('\n');
    let name_w = report
        .exercises
        .iter()
        .map(|ex| ex.name.chars().count())
        .max()
        .unwrap_or(0);
    for ex in &report.exercises {
        line(out, &summary_line(lang, theme, ex, name_w));
    }
    push_rest(out, lang, theme, report);
}

fn push_rest(out: &mut String, lang: Lang, theme: Theme, report: &ModuleReport) {
    let blocks: Vec<Block> = report.exercises.iter().flat_map(blocks_for).collect();
    if !blocks.is_empty() {
        out.push('\n');
        line(out, &paint(theme, "1", tr(lang, "details")));
        for block in &blocks {
            out.push('\n');
            push_block(out, lang, theme, block);
        }
    }
    out.push('\n');
    out.push_str(&totals_line(
        lang,
        theme,
        "totals",
        Count {
            passed: passed_count(report),
            failed: failed_count(report),
            warnings: report.warnings().len(),
        },
        &fmt_percent(report.percent()),
        &fmt_time(report.elapsed_ms),
    ));
    out.push('\n');
}

fn summary_line(lang: Lang, theme: Theme, ex: &ExReport, name_w: usize) -> String {
    let failed = !ex.full_pass();
    let status = if failed {
        tr(lang, "fail")
    } else {
        tr(lang, "pass")
    };
    let status_color = if failed { "31" } else { "32" };
    let reason = summary_reason(lang, ex);
    let reason_color = if failed {
        "31"
    } else if reason.is_empty() {
        ""
    } else {
        "33"
    };
    let mut line = String::from("  ");
    line.push_str(&paint(theme, status_color, &pad(status, 4)));
    line.push_str("  ");
    line.push_str(&paint(theme, "2", &ex.id));
    line.push_str("  ");
    let name = if reason.is_empty() {
        ex.name.clone()
    } else {
        pad(&ex.name, name_w)
    };
    line.push_str(&paint(theme, "1", &name));
    if !reason.is_empty() {
        line.push_str("  ");
        line.push_str(&paint(theme, reason_color, &reason));
    }
    line
}

fn summary_reason(lang: Lang, ex: &ExReport) -> String {
    let blocks = blocks_for(ex);
    let Some(primary) = blocks.iter().find(|b| b.issue != Issue::Warning) else {
        return warning_reason(ex);
    };
    let label = tr(lang, primary.issue.heading()).to_lowercase();
    let n = primary.len();
    if n > 1 {
        format!("{label} ({n})")
    } else {
        label
    }
}

fn warning_reason(ex: &ExReport) -> String {
    let Some(first) = ex.warnings.first() else {
        return String::new();
    };
    let shown = clip_chars(first, 72);
    let extra = ex.warnings.len() - 1;
    if extra > 0 {
        format!("{shown} +{extra}")
    } else {
        shown
    }
}

fn push_block(out: &mut String, lang: Lang, theme: Theme, block: &Block) {
    let heading = format!("{} · {}", block.id, tr(lang, block.issue.heading()));
    let color = if block.issue == Issue::Warning {
        "1;33"
    } else {
        "1;31"
    };
    line(out, &paint(theme, color, &heading));
    let note_color = if block.issue == Issue::Warning {
        "33"
    } else {
        "2"
    };
    for note in &block.notes {
        line(out, &format!("  {}", paint(theme, note_color, note)));
    }
    for test in &block.tests {
        line(out, &format!("  {}", paint(theme, "2", &test.name)));
        push_detail(out, lang, theme, &test.detail);
    }
}

fn push_detail(out: &mut String, lang: Lang, theme: Theme, detail: &str) {
    if detail.trim().is_empty() {
        return;
    }
    if let Some((expected, got, extra)) = parse_io(detail) {
        push_diff(out, lang, theme, &expected, &got);
        let extra = expand_newlines(&extra);
        let extra = extra.trim();
        if !extra.is_empty() {
            push_clipped(out, theme, extra, 8, 100);
        }
        return;
    }
    let detail = expand_newlines(detail);
    push_clipped(out, theme, detail.trim(), 12, 120);
}

fn push_diff(out: &mut String, lang: Lang, theme: Theme, expected: &str, got: &str) {
    let (expected, expected_cut) = clip_flag(expected, 96);
    let (got, got_cut) = clip_flag(got, 96);
    let at = first_diff(&expected, &got);
    let label_w = tr(lang, "expected")
        .chars()
        .count()
        .max(tr(lang, "got").chars().count());
    let truncated = tr(lang, "truncated");
    line(
        out,
        &io_line(
            theme,
            &pad(tr(lang, "expected"), label_w),
            &expected,
            at,
            "32",
            expected_cut.then_some(truncated),
        ),
    );
    line(
        out,
        &io_line(
            theme,
            &pad(tr(lang, "got"), label_w),
            &got,
            at,
            "31",
            got_cut.then_some(truncated),
        ),
    );
    if let Some(at) = at {
        let caret = format!(
            "{}{}",
            " ".repeat(4 + label_w + 2 + at),
            paint(theme, "2", "^")
        );
        line(out, &caret);
    }
}

fn io_line(
    theme: Theme,
    label: &str,
    value: &str,
    at: Option<usize>,
    diff_color: &str,
    truncated: Option<&str>,
) -> String {
    let mut line = format!("    {}  ", paint(theme, "2", label));
    line.push_str(&paint_diff(theme, value, at, diff_color));
    if let Some(truncated) = truncated {
        line.push(' ');
        line.push_str(&paint(theme, "2", &format!("… {truncated}")));
    }
    line
}

struct Count {
    passed: usize,
    failed: usize,
    warnings: usize,
}

fn paint_diff(theme: Theme, text: &str, at: Option<usize>, code: &str) -> String {
    let Some(at) = at else {
        return text.to_string();
    };
    let (head, tail) = split_chars(text, at);
    if tail.is_empty() {
        return text.to_string();
    }
    format!("{}{}", head, paint(theme, code, tail))
}

fn push_clipped(out: &mut String, theme: Theme, text: &str, max_lines: usize, max_chars: usize) {
    let lines: Vec<&str> = text.lines().collect();
    for line_text in lines.iter().take(max_lines) {
        let (shown, cut) = clip_flag(line_text, max_chars);
        let mut row = format!("    {}", paint(theme, "2", &shown));
        if cut {
            row.push(' ');
            row.push_str(&paint(theme, "2", "…"));
        }
        line(out, &row);
    }
    if lines.len() > max_lines {
        line(out, &paint(theme, "2", "    …"));
    }
}

fn totals_line(
    lang: Lang,
    theme: Theme,
    label: &str,
    count: Count,
    score: &str,
    time: &str,
) -> String {
    let fail_color = if count.failed == 0 { "2" } else { "31" };
    let warn_color = if count.warnings == 0 { "2" } else { "33" };
    let warn_text = if count.warnings == 0 {
        tr(lang, "none").to_string()
    } else {
        count.warnings.to_string()
    };
    let passed = count.passed;
    let failed = count.failed;
    format!(
        "{}  {}{}{}{}{}{}{}{}{}",
        paint(theme, "1", tr(lang, label)),
        paint(theme, "32", &format!("{passed} {}", tr(lang, "passed"))),
        paint(theme, "2", " · "),
        paint(
            theme,
            fail_color,
            &format!("{failed} {}", tr(lang, "failed"))
        ),
        paint(theme, "2", " · "),
        paint(theme, "1", &format!("{score}/100")),
        paint(theme, "2", " · "),
        paint(theme, "2", time),
        paint(theme, "2", &format!(" · {}: ", tr(lang, "warnings"))),
        paint(theme, warn_color, &warn_text),
    )
}

fn passed_count(report: &ModuleReport) -> usize {
    report.exercises.iter().filter(|ex| ex.full_pass()).count()
}

fn failed_count(report: &ModuleReport) -> usize {
    report.exercises.len() - passed_count(report)
}

fn grand_percent(reports: &[ModuleReport]) -> f64 {
    if reports.is_empty() {
        return 0.0;
    }
    reports.iter().map(ModuleReport::percent).sum::<f64>() / reports.len() as f64
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Issue {
    Missing,
    Compile,
    Forbidden,
    Crash,
    Timeout,
    Leak,
    Memory,
    Wrong,
    Failed,
    Warning,
}

impl Issue {
    fn rank(self) -> u8 {
        match self {
            Self::Missing => 0,
            Self::Compile => 1,
            Self::Forbidden => 2,
            Self::Crash => 3,
            Self::Timeout => 4,
            Self::Leak => 5,
            Self::Memory => 6,
            Self::Wrong => 7,
            Self::Failed => 8,
            Self::Warning => 9,
        }
    }

    fn heading(self) -> &'static str {
        match self {
            Self::Missing => "miss_h",
            Self::Compile => "comp_h",
            Self::Forbidden => "forb_h",
            Self::Crash => "crash_h",
            Self::Timeout => "time_h",
            Self::Leak => "leak_h",
            Self::Memory => "mem_h",
            Self::Wrong => "wrong_h",
            Self::Failed => "fail_h",
            Self::Warning => "warn_h",
        }
    }
}

struct Block {
    id: String,
    issue: Issue,
    tests: Vec<TestReport>,
    notes: Vec<String>,
}

impl Block {
    fn len(&self) -> usize {
        match self.issue {
            Issue::Forbidden | Issue::Warning => self.notes.len(),
            Issue::Missing => 1,
            _ => self.tests.len(),
        }
    }
}

fn blocks_for(ex: &ExReport) -> Vec<Block> {
    let mut issues = Vec::new();
    for test in &ex.tests {
        if test.status == Status::Pass {
            continue;
        }
        let issue = classify(test);
        if !issues.contains(&issue) {
            issues.push(issue);
        }
    }
    if !ex.forbidden.is_empty() {
        issues.push(Issue::Forbidden);
    }
    if !ex.warnings.is_empty() {
        issues.push(Issue::Warning);
    }
    issues.sort_by_key(|issue| issue.rank());
    issues
        .into_iter()
        .map(|issue| Block {
            id: ex.id.clone(),
            issue,
            tests: ex
                .tests
                .iter()
                .filter(|test| test.status != Status::Pass && classify(test) == issue)
                .cloned()
                .collect(),
            notes: match issue {
                Issue::Forbidden => ex.forbidden.iter().map(|s| clean_note(s)).collect(),
                Issue::Warning => ex.warnings.clone(),
                _ => Vec::new(),
            },
        })
        .collect()
}

fn classify(test: &TestReport) -> Issue {
    match test.status {
        Status::Pass => Issue::Failed,
        Status::Timeout => Issue::Timeout,
        Status::Crash => Issue::Crash,
        Status::Missing => Issue::Missing,
        Status::Asan => {
            if test.detail.to_ascii_lowercase().contains("leak") {
                Issue::Leak
            } else {
                Issue::Memory
            }
        }
        Status::Fail => {
            if test.name == "compile" {
                Issue::Compile
            } else if parse_io(&test.detail).is_some() {
                Issue::Wrong
            } else {
                Issue::Failed
            }
        }
    }
}

fn clean_note(text: &str) -> String {
    text.trim()
        .trim_start_matches("forbidden:")
        .trim()
        .to_string()
}

fn parse_io(detail: &str) -> Option<(String, String, String)> {
    let mut lines = detail.lines();
    let expected = value_after(lines.next()?, "expected (")?;
    let got = value_after(lines.next()?, "got (")?;
    let extra = lines.collect::<Vec<_>>().join("\n");
    Some((expected, got, extra))
}

fn value_after(line: &str, prefix: &str) -> Option<String> {
    let rest = line.strip_prefix(prefix)?;
    let idx = rest.find("): ")?;
    Some(rest[idx + 3..].to_string())
}

fn first_diff(left: &str, right: &str) -> Option<usize> {
    let mut n = 0;
    for (a, b) in left.chars().zip(right.chars()) {
        if a != b {
            return Some(n);
        }
        n += 1;
    }
    if left.chars().count() != right.chars().count() {
        Some(n)
    } else {
        None
    }
}

fn split_chars(text: &str, n: usize) -> (&str, &str) {
    let mut end = text.len();
    for (i, (idx, _)) in text.char_indices().enumerate() {
        if i == n {
            end = idx;
            break;
        }
    }
    text.split_at(end)
}

fn clip_chars(text: &str, max: usize) -> String {
    clip_flag(text, max).0
}

fn clip_flag(text: &str, max: usize) -> (String, bool) {
    if text.chars().count() <= max {
        return (text.to_string(), false);
    }
    (text.chars().take(max).collect(), true)
}

fn pad(text: &str, width: usize) -> String {
    let n = text.chars().count();
    if n >= width {
        text.to_string()
    } else {
        format!("{text}{}", " ".repeat(width - n))
    }
}

fn line(out: &mut String, text: &str) {
    out.push_str(text);
    out.push('\n');
}

fn paint(theme: Theme, code: &str, text: &str) -> String {
    if !theme.color || code.is_empty() || text.is_empty() {
        return text.to_string();
    }
    format!("\x1b[{code}m{text}\x1b[0m")
}

fn fmt_percent(p: f64) -> String {
    let r = (p * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 0.05 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}")
    }
}

fn fmt_time(ms: u128) -> String {
    let seconds = ms as f64 / 1000.0;
    if seconds < 10.0 {
        format!("{seconds:.2}s")
    } else {
        format!("{seconds:.1}s")
    }
}

/// `truncate_bytes` stores newlines as the two characters `\` and `n`.
/// Expected and got stay escaped so a missing newline is visible; compiler
/// output and sanitizer reports read better with real line breaks.
fn expand_newlines(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.peek() {
                Some('n') => {
                    chars.next();
                    out.push('\n');
                }
                Some('r') => {
                    chars.next();
                    out.push('\r');
                }
                Some('t') => {
                    chars.next();
                    out.push('\t');
                }
                _ => out.push(c),
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ExReport, ModuleReport, Status, TestReport};

    fn ex(
        id: &str,
        name: &str,
        earned: u32,
        total: u32,
        tests: Vec<TestReport>,
        warnings: Vec<&str>,
        forbidden: Vec<&str>,
    ) -> ExReport {
        ExReport {
            id: id.into(),
            name: name.into(),
            earned,
            total,
            tests,
            warnings: warnings.into_iter().map(str::to_string).collect(),
            forbidden: forbidden.into_iter().map(str::to_string).collect(),
        }
    }

    fn test(name: &str, status: Status, detail: &str) -> TestReport {
        TestReport {
            name: name.into(),
            status,
            detail: detail.into(),
        }
    }

    fn mixed() -> ModuleReport {
        let long_got = "y".repeat(140);
        ModuleReport {
            module: "C00".into(),
            elapsed_ms: 4510,
            stopped_early: false,
            exercises: vec![
                ex(
                    "ex00",
                    "ft_putchar",
                    0,
                    2,
                    vec![test(
                        "chars",
                        Status::Timeout,
                        "expected (4 bytes): aZ0\\n\ngot (0 bytes): \n",
                    )],
                    vec!["unused #include <unistd.h> in ft_putchar.c"],
                    vec![],
                ),
                ex(
                    "ex03",
                    "ft_print_numbers",
                    0,
                    1,
                    vec![test(
                        "compile",
                        Status::Fail,
                        "ft_print_numbers.c:3:1: error: expected identifier",
                    )],
                    vec![],
                    vec![],
                ),
                ex(
                    "ex05",
                    "ft_print_comb",
                    0,
                    1,
                    vec![test(
                        "all",
                        Status::Fail,
                        &format!("expected (140 bytes): {}\ngot (140 bytes): {long_got}\n", "x".repeat(140)),
                    )],
                    vec![],
                    vec![],
                ),
                ex(
                    "ex06",
                    "ft_strdup",
                    0,
                    2,
                    vec![test(
                        "dup",
                        Status::Asan,
                        "expected (5 bytes): hi\\n\ngot (0 bytes): \nLeakSanitizer: detected memory leaks\n",
                    )],
                    vec![],
                    vec![],
                ),
                ex(
                    "ex07",
                    "ft_putnbr",
                    0,
                    2,
                    vec![test("basic", Status::Pass, "")],
                    vec![],
                    vec!["forbidden: printf in ft_putnbr.c"],
                ),
            ],
        }
    }

    #[test]
    fn plain_report_lists_failures_before_their_details() {
        let text = render(Lang::En, &[mixed()]);
        assert!(!text.contains('\u{1b}'));
        let summary = text.find("fail  ex05").expect("summary");
        let details = text.find("\ndetails\n").expect("details");
        let wrong = text.find("ex05 · Wrong output").expect("heading");
        assert!(summary < details && details < wrong);
        assert!(text.contains("ex00 · Timeout"));
        assert!(text.contains("ex00 · Warning"));
        assert!(text.contains("ex03 · Compile error"));
        assert!(text.contains("ex06 · Memory leak"));
        assert!(text.contains("ex07 · Forbidden function"));
        assert!(text.contains("printf in ft_putnbr.c"));
        assert!(text.contains("expected"));
        assert!(text.contains("got"));
        assert!(text.contains('^'));
        assert!(text.contains("truncated"));
        assert!(text.contains("LeakSanitizer"));
        assert!(text.contains("0 passed"));
        assert!(text.contains("5 failed"));
        assert!(text.contains("warnings: 1"));
        assert!(text.contains("unused #include"));
        let timeout_line = text.lines().find(|l| l.contains("ft_putchar")).unwrap();
        assert!(timeout_line.contains("fail"));
        assert!(timeout_line.contains("timeout"));
        assert!(text.contains("4.51s"));
    }

    #[test]
    fn color_marks_pass_fail_and_warnings() {
        let clean = ModuleReport {
            module: "C12".into(),
            elapsed_ms: 400,
            stopped_early: false,
            exercises: vec![ex(
                "ex00",
                "ft_create_elem",
                1,
                1,
                vec![test("one", Status::Pass, "")],
                vec!["unused #include <stdlib.h>"],
                vec![],
            )],
        };
        let plain = render(Lang::En, &[clean.clone()]);
        let color = render_with(Lang::En, &[clean], Theme::color());
        assert!(!plain.contains('\u{1b}'));
        assert!(plain.contains(&super::module_title("C12")));
        assert!(plain.contains("100/100"));
        assert!(plain.contains("warnings: 1"));
        assert!(plain.contains("ex00 · Warning"));
        assert!(color.contains("\x1b[32m"));
        assert!(color.contains("\x1b[33m"));
        assert!(color.contains("\x1b[1m"));
        let failed = render_with(Lang::En, &[mixed()], Theme::color());
        assert!(failed.contains("\x1b[31m"));
        assert!(failed.contains("\x1b[32m"));
    }
}
