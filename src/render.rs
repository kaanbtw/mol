use crate::lang::{tr, Lang};
use crate::model::{ModuleReport, Status, TestReport};

pub fn fmt_percent(p: f64) -> String {
    let r = (p * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 0.05 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}")
    }
}

pub fn fmt_time(ms: u128) -> String {
    let s = ms as f64 / 1000.0;
    if s < 10.0 {
        format!("{s:.2}s")
    } else {
        format!("{s:.1}s")
    }
}

fn status_tag(s: Status) -> &'static str {
    match s {
        Status::Pass => "OK",
        Status::Fail => "KO",
        Status::Crash => "CRASH",
        Status::Timeout => "TIMEOUT",
        Status::Asan => "ASAN",
        Status::Missing => "MISSING",
    }
}

pub fn render(lang: Lang, reports: &[ModuleReport]) -> String {
    let mut out = String::new();
    for rep in reports {
        render_one(lang, rep, &mut out);
    }
    if reports.len() > 1 {
        let pct = if reports.is_empty() {
            0.0
        } else {
            reports.iter().map(|r| r.percent()).sum::<f64>() / reports.len() as f64
        };
        let ms: u128 = reports.iter().map(|r| r.elapsed_ms).sum();
        out.push('\n');
        box_block(
            lang,
            &mut out,
            &tr(lang, "grand"),
            &format!("{}/100", fmt_percent(pct)),
            &[(tr(lang, "time"), fmt_time(ms))],
            &[],
        );
    }
    out
}

fn render_one(lang: Lang, rep: &ModuleReport, out: &mut String) {
    out.push_str(&format!("mol {} ({})\n", rep.module, tr(lang, "exercises")));
    if rep.stopped_early {
        out.push_str(&format!("  {}\n", tr(lang, "stopped")));
    }
    for ex in &rep.exercises {
        let mark = if ex.full_pass() { "OK" } else { "KO" };
        out.push_str(&format!(
            "\n[{mark}] {} {}  {} {}/{}\n",
            ex.id,
            ex.name,
            tr(lang, "score"),
            ex.earned,
            ex.total
        ));
        for f in &ex.forbidden {
            out.push_str(&format!("  {} {f}\n", tr(lang, "forbidden")));
        }
        for t in &ex.tests {
            push_test(out, t);
        }
        for w in &ex.warnings {
            out.push_str(&format!("  warning: {w}\n"));
        }
    }
    let warns = rep.warnings();
    out.push('\n');
    box_block(
        lang,
        out,
        &rep.module,
        &format!("{}/100", fmt_percent(rep.percent())),
        &[
            (tr(lang, "time"), fmt_time(rep.elapsed_ms)),
            (
                tr(lang, "exercises"),
                format!(
                    "{}/{}",
                    rep.exercises.iter().filter(|e| e.full_pass()).count(),
                    rep.exercises.len()
                ),
            ),
        ],
        &warns,
    );
}

fn push_test(out: &mut String, t: &TestReport) {
    out.push_str(&format!("  [{}] {}\n", status_tag(t.status), t.name));
    if t.status != Status::Pass && !t.detail.is_empty() {
        for line in t.detail.lines().take(12) {
            out.push_str(&format!("      {line}\n"));
        }
    }
}

fn box_block(
    lang: Lang,
    out: &mut String,
    title: &str,
    score: &str,
    rows: &[(&str, String)],
    warnings: &[String],
) {
    let mut lines = vec![format!("{title}  {score}")];
    for (k, v) in rows {
        lines.push(format!("{k}: {v}"));
    }
    if warnings.is_empty() {
        lines.push(format!("{}: {}", tr(lang, "warnings"), tr(lang, "none")));
    } else {
        lines.push(format!("{}:", tr(lang, "warnings")));
        for w in warnings {
            lines.push(format!("  {w}"));
        }
    }
    let width = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(20)
        .max(24);
    let bar = "+".to_string() + &"-".repeat(width + 2) + "+";
    out.push_str(&bar);
    out.push('\n');
    for l in &lines {
        let pad = width - l.chars().count();
        out.push_str(&format!("| {l}{} |\n", " ".repeat(pad)));
    }
    out.push_str(&bar);
    out.push('\n');
}
