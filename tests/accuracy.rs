//! Reference solutions score 100. Every planted mistake is caught.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use mol::lang::Lang;
use mol::model::{GradeOpts, Status};
use mol::{grade, render};

fn module_heading(module: &str) -> String {
    format!("mol {} · {module}", env!("CARGO_PKG_VERSION"))
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).unwrap();
    for ent in fs::read_dir(src).unwrap() {
        let ent = ent.unwrap();
        let to = dst.join(ent.file_name());
        if ent.file_type().unwrap().is_dir() {
            copy_dir(&ent.path(), &to);
        } else {
            fs::copy(ent.path(), &to).unwrap();
        }
    }
}

fn temp_dir(label: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "mol-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&p).unwrap();
    p
}

fn files_of(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let mut entries: Vec<_> = fs::read_dir(dir).unwrap().map(|e| e.unwrap()).collect();
        entries.sort_by_key(|e| e.file_name());
        for ent in entries {
            let path = ent.path();
            let rel = path
                .strip_prefix(base)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                out.push((rel, fs::read(&path).unwrap()));
            }
        }
    }
    walk(dir, dir, &mut out);
    out
}

fn opts(root: &Path, data: &Path, modules: &[&str], only: &[&str], strict: bool) -> GradeOpts {
    GradeOpts {
        root: root.to_path_buf(),
        modules: modules.iter().map(|s| (*s).to_string()).collect(),
        strict,
        lang: Lang::En,
        data_dir: data.to_path_buf(),
        only: only.iter().map(|s| (*s).to_string()).collect(),
        jobs: std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2),
    }
}

fn explain(reports: &[mol::model::ModuleReport]) -> String {
    let mut s = String::new();
    for rep in reports {
        for ex in &rep.exercises {
            if ex.full_pass() && ex.warnings.is_empty() && ex.forbidden.is_empty() {
                continue;
            }
            s.push_str(&format!(
                "{} {} {}/{} forbidden={:?} warnings={:?}\n",
                rep.module, ex.id, ex.earned, ex.total, ex.forbidden, ex.warnings
            ));
            for t in &ex.tests {
                if t.status != Status::Pass {
                    s.push_str(&format!("  {} {:?} {}\n", t.name, t.status, t.detail));
                }
            }
        }
    }
    if s.is_empty() {
        s = render::render(Lang::En, reports);
    }
    s
}

