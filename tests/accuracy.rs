//! Reference solutions score 100. Every planted mistake is caught.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use mol::lang::Lang;
use mol::model::{GradeOpts, Status};
use mol::{grade, render};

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
    assert!(leftover.is_empty(), "scratch files left in TMPDIR: {leftover:?}");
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
    assert!(text.contains("mol 0.1.0"), "{text}");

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