#[test]
fn reference_suite_scores_100_without_warnings() {
    let src = root().join("suite/reference");
    let base = temp_dir("ref");
    copy_dir(&src, &base.join("piscine"));
    let before = files_of(&base.join("piscine"));
    let data = temp_dir("data");
    let started = Instant::now();
    let reports = grade(&opts(&base.join("piscine"), &data, &[], &[], false)).expect("grade");
    let elapsed = started.elapsed();
    eprintln!(
        "reference C00-C13 debug grade: {:.2}s ({} modules)",
        elapsed.as_secs_f64(),
        reports.len()
    );
    assert!(
        reports
            .iter()
            .all(|r| (r.percent() - 100.0).abs() < 0.05 && r.warnings().is_empty()),
        "{}",
        explain(&reports)
    );
    assert_eq!(before, files_of(&base.join("piscine")));
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn wrong_solutions_are_caught() {
    let cases: Vec<serde_lite::Case> = serde_lite::load(&root().join("suite/wrong/cases.json"));
    let data = temp_dir("wrong-data");
    for case in cases {
        let base = temp_dir(&case.name);
        let module_src = root().join("suite/reference").join(&case.module);
        copy_dir(&module_src, &base.join(&case.module));
        let dest = base.join(&case.module).join(&case.exercise);
        let _ = fs::remove_dir_all(&dest);
        copy_dir(&root().join("suite/wrong").join(&case.name), &dest);
        let before = files_of(&base);
        let reports = grade(&opts(
            &base.join(&case.module),
            &data,
            &[&case.module],
            &[&case.exercise],
            false,
        ))
        .unwrap_or_else(|e| panic!("{}: {e}", case.name));
        let ex = &reports[0].exercises[0];
        let statuses: Vec<Status> = ex.tests.iter().map(|t| t.status).collect();
        let ok = match case.expect.as_str() {
            "fail" => {
                !ex.full_pass()
                    && ex.forbidden.is_empty()
                    && statuses.iter().any(|s| *s == Status::Fail)
                    && statuses
                        .iter()
                        .all(|s| !matches!(s, Status::Crash | Status::Timeout | Status::Asan))
            }
            "forbidden" => !ex.forbidden.is_empty() && ex.earned == 0,
            "asan" => statuses.iter().any(|s| *s == Status::Asan),
            "crash" => statuses.iter().any(|s| *s == Status::Crash),
            "timeout" => statuses.iter().any(|s| *s == Status::Timeout),
            "warn" => ex.full_pass() && ex.warnings.iter().any(|w| w.contains("unused #include")),
            "extra" => ex.full_pass() && ex.warnings.iter().any(|w| w.contains("extra file")),
            "compile" => ex.earned == 0 && ex.tests.iter().any(|t| t.name == "compile"),
            other => panic!("unknown expect {other}"),
        };
        assert!(
            ok,
            "{} expected {}\n{}",
            case.name,
            case.expect,
            explain(&reports)
        );
        assert_eq!(before, files_of(&base), "{} left files behind", case.name);
        let _ = fs::remove_dir_all(&base);
    }
    let _ = fs::remove_dir_all(&data);
}

fn same_exercise(a: &mol::model::ExReport, b: &mol::model::ExReport) {
    assert_eq!(a.id, b.id);
    assert_eq!(a.name, b.name);
    assert_eq!(a.earned, b.earned);
    assert_eq!(a.total, b.total);
    assert_eq!(a.warnings, b.warnings);
    assert_eq!(a.forbidden, b.forbidden);
    assert_eq!(a.tests.len(), b.tests.len());
    for (left, right) in a.tests.iter().zip(&b.tests) {
        assert_eq!(left.name, right.name);
        assert_eq!(left.status, right.status);
        assert_eq!(left.detail, right.detail);
    }
}

fn cache_objects(data: &Path) -> usize {
    let cache = data.join("cache");
    if !cache.is_dir() {
        return 0;
    }
    fs::read_dir(&cache)
        .unwrap()
        .filter(|ent| {
            ent.as_ref()
                .ok()
                .and_then(|e| e.path().extension().map(|ext| ext == "o"))
                .unwrap_or(false)
        })
        .count()
}

#[test]
fn single_exercise_matches_full_run_and_skips_the_rest() {
    let base = temp_dir("one-ex");
    copy_dir(&root().join("suite/reference/C00"), &base.join("C00"));
    let data = temp_dir("one-ex-data");
    let only = grade(&opts(
        &base.join("C00"),
        &data,
        &["C00"],
        &["EX00", "ex0"],
        false,
    ))
    .unwrap();
    assert_eq!(only[0].exercises.len(), 1);
    assert_eq!(only[0].exercises[0].id, "ex00");
    let one_objects = cache_objects(&data);
    assert!(one_objects > 0, "ex00 should cache its test mains");

    let two = grade(&opts(
        &base.join("C00"),
        &data,
        &["C00"],
        &["ex03", "ex00"],
        false,
    ))
    .unwrap();
    assert_eq!(
        two[0]
            .exercises
            .iter()
            .map(|ex| ex.id.as_str())
            .collect::<Vec<_>>(),
        vec!["ex00", "ex03"]
    );
    assert!(cache_objects(&data) > one_objects);

    let full = grade(&opts(&base.join("C00"), &data, &["C00"], &[], false)).unwrap();
    assert!(full[0].exercises.len() > two[0].exercises.len());
    for ex in &two[0].exercises {
        let from_full = full[0]
            .exercises
            .iter()
            .find(|item| item.id == ex.id)
            .unwrap();
        same_exercise(from_full, ex);
    }
    same_exercise(&full[0].exercises[0], &only[0].exercises[0]);

    for id in [
        "ex01", "ex02", "ex03", "ex04", "ex05", "ex06", "ex07", "ex08",
    ] {
        fs::remove_dir_all(base.join("C00").join(id)).unwrap();
    }
    let alone = grade(&opts(&base.join("C00"), &data, &[], &["ex00"], false)).unwrap();
    assert_eq!(alone.len(), 1);
    assert_eq!(alone[0].exercises.len(), 1);
    same_exercise(&full[0].exercises[0], &alone[0].exercises[0]);

    let err = grade(&opts(&base.join("C00"), &data, &["C00"], &["ex17"], false)).unwrap_err();
    let valid = err.split("valid: ").nth(1).expect(&err);
    assert!(err.contains("unknown exercise `ex17`"), "{err}");
    assert!(valid.split_whitespace().any(|id| id == "ex00"), "{err}");
    assert!(valid.split_whitespace().any(|id| id == "ex08"), "{err}");
    assert!(!valid.split_whitespace().any(|id| id == "ex09"), "{err}");
    assert!(!valid.split_whitespace().any(|id| id == "ex17"), "{err}");

    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn exercise_filter_skips_modules_that_lack_it() {
    let base = temp_dir("skip-mod");
    copy_dir(&root().join("suite/reference/C00"), &base.join("C00"));
    copy_dir(&root().join("suite/reference/C04"), &base.join("C04"));
    let data = temp_dir("skip-mod-data");
    let reports = grade(&opts(&base, &data, &["C00", "C04"], &["ex08"], false)).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].module, "C00");
    assert_eq!(reports[0].exercises.len(), 1);
    assert_eq!(reports[0].exercises[0].id, "ex08");
    assert!(reports[0].exercises[0].full_pass(), "{}", explain(&reports));
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn strict_stops_on_first_failure() {
    let base = temp_dir("strict");
    copy_dir(&root().join("suite/reference/C00"), &base.join("C00"));
    let dest = base.join("C00/ex01");
    let _ = fs::remove_dir_all(&dest);
    copy_dir(&root().join("suite/wrong/missing-newline"), &dest);
    let data = temp_dir("strict-data");
    let reports = grade(&opts(&base.join("C00"), &data, &["C00"], &[], true)).unwrap();
    assert!(reports[0].stopped_early);
    assert_eq!(reports[0].exercises.len(), 2);
    assert!(reports[0].exercises[0].full_pass());
    assert!(!reports[0].exercises[1].full_pass());
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn corrupt_cache_falls_back_to_a_fresh_compile() {
    let base = temp_dir("cache");
    copy_dir(&root().join("suite/reference/C01"), &base.join("C01"));
    let data = temp_dir("cache-data");
    let reports = grade(&opts(&base.join("C01"), &data, &["C01"], &["ex06"], false)).unwrap();
    assert!(reports[0].exercises[0].full_pass(), "{}", explain(&reports));
    let cache = data.join("cache");
    let mut smashed = 0;
    for ent in fs::read_dir(&cache).unwrap() {
        let path = ent.unwrap().path();
        if path.extension().and_then(|s| s.to_str()) == Some("o") {
            fs::write(&path, b"not-an-object").unwrap();
            smashed += 1;
        }
    }
    assert!(smashed > 0, "expected a cached object");
    let again = grade(&opts(&base.join("C01"), &data, &["C01"], &["ex06"], false)).unwrap();
    assert!(again[0].exercises[0].full_pass(), "{}", explain(&again));
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn two_grades_share_the_cache() {
    let base = temp_dir("par");
    copy_dir(&root().join("suite/reference/C03"), &base.join("C03"));
    let data = temp_dir("par-data");
    let left = base.clone();
    let data_l = data.clone();
    let right = base.clone();
    let data_r = data.clone();
    let a = std::thread::spawn(move || {
        grade(&opts(&left.join("C03"), &data_l, &["C03"], &[], false)).unwrap()
    });
    let b = std::thread::spawn(move || {
        grade(&opts(&right.join("C03"), &data_r, &["C03"], &[], false)).unwrap()
    });
    let a = a.join().unwrap();
    let b = b.join().unwrap();
    assert!(a[0].percent() > 99.0, "{}", explain(&a));
    assert!(b[0].percent() > 99.0, "{}", explain(&b));
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn ctrl_c_exits_130_and_leaves_the_turn_in_clean() {
    let base = temp_dir("sig");
    copy_dir(&root().join("suite/reference/C00"), &base.join("C00"));
    let dest = base.join("C00/ex00");
    let _ = fs::remove_dir_all(&dest);
    copy_dir(&root().join("suite/wrong/timeout-loop"), &dest);
    let before = files_of(&base.join("C00"));
    let data = temp_dir("sig-data");
    let tmp = temp_dir("sig-tmp");
    let mut child = Command::new(env!("CARGO_BIN_EXE_mol"))
        .args(["C00", "--path"])
        .arg(base.join("C00"))
        .env("MOL_HOME", &data)
        .env("MOL_LANG", "en")
        .env("TMPDIR", &tmp)
        .env("TMP", &tmp)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    std::thread::sleep(Duration::from_millis(400));
    libc_kill(child.id() as i32, 2);
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(130), "status {status:?}");
    assert_eq!(before, files_of(&base.join("C00")));
    let leftover: Vec<_> = fs::read_dir(&tmp)
        .unwrap()
        .flatten()
        .map(|ent| ent.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        leftover.is_empty(),
        "scratch files left in TMPDIR: {leftover:?}"
    );
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
    let _ = fs::remove_dir_all(&tmp);
}

extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

fn libc_kill(pid: i32, sig: i32) {
    unsafe { kill(pid, sig) };
}

#[test]
fn cli_version_lang_cache_and_detect() {
    let bin = env!("CARGO_BIN_EXE_mol");
    let home = temp_dir("home");
    let data = home.join(".mol");
    let version = Command::new(bin).arg("version").output().unwrap();
    assert!(version.status.success());
    let text = String::from_utf8_lossy(&version.stdout);
    assert!(text.contains("mol 1.1.0"), "{text}");
    for flag in ["--version", "-V"] {
        let out = Command::new(bin).arg(flag).output().unwrap();
        assert!(out.status.success());
        assert_eq!(out.stdout, version.stdout);
    }

    let lang = Command::new(bin)
        .args(["lang", "fr"])
        .env("MOL_HOME", &data)
        .env("HOME", &home)
        .output()
        .unwrap();
    assert!(
        lang.status.success(),
        "{}",
        String::from_utf8_lossy(&lang.stderr)
    );
    assert!(String::from_utf8_lossy(&lang.stdout).contains("fr"));

    let base = temp_dir("cli");
    copy_dir(
        &root().join("suite/reference/C01"),
        &base.join("not-a-module"),
    );
    let graded = Command::new(bin)
        .arg("--lang=en")
        .arg("--path")
        .arg(base.join("not-a-module"))
        .env("MOL_HOME", &data)
        .env("MOL_LANG", "fr")
        .output()
        .unwrap();
    assert!(
        graded.status.success(),
        "{}",
        String::from_utf8_lossy(&graded.stderr)
    );
    let out = String::from_utf8_lossy(&graded.stdout);
    assert!(out.contains("100"), "{out}");
    assert!(out.contains("warnings"), "{out}");
    assert!(
        graded.stderr.is_empty(),
        "non-tty stderr {}",
        String::from_utf8_lossy(&graded.stderr)
    );

    let cleared = Command::new(bin)
        .args(["cache", "clear"])
        .env("MOL_HOME", &data)
        .output()
        .unwrap();
    assert!(cleared.status.success());

    let bad = Command::new(bin).args(["nope"]).output().unwrap();
    assert_eq!(bad.status.code(), Some(2));

    let _ = fs::remove_dir_all(&home);
    let _ = fs::remove_dir_all(&base);
}

/// Replay carriage returns, newlines, and erase-line the way a terminal does.
/// A pty turns each `\n` into `\r\n`, so carriage return only moves the cursor.
fn terminal_text(bytes: &[u8]) -> String {
    let mut lines: Vec<Vec<char>> = vec![Vec::new()];
    let mut row = 0usize;
    let mut col = 0usize;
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
                    row = row.saturating_sub(n.max(1));
                } else if end == 'J' && (num.is_empty() || num == "0") {
                    while lines.len() <= row {
                        lines.push(Vec::new());
                    }
                    if col < lines[row].len() {
                        lines[row].truncate(col);
                    }
                    lines.truncate(row + 1);
                } else if end == 'K' {
                    while lines.len() <= row {
                        lines.push(Vec::new());
                    }
                    // `2K` clears the whole line. A bare `K` clears to the end.
                    if num == "2" || num.is_empty() {
                        lines[row].clear();
                        if num == "2" {
                            col = 0;
                        }
                    } else if col < lines[row].len() {
                        lines[row].truncate(col);
                    }
                }
            }
            continue;
        }
        match c {
            '\r' => col = 0,
            '\n' => {
                row += 1;
                col = 0;
                while lines.len() <= row {
                    lines.push(Vec::new());
                }
            }
            _ => {
                while lines.len() <= row {
                    lines.push(Vec::new());
                }
                let line = &mut lines[row];
                if col < line.len() {
                    line[col] = c;
                } else {
                    line.resize(col, ' ');
                    line.push(c);
                }
                col += 1;
            }
        }
    }
    lines
        .into_iter()
        .map(|line| line.into_iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn terminal_text_rewrites_a_block_in_place() {
    let raw = b"SPIN\nkeep\x1b[1A\r\x1b[2Kpass";
    let vis = terminal_text(raw);
    assert!(vis.contains("pass"), "{vis}");
    assert!(!vis.contains("SPIN"), "{vis}");
    assert!(vis.contains("keep"), "{vis}");
}

fn has_spinner(text: &str) -> bool {
    text.chars().any(|c| "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".contains(c))
}

/// Screens as they stood just before each cursor-up, plus the final screen.
/// A repaint starts by jumping back to the first live line, so the buffer at
/// that moment is the previous frame.
fn terminal_frames(bytes: &[u8]) -> Vec<String> {
    let mut lines: Vec<Vec<char>> = vec![Vec::new()];
    let mut row = 0usize;
    let mut col = 0usize;
    let mut frames = Vec::new();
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
                if end == 'A' && n > 0 {
                    frames.push(frame_text(&lines));
                    row = row.saturating_sub(n.max(1));
                } else if end == 'J' && (num.is_empty() || num == "0") {
                    while lines.len() <= row {
                        lines.push(Vec::new());
                    }
                    if col < lines[row].len() {
                        lines[row].truncate(col);
                    }
                    lines.truncate(row + 1);
                } else if end == 'K' {
                    while lines.len() <= row {
                        lines.push(Vec::new());
                    }
                    if num == "2" || num.is_empty() {
                        lines[row].clear();
                        if num == "2" {
                            col = 0;
                        }
                    } else if col < lines[row].len() {
                        lines[row].truncate(col);
                    }
                }
            }
            continue;
        }
        match c {
            '\r' => col = 0,
            '\n' => {
                row += 1;
                col = 0;
                while lines.len() <= row {
                    lines.push(Vec::new());
                }
            }
            _ => {
                while lines.len() <= row {
                    lines.push(Vec::new());
                }
                let line = &mut lines[row];
                if col < line.len() {
                    line[col] = c;
                } else {
                    line.resize(col, ' ');
                    line.push(c);
                }
                col += 1;
            }
        }
    }
    frames.push(frame_text(&lines));
    frames
}

fn frame_text(lines: &[Vec<char>]) -> String {
    lines
        .iter()
        .map(|line| line.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

fn exercise_rows(frame: &str) -> Vec<&str> {
    let mut rows = Vec::new();
    for line in frame.lines() {
        if line.trim() == "details" {
            break;
        }
        if exercise_id(line).is_some() {
            rows.push(line);
        }
    }
    rows
}

fn exercise_id(line: &str) -> Option<&str> {
    line.split_whitespace().find(|w| {
        w.len() == 4 && w.starts_with("ex") && w.as_bytes()[2..].iter().all(|b| b.is_ascii_digit())
    })
}

fn assert_spinners_are_sequential(raw: &[u8]) {
    let frames = terminal_frames(raw);
    let mut spun = Vec::new();
    for frame in &frames {
        let rows = exercise_rows(frame);
        let running: Vec<usize> = rows
            .iter()
            .enumerate()
            .filter(|(_, line)| has_spinner(line))
            .map(|(i, _)| i)
            .collect();
        if running.is_empty() {
            continue;
        }
        assert_eq!(
            frame.matches(&module_heading("C12")).count(),
            1,
            "live frame stacked a second copy:\n{frame}"
        );
        assert_eq!(
            running.len(),
            1,
            "more than one exercise spinning:\n{frame}"
        );
        let i = running[0];
        for line in &rows[..i] {
            assert!(
                line.contains("pass") || line.contains("fail"),
                "earlier exercise still pending:\n{line}\n{frame}"
            );
        }
        for line in &rows[i + 1..] {
            assert!(
                line.contains('·'),
                "later exercise already resolved:\n{line}\n{frame}"
            );
        }
        let id = exercise_id(rows[i]).expect("running row");
        if spun.last().map(String::as_str) != Some(id) {
            spun.push(id.to_string());
        }
    }
    assert!(
        spun.first().map(String::as_str) == Some("ex00"),
        "ex00 never spun: {spun:?}"
    );
    assert!(
        spun.len() >= 2,
        "spinner never moved to the next exercise: {spun:?}"
    );
    assert!(
        spun.windows(2).all(|pair| pair[0] < pair[1]),
        "spinner moved backwards: {spun:?}"
    );
}

fn open_pty() -> (fs::File, fs::File) {
    extern "C" {
        fn openpty(
            amaster: *mut i32,
            aslave: *mut i32,
            name: *mut i8,
            termp: *mut u8,
            winp: *const [u16; 4],
        ) -> i32;
    }
    // A real size, like any terminal window. mol shows the live board only
    // when it can read the height (rows, cols, xpixel, ypixel).
    let size: [u16; 4] = [40, 100, 0, 0];
    let mut master = 0;
    let mut slave = 0;
    let rc = unsafe {
        openpty(
            &mut master,
            &mut slave,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &size,
        )
    };
    assert_eq!(rc, 0, "openpty");
    unsafe {
        use std::os::unix::io::FromRawFd;
        (fs::File::from_raw_fd(master), fs::File::from_raw_fd(slave))
    }
}

struct PtyCapture {
    buf: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl PtyCapture {
    fn start(master: fs::File) -> Self {
        let buf = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let buf_bg = buf.clone();
        let stop_bg = stop.clone();
        let handle = std::thread::spawn(move || read_pty(master, buf_bg, stop_bg));
        Self {
            buf,
            stop,
            handle: Some(handle),
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.buf.lock().unwrap()).into_owned()
    }

    fn finish(mut self) -> Vec<u8> {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        self.buf.lock().unwrap().clone()
    }
}

fn read_pty(
    mut master: fs::File,
    buf: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    use std::io::Read;
    use std::os::unix::io::AsRawFd;
    extern "C" {
        // Variadic in C; see src/exec.rs.
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    }
    const F_GETFL: i32 = 3;
    const F_SETFL: i32 = 4;
    #[cfg(target_os = "linux")]
    const O_NONBLOCK: i32 = 0o4000;
    #[cfg(target_os = "macos")]
    const O_NONBLOCK: i32 = 0x4;
    unsafe {
        let flags = fcntl(master.as_raw_fd(), F_GETFL, 0);
        let _ = fcntl(master.as_raw_fd(), F_SETFL, flags | O_NONBLOCK);
    }
    let mut tmp = [0u8; 1024];
    loop {
        match master.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => buf.lock().unwrap().extend_from_slice(&tmp[..n]),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if stop.load(std::sync::atomic::Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(_) => break,
        }
    }
}

#[test]
fn terminal_shows_progress_without_changing_the_report() {
    let base = temp_dir("pty");
    copy_dir(&root().join("suite/reference/C12"), &base.join("C12"));
    let data = temp_dir("pty-data");
    let (master, slave) = open_pty();
    let slave_err = slave.try_clone().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_mol"))
        .args(["C12", "--path"])
        .arg(base.join("C12"))
        .env("MOL_HOME", &data)
        .env("MOL_LANG", "en")
        .env_remove("NO_COLOR")
        .stdin(Stdio::null())
        .stdout(Stdio::from(slave))
        .stderr(Stdio::from(slave_err))
        .spawn()
        .unwrap();
    let capture = PtyCapture::start(master);
    let status = child.wait().unwrap();
    let raw = capture.finish();
    assert!(status.success(), "status {status:?}");
    let raw_text = String::from_utf8_lossy(&raw);
    assert!(
        raw_text.contains("Preparing tests")
            || raw_text.contains("Grading")
            || raw_text.contains("Checking compiler"),
        "expected a progress line in {raw_text:?}"
    );
    assert!(
        raw_text.contains("ex00"),
        "expected the exercise list in {raw_text:?}"
    );
    assert!(
        raw_text.chars().any(|c| "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏".contains(c)),
        "expected a spinner next to an exercise in {raw_text:?}"
    );
    assert_spinners_are_sequential(&raw);
    let vis = terminal_text(&raw);
    assert!(vis.contains(&module_heading("C12")), "{vis}");
    assert!(vis.contains("100"), "{vis}");
    assert!(!has_spinner(&vis), "spinner left on screen:\n{vis}");
    let plain = temp_dir("pty-plain");
    copy_dir(&root().join("suite/reference/C12"), &plain.join("C12"));
    let plain_data = temp_dir("pty-plain-data");
    let (master, slave) = open_pty();
    let slave_err = slave.try_clone().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_mol"))
        .args(["C12", "--path"])
        .arg(plain.join("C12"))
        .env("MOL_HOME", &plain_data)
        .env("MOL_LANG", "en")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::from(slave))
        .stderr(Stdio::from(slave_err))
        .spawn()
        .unwrap();
    let capture = PtyCapture::start(master);
    let status = child.wait().unwrap();
    let raw = capture.finish();
    assert!(status.success(), "status {status:?}");
    assert!(
        !raw.contains(&0x1b),
        "NO_COLOR output used ANSI {:?}",
        String::from_utf8_lossy(&raw)
    );
    let vis = terminal_text(&raw);
    assert!(
        vis.contains(&module_heading("C12")) && vis.contains("100"),
        "{vis}"
    );
    assert!(!has_spinner(&vis), "spinner left on screen:\n{vis}");
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
    let _ = fs::remove_dir_all(&plain);
    let _ = fs::remove_dir_all(&plain_data);
}

#[test]
fn ctrl_c_clears_the_progress_line() {
    let base = temp_dir("pty-sig");
    copy_dir(&root().join("suite/reference/C00"), &base.join("C00"));
    let dest = base.join("C00/ex00");
    let _ = fs::remove_dir_all(&dest);
    copy_dir(&root().join("suite/wrong/timeout-loop"), &dest);
    let data = temp_dir("pty-sig-data");
    let (master, slave) = open_pty();
    let slave_err = slave.try_clone().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_mol"))
        .args(["C00", "--path"])
        .arg(base.join("C00"))
        .env("MOL_HOME", &data)
        .env("MOL_LANG", "en")
        .env_remove("NO_COLOR")
        .stdin(Stdio::null())
        .stdout(Stdio::from(slave))
        .stderr(Stdio::from(slave_err))
        .spawn()
        .unwrap();
    let capture = PtyCapture::start(master);
    let start = Instant::now();
    loop {
        let raw = capture.text();
        if raw.contains("Grading")
            || raw.contains("Preparing tests")
            || raw.contains("Checking compiler")
        {
            break;
        }
        if start.elapsed() > Duration::from_secs(3) {
            break;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    let seen = {
        let raw = capture.text();
        raw.contains("Grading")
            || raw.contains("Preparing tests")
            || raw.contains("Checking compiler")
    };
    assert!(seen, "no progress before interrupt");
    std::thread::sleep(Duration::from_millis(300));
    libc_kill(child.id() as i32, 2);
    let status = child.wait().unwrap();
    let raw = capture.finish();
    assert_eq!(status.code(), Some(130), "status {status:?}");
    let vis = terminal_text(&raw);
    assert!(
        !has_spinner(&vis),
        "spinner left after Ctrl-C:\n{vis}\nraw {}",
        String::from_utf8_lossy(&raw)
    );
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

#[test]
fn reference_ft_print_params_prints_one_argument() {
    let dir = temp_dir("print-params");
    let bin = dir.join("prog");
    let src = root().join("suite/reference/C06/ex01/ft_print_params.c");
    let status = Command::new("clang")
        .args([
            "-Wall",
            "-Wextra",
            "-Werror",
            "-std=gnu17",
            "-fsanitize=address",
        ])
        .arg(&src)
        .arg("-o")
        .arg(&bin)
        .status()
        .unwrap();
    assert!(status.success(), "clang {status:?}");
    let out = Command::new(&bin).arg("a").output().unwrap();
    assert!(
        out.status.success(),
        "stderr {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.stdout, b"a\n");
    let none = Command::new(&bin).output().unwrap();
    assert_eq!(none.stdout, b"");
    let two = Command::new(&bin).args(["a", "b"]).output().unwrap();
    assert_eq!(two.stdout, b"a\nb\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn leak_tool_cannot_write_the_terminal() {
    let base = temp_dir("pty-leaks");
    copy_dir(&root().join("suite/reference/C06"), &base.join("C06"));
    let tool = base.join("fake-leaks");
    fs::write(
        &tool,
        "#!/bin/sh\n\
         ( echo LEAKTTY > /dev/tty ) 2>/dev/null || true\n\
         sleep 0.45\n\
         echo 'Process 1: 0 leaks for 0 total leaked bytes.'\n\
         exit 0\n",
    )
    .unwrap();
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    let data = temp_dir("pty-leaks-data");
    let (master, slave) = open_pty();
    let slave_err = slave.try_clone().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_mol"))
        .args(["ex00", "--path"])
        .arg(base.join("C06"))
        .env("MOL_HOME", &data)
        .env("MOL_LANG", "en")
        .env("MOL_LEAKS", &tool)
        .env_remove("NO_COLOR")
        .stdin(Stdio::null())
        .stdout(Stdio::from(slave))
        .stderr(Stdio::from(slave_err))
        .spawn()
        .unwrap();
    let capture = PtyCapture::start(master);
    let status = child.wait().unwrap();
    let raw = capture.finish();
    let raw_text = String::from_utf8_lossy(&raw);
    assert!(status.success(), "status {status:?}\n{raw_text}");
    assert!(
        !raw_text.contains("LEAKTTY"),
        "leak tool wrote the terminal:\n{raw_text}"
    );
    assert!(
        raw_text.contains("Checking leaks"),
        "expected the leak phase in {raw_text:?}"
    );
    let frames = terminal_frames(&raw);
    let mut spinning = 0;
    for frame in &frames {
        if !has_spinner(frame) {
            continue;
        }
        spinning += 1;
        assert_eq!(
            frame.matches(&module_heading("C06")).count(),
            1,
            "live frame stacked a second copy:\n{frame}"
        );
    }
    assert!(spinning >= 2, "leak phase never held a frame:\n{raw_text}");
    let vis = terminal_text(&raw);
    assert!(vis.contains(&module_heading("C06")), "{vis}");
    assert!(!has_spinner(&vis), "spinner left on screen:\n{vis}");
    let _ = fs::remove_dir_all(&base);
    let _ = fs::remove_dir_all(&data);
}

mod serde_lite {
    pub struct Case {
        pub name: String,
        pub module: String,
        pub exercise: String,
        pub expect: String,
    }

    #[allow(unused_assignments)]
    pub fn load(path: &std::path::Path) -> Vec<Case> {
        let text = std::fs::read_to_string(path).unwrap();
        let mut cases = Vec::new();
        let mut name = String::new();
        let mut module = String::new();
        let mut exercise = String::new();
        let mut wanted = String::new();
        for line in text.lines() {
            let line = line.trim().trim_end_matches(',');
            if let Some(v) = string_field(line, "name") {
                name = v;
            } else if let Some(v) = string_field(line, "module") {
                module = v;
            } else if let Some(v) = string_field(line, "exercise") {
                exercise = v;
            } else if let Some(v) = string_field(line, "expect") {
                wanted = v;
                cases.push(Case {
                    name: name.clone(),
                    module: module.clone(),
                    exercise: exercise.clone(),
                    expect: wanted.clone(),
                });
            }
        }
        assert!(!cases.is_empty());
        cases
    }

    fn string_field(line: &str, key: &str) -> Option<String> {
        let pat = format!("\"{key}\"");
        let rest = line
            .trim()
            .strip_prefix(&pat)?
            .trim()
            .strip_prefix(':')?
            .trim();
        let rest = rest.trim_matches('"');
        Some(rest.to_string())
    }
}
