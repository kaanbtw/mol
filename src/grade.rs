//! Grade one or more modules. Student files are copied into a scratch directory
//! and every compiler output goes there, so the turn-in tree is only read.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use crate::cache::Cache;
use crate::cc::{self, Cc};
use crate::detect::{self, module_dir};
use crate::exec::{self, ExitKind, Output, RunSpec, Scratch};
use crate::model::*;
use crate::norm::{self, calls_fn, defines_fn};
use crate::progress;
use crate::render::{self, Theme};
use crate::support::{BTREE_CREATE, CREATE_ELEM, LIBFT_TREE, LIST_HEADER, STOCK_HEADER};
use crate::util::{self, truncate_bytes};

/// How long the current exercise's spinner stays up on a terminal before its
/// result may replace it. Fast exercises would otherwise flip within one
/// redraw (80ms) and look like they never ran. Pipes and `NO_COLOR` skip this.
const TURN_FLOOR: Duration = Duration::from_millis(100);

const ASAN_ENV_LINUX: &[(&str, &str)] = &[(
    "ASAN_OPTIONS",
    "detect_leaks=1:halt_on_error=1:abort_on_error=1:symbolize=0",
)];

const ASAN_ENV_MACOS: &[(&str, &str)] = &[(
    "ASAN_OPTIONS",
    "detect_leaks=0:halt_on_error=1:abort_on_error=1:symbolize=0",
)];

fn asan_env() -> &'static [(&'static str, &'static str)] {
    if cfg!(target_os = "macos") {
        ASAN_ENV_MACOS
    } else {
        ASAN_ENV_LINUX
    }
}

pub fn grade(opts: &GradeOpts) -> Result<Vec<ModuleReport>, String> {
    let only = normalize_only(&opts.only)?;
    let mut modules = if opts.modules.is_empty() {
        detect::detect(&opts.root)
    } else {
        opts.modules
            .iter()
            .filter_map(|m| util::canon_module(m))
            .collect()
    };
    if modules.is_empty() {
        return Err(format!(
            "could not detect a piscine module in {}",
            opts.root.display()
        ));
    }
    if !only.is_empty() {
        let missing: Vec<&str> = only
            .iter()
            .filter(|id| !modules.iter().any(|module| module_has(module, id)))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            return Err(detect::unknown_exercise_message(
                &missing,
                &detect::exercise_ids_for(&modules),
            ));
        }
        modules.retain(|module| only.iter().any(|id| module_has(module, id)));
    }
    let _ui = progress::Session::begin(opts.lang);
    let roster: Vec<(&str, &str, &str)> = modules
        .iter()
        .flat_map(|module| {
            selected(module, &only)
                .into_iter()
                .map(move |ex| (module.as_str(), ex.id, ex.name))
        })
        .collect();
    progress::arm_roster(&roster);
    progress::checking_compiler();
    let cc = Cc::detect()?;
    progress::compiler_ready();
    let cache = Cache::new(&opts.data_dir);
    let scratch = Scratch::new().map_err(|e| format!("scratch: {e}"))?;
    let mut pipe = Pipe::new(!io::stderr().is_terminal());
    let prepare_total = modules
        .iter()
        .map(|module| {
            selected(module, &only)
                .iter()
                .map(|ex| func_cases(ex))
                .sum::<usize>()
        })
        .sum();
    progress::set_prepare_total(prepare_total);
    let mut reports = Vec::new();
    for module in modules {
        let dir = module_dir(&opts.root, &module);
        reports.push(grade_module(
            &cc,
            &cache,
            scratch.path(),
            &dir,
            &module,
            &only,
            opts,
            &mut pipe,
        ));
    }
    if pipe.on {
        let tail = render::grand_suffix(opts.lang, Theme::plain(), &reports);
        if !tail.is_empty() {
            emit_stdout_raw(&tail);
        }
    }
    Ok(reports)
}

fn normalize_only(only: &[String]) -> Result<Vec<String>, String> {
    let known = detect::known_exercise_ids();
    let mut out = Vec::new();
    for raw in only {
        let Some(id) = util::canon_exercise(raw) else {
            return Err(detect::unknown_exercise_message(&[raw.as_str()], &known));
        };
        if !known.contains(&id.as_str()) {
            return Err(detect::unknown_exercise_message(&[raw.as_str()], &known));
        }
        if !out.iter().any(|e| e == &id) {
            out.push(id);
        }
    }
    Ok(out)
}

fn module_has(module: &str, id: &str) -> bool {
    detect::by_module(module).iter().any(|ex| ex.id == id)
}

fn selected(module: &str, only: &[String]) -> Vec<&'static Exercise> {
    let mut exercises = detect::by_module(module);
    if !only.is_empty() {
        exercises.retain(|e| only.iter().any(|id| id == e.id));
    }
    exercises
}

fn func_cases(ex: &Exercise) -> usize {
    ex.tests
        .iter()
        .filter(|c| matches!(c, Case::Func { .. }))
        .count()
}

#[allow(clippy::too_many_arguments)]
fn grade_module(
    cc: &Cc,
    cache: &Cache,
    scratch: &Path,
    dir: &Path,
    module: &str,
    only: &[String],
    opts: &GradeOpts,
    pipe: &mut Pipe,
) -> ModuleReport {
    let started = Instant::now();
    let exercises = selected(module, only);
    let name_w = exercises
        .iter()
        .map(|ex| ex.name.chars().count())
        .max()
        .unwrap_or(0);
    progress::begin_module(module, exercises.len());
    pipe.begin(module, exercises.len());
    let watch = progress::board_on();
    let mut out = Vec::with_capacity(exercises.len());
    let mut stopped = false;
    if opts.strict || opts.jobs <= 1 {
        for (i, ex) in exercises.iter().enumerate() {
            let turn = Instant::now();
            progress::exercise_begin(module, ex.id);
            let rep = grade_exercise(cc, cache, scratch, dir, ex);
            hold_turn(watch, turn);
            let pass = rep.full_pass();
            note_exercise(opts.lang, module, name_w, i, &rep, watch, pipe);
            out.push(rep);
            if opts.strict && !pass {
                stopped = true;
                break;
            }
        }
    } else {
        let n = exercises.len();
        let jobs = opts.jobs.max(1).min(n.max(1));
        let next = AtomicUsize::new(0);
        let (tx, rx) = std::sync::mpsc::channel();
        let next = &next;
        let exercises = &exercises;
        // Workers still grade ahead of the cursor. The screen does not: only
        // the earliest unfinished exercise shows a spinner, and its line flips
        // to a result before the next spinner starts. The channel is read
        // inside the scope. Waiting until the scope joined used to apply every
        // result in one burst, which is why the list resolved all at once.
        let mut slots: Vec<Option<ExReport>> = (0..n).map(|_| None).collect();
        let mut shown = 0usize;
        let mut turn = Instant::now();
        if n > 0 {
            progress::exercise_begin(module, exercises[0].id);
        }
        thread::scope(|scope| {
            for _ in 0..jobs {
                let tx = tx.clone();
                scope.spawn(move || loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        break;
                    }
                    let rep = grade_exercise(cc, cache, scratch, dir, exercises[i]);
                    let _ = tx.send((i, rep));
                });
            }
            drop(tx);
            while shown < n {
                if slots[shown].is_none() {
                    match rx.recv() {
                        Ok((i, rep)) if i < n => slots[i] = Some(rep),
                        Ok(_) => {}
                        Err(_) => break,
                    }
                    continue;
                }
                hold_turn(watch, turn);
                if let Some(rep) = slots[shown].as_ref() {
                    note_exercise(opts.lang, module, name_w, shown, rep, watch, pipe);
                }
                shown += 1;
                if shown < n {
                    progress::exercise_begin(module, exercises[shown].id);
                    turn = Instant::now();
                }
            }
        });
        for r in slots.into_iter().flatten() {
            out.push(r);
        }
    }
    let report = ModuleReport {
        module: module.to_string(),
        exercises: out,
        elapsed_ms: started.elapsed().as_millis(),
        stopped_early: stopped,
    };
    pipe.end(opts.lang, &report);
    report
}

fn hold_turn(watch: bool, started: Instant) {
    if !watch {
        return;
    }
    while started.elapsed() < TURN_FLOOR {
        if exec::interrupted() {
            return;
        }
        let left = TURN_FLOOR.saturating_sub(started.elapsed());
        thread::sleep(left.min(Duration::from_millis(20)));
    }
}

fn note_exercise(
    lang: crate::lang::Lang,
    module: &str,
    name_w: usize,
    index: usize,
    rep: &ExReport,
    watch: bool,
    pipe: &mut Pipe,
) {
    progress::exercise_done();
    if watch {
        let summary = render::exercise_summary(lang, Theme::color(), rep, name_w);
        let detail = render::exercise_detail(lang, Theme::color(), rep);
        progress::exercise_scored(module, &rep.id, summary, detail);
    }
    if pipe.on {
        let line = render::exercise_summary(lang, Theme::plain(), rep, name_w);
        pipe.push(index, line);
    }
}

struct Pipe {
    on: bool,
    started: bool,
    slots: Vec<Option<String>>,
    next: usize,
}

impl Pipe {
    fn new(on: bool) -> Self {
        if on {
            progress::mark_streamed();
        }
        Self {
            on,
            started: false,
            slots: Vec::new(),
            next: 0,
        }
    }

    fn begin(&mut self, module: &str, n: usize) {
        if !self.on {
            return;
        }
        if self.started {
            emit_stdout("");
        }
        emit_stdout(&crate::render::module_title(module));
        emit_stdout("");
        self.slots = vec![None; n];
        self.next = 0;
        self.started = true;
    }

    fn push(&mut self, index: usize, line: String) {
        if !self.on || index >= self.slots.len() {
            return;
        }
        self.slots[index] = Some(line);
        while self.next < self.slots.len() {
            let cursor = self.next;
            let Some(line) = self.slots[cursor].take() else {
                break;
            };
            self.next = cursor + 1;
            emit_stdout(&line);
        }
    }

    fn end(&mut self, lang: crate::lang::Lang, report: &ModuleReport) {
        if !self.on {
            return;
        }
        if report.stopped_early {
            emit_stdout(&format!("  {}", crate::lang::tr(lang, "stopped")));
        }
        emit_stdout_raw(&render::after_summaries(lang, Theme::plain(), report));
    }
}

fn emit_stdout(line: &str) {
    let mut out = io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

fn emit_stdout_raw(text: &str) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

fn grade_exercise(
    cc: &Cc,
    cache: &Cache,
    scratch: &Path,
    module_dir: &Path,
    ex: &Exercise,
) -> ExReport {
    let src_dir = module_dir.join(ex.id);
    if !src_dir.is_dir() {
        return ExReport {
            id: ex.id.into(),
            name: ex.name.into(),
            tests: vec![TestReport {
                name: ex.id.into(),
                status: Status::Missing,
                detail: format!("missing {}", src_dir.display()),
            }],
            warnings: vec![],
            forbidden: vec![],
            earned: 0,
            total: 1,
        };
    }
    let norm = norm::scan_tree(&src_dir, ex.files, ex.kind, ex.allow);
    let work = scratch.join(format!("{}-{}", ex.module, ex.id));
    let staged = work.join("student");
    if let Err(e) = stage(&src_dir, &staged) {
        return fail_compile(ex, &norm, &e.to_string());
    }
    let mut includes = Vec::new();
    if ex.name == "ft_strs_to_tab" || ex.name == "ft_show_tab" {
        let inc = work.join("include");
        let _ = fs::create_dir_all(&inc);
        let _ = fs::write(inc.join("ft_stock_str.h"), STOCK_HEADER);
        includes.push(inc);
    }
    if ex.kind == Kind::LibMake {
        // The moulinette fetches only the Makefile and builds its own files.
        for (rel, text) in LIBFT_TREE {
            let path = staged.join(rel);
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Err(e) = fs::write(&path, text) {
                return fail_compile(ex, &norm, &e.to_string());
            }
        }
    }
    if ex.module == "C12" && ex.name == "ft_list_reverse" {
        // The subject compiles this one with the moulinette's ft_list.h.
        let inc = work.join("include");
        let _ = fs::create_dir_all(&inc);
        let _ = fs::write(inc.join("ft_list.h"), LIST_HEADER);
        includes.push(inc);
    }
    includes.push(staged.clone());

    let timeout = Duration::from_millis(ex.timeout_ms.max(500));
    let mut tests = Vec::new();
    let build = match ex.kind {
        Kind::Header => Ok(Build::None),
        Kind::Objects => compile_students(cc, &staged, &includes, &work, false, true),
        Kind::Program => compile_students(cc, &staged, &includes, &work, false, false)
            .and_then(|b| link_prog(cc, &b, &work.join("prog"), false).map(|_| b)),
        Kind::Make => match run_make_all(&staged, timeout) {
            Err(e) => Err(e),
            Ok(()) => {
                let p = staged.join(ex.artifact);
                if p.is_file() {
                    Ok(Build::Artifact(p))
                } else {
                    Err(format!("make did not produce {}", ex.artifact))
                }
            }
        },
        Kind::LibScript => run_script(&staged, ex.artifact, timeout)
            .map(|_| Build::Artifact(staged.join(ex.artifact))),
        Kind::LibMake => match run_make_all(&staged, timeout) {
            Err(e) => Err(e),
            Ok(()) => {
                let p = staged.join(ex.artifact);
                if p.is_file() {
                    Ok(Build::Artifact(p))
                } else {
                    Err(format!("make did not produce {}", ex.artifact))
                }
            }
        },
    };
    let build = match build {
        Ok(b) => b,
        Err(e) => {
            let mut rep = fail_compile(ex, &norm, &e);
            rep.tests[0].name = "compile".into();
            return rep;
        }
    };

    match ex.kind {
        Kind::Make | Kind::Program => {
            let bin = match &build {
                Build::Artifact(p) => p.clone(),
                Build::Objs(objs) => {
                    let bin = work.join("prog");
                    if let Err(e) = link_objs(cc, objs, &bin, false) {
                        return fail_compile(ex, &norm, &e);
                    }
                    bin
                }
                Build::None => unreachable!(),
            };
            for case in ex.tests {
                if let Case::Prog {
                    name,
                    args,
                    stdin,
                    fixtures,
                    expect,
                } = case
                {
                    tests.push(run_prog_case(
                        name, &bin, args, stdin, fixtures, *expect, &work, timeout, false,
                    ));
                }
            }
            if ex.kind == Kind::Make && ex.module == "C10" {
                // C10 requires the all, clean and fclean rules (not re).
                tests.extend(make_hygiene(&staged, ex.artifact, timeout, false));
            }
            if ex.kind == Kind::Make {
                tests.push(makefile_sources(&norm));
                tests.push(relink_step(&staged, ex.artifact, timeout));
            }
        }
        Kind::LibScript | Kind::LibMake => {
            let lib = staged.join(ex.artifact);
            if !lib.is_file() {
                return fail_compile(ex, &norm, &format!("missing {}", ex.artifact));
            }
            for case in ex.tests {
                if let Case::Func {
                    name,
                    source,
                    expected,
                    args,
                } = case
                {
                    tests.push(run_linked_case(
                        cc,
                        cache,
                        name,
                        source,
                        expected,
                        args,
                        &[],
                        &lib,
                        &includes,
                        &work,
                        timeout,
                        false,
                    ));
                }
            }
            if ex.kind == Kind::LibMake {
                tests.push(objects_beside_sources(&staged));
                tests.extend(make_hygiene(&staged, ex.artifact, timeout, true));
                tests.push(makefile_sources(&norm));
                tests.push(relink_step(&staged, ex.artifact, timeout));
            }
        }
        Kind::Header | Kind::Objects => {
            let objs = match &build {
                Build::Objs(o) => o.clone(),
                Build::None => Vec::new(),
                Build::Artifact(_) => Vec::new(),
            };
            for case in ex.tests {
                if let Case::Func {
                    name,
                    source,
                    expected,
                    args,
                } = case
                {
                    tests.push(run_linked_case(
                        cc,
                        cache,
                        name,
                        source,
                        expected,
                        args,
                        &objs,
                        &work.join("no-such.a"),
                        &includes,
                        &work,
                        timeout,
                        false,
                    ));
                }
            }
        }
    }

    // Fix header/objects link: I passed a dummy .a for header. run_linked_case should only add the lib if it exists.
    // I'll handle that inside run_linked_case by checking is_file.

    let all_pass = tests.iter().all(|t| t.status == Status::Pass) && !tests.is_empty();
    if all_pass && cc.asan && ex.kind != Kind::Header {
        match rerun_asan(cc, cache, ex, &staged, &includes, &work, timeout) {
            Ok(asan_tests) => {
                for (i, t) in asan_tests.into_iter().enumerate() {
                    if t.status != Status::Pass {
                        if let Some(slot) = tests.get_mut(i) {
                            *slot = t;
                        } else {
                            tests.push(t);
                        }
                    }
                }
            }
            Err(e) => tests.push(TestReport {
                name: "asan".into(),
                status: Status::Asan,
                detail: truncate_bytes(e.as_bytes(), 500),
            }),
        }
    }

    let total = tests.len() as u32;
    let mut earned = tests.iter().filter(|t| t.status == Status::Pass).count() as u32;
    if !norm.forbidden.is_empty() {
        earned = 0;
    }
    ExReport {
        id: ex.id.into(),
        name: ex.name.into(),
        tests,
        warnings: {
            let mut warnings = norm.warnings;
            if let Some(note) = crate::leaks::take_note() {
                warnings.push(note);
            }
            warnings
        },
        forbidden: norm.forbidden,
        earned,
        total: total.max(1),
    }
}

enum Build {
    None,
    Objs(Vec<PathBuf>),
    Artifact(PathBuf),
}

fn fail_compile(ex: &Exercise, norm: &norm::Norm, err: &str) -> ExReport {
    let n = ex.tests.len().max(1) as u32;
    ExReport {
        id: ex.id.into(),
        name: ex.name.into(),
        tests: vec![TestReport {
            name: "compile".into(),
            status: Status::Fail,
            detail: truncate_bytes(err.as_bytes(), 800),
        }],
        warnings: norm.warnings.clone(),
        forbidden: norm.forbidden.clone(),
        earned: 0,
        total: n,
    }
}

fn stage(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for ent in fs::read_dir(src)? {
        let ent = ent?;
        let ft = ent.file_type()?;
        if ft.is_file() || ft.is_symlink() {
            fs::copy(ent.path(), dst.join(ent.file_name()))?;
        }
    }
    Ok(())
}

fn student_sources(dir: &Path, skip_main: bool) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else { return v };
    for ent in rd.flatten() {
        let p = ent.path();
        let name = ent.file_name().to_string_lossy().to_string();
        if !name.ends_with(".c") {
            continue;
        }
        if skip_main {
            if let Ok(text) = fs::read_to_string(&p) {
                if defines_fn(&text, "main") {
                    continue;
                }
            }
        }
        v.push(p);
    }
    v.sort();
    v
}

fn compile_students(
    cc: &Cc,
    staged: &Path,
    includes: &[PathBuf],
    work: &Path,
    asan: bool,
    skip_main: bool,
) -> Result<Build, String> {
    let files = student_sources(staged, skip_main);
    if files.is_empty() {
        return Err("no C source to compile".into());
    }
    let mut texts = String::new();
    for f in &files {
        if let Ok(t) = fs::read_to_string(f) {
            texts.push_str(&t);
            texts.push('\n');
        }
    }
    let mut objs = Vec::new();
    let objdir = work.join(if asan { "obj-asan" } else { "obj" });
    fs::create_dir_all(&objdir).map_err(|e| e.to_string())?;
    for (i, f) in files.iter().enumerate() {
        let out = objdir.join(format!("{i}.o"));
        let r = cc::compile_obj(cc, f, &out, includes, asan);
        if !r.ok {
            return Err(r.stderr);
        }
        objs.push(out);
    }
    if calls_fn(&texts, "ft_create_elem") && !defines_fn(&texts, "ft_create_elem") {
        objs.push(compile_support(
            cc,
            CREATE_ELEM,
            &objdir.join("create_elem.o"),
            includes,
            asan,
        )?);
    }
    if calls_fn(&texts, "btree_create_node") && !defines_fn(&texts, "btree_create_node") {
        objs.push(compile_support(
            cc,
            BTREE_CREATE,
            &objdir.join("btree_create.o"),
            includes,
            asan,
        )?);
    }
    Ok(Build::Objs(objs))
}

fn compile_support(
    cc: &Cc,
    src: &str,
    out: &Path,
    includes: &[PathBuf],
    asan: bool,
) -> Result<PathBuf, String> {
    let c = out.with_extension("c");
    fs::write(&c, src).map_err(|e| e.to_string())?;
    let r = cc::compile_obj(cc, &c, out, includes, asan);
    if r.ok {
        Ok(out.to_path_buf())
    } else {
        Err(r.stderr)
    }
}

fn link_objs(cc: &Cc, objs: &[PathBuf], out: &Path, asan: bool) -> Result<(), String> {
    let r = cc::link(cc, objs, out, asan);
    if r.ok {
        Ok(())
    } else {
        Err(r.stderr)
    }
}

fn link_prog(cc: &Cc, build: &Build, out: &Path, asan: bool) -> Result<(), String> {
    match build {
        Build::Objs(o) => link_objs(cc, o, out, asan),
        _ => Ok(()),
    }
}

fn run_make_all(dir: &Path, timeout: Duration) -> Result<(), String> {
    let out = run_simple("make", &[], dir, timeout)?;
    if !matches!(out.kind, ExitKind::Code(0)) {
        return Err(format!(
            "make failed\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

fn run_script(dir: &Path, artifact: &str, timeout: Duration) -> Result<(), String> {
    let out = run_simple("sh", &["libft_creator.sh".into()], dir, timeout)?;
    if !matches!(out.kind, ExitKind::Code(0)) {
        return Err(format!(
            "libft_creator.sh failed\n{}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    if !dir.join(artifact).is_file() {
        return Err(format!("{artifact} was not created"));
    }
    Ok(())
}

fn run_simple(
    prog: &str,
    args: &[String],
    cwd: &Path,
    timeout: Duration,
) -> Result<Output, String> {
    let bin = which(prog).ok_or_else(|| format!("`{prog}` not found"))?;
    exec::run(RunSpec {
        program: &bin,
        arg0: None,
        args,
        stdin: b"",
        cwd,
        timeout,
        extra_env: &[],
    })
}

fn which(name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        return Some(PathBuf::from(name));
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// `clean`, `fclean`, then `re` (or plain `make` where the subject does not
/// ask for `re`). The last step rebuilds the artifact, so later passes that
/// run it again still find it.
fn make_hygiene(dir: &Path, artifact: &str, timeout: Duration, with_re: bool) -> Vec<TestReport> {
    let mut v = Vec::new();
    v.push(make_step(dir, &["clean"], timeout, "make clean", |d| {
        !has_ext(d, "o") && d.join(artifact).is_file()
    }));
    v.push(make_step(dir, &["fclean"], timeout, "make fclean", |d| {
        !d.join(artifact).is_file() && !has_ext(d, "o")
    }));
    let (args, name): (&[&str], &str) = if with_re {
        (&["re"], "make re")
    } else {
        (&[], "make")
    };
    v.push(make_step(dir, args, timeout, name, |d| {
        d.join(artifact).is_file()
    }));
    v
}

fn make_step<F: Fn(&Path) -> bool>(
    dir: &Path,
    args: &[&str],
    timeout: Duration,
    name: &str,
    ok: F,
) -> TestReport {
    let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    match run_simple("make", &owned, dir, timeout) {
        Err(e) => TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: e,
        },
        Ok(out) if !matches!(out.kind, ExitKind::Code(0)) => TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: truncate_bytes(&out.stderr, 400),
        },
        Ok(_) if ok(dir) => TestReport {
            name: name.into(),
            status: Status::Pass,
            detail: String::new(),
        },
        Ok(_) => TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: format!("{name} did not leave the tree in the expected state"),
        },
    }
}

/// Any file with this extension in `dir` or below (`.o` files sit next to
/// their sources, e.g. in `srcs/`).
/// The Norm: "If the makefile relinks when not necessary, the project will be
/// considered non-functional." A second `make` must leave the artifact alone
/// and run no compiler, archiver or linker.
fn relink_step(dir: &Path, artifact: &str, timeout: Duration) -> TestReport {
    let name = "make (relink)";
    let path = dir.join(artifact);
    let mtime = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    let Some(before) = mtime(&path) else {
        return TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: format!("missing {artifact} before the second make"),
        };
    };
    let out = match run_simple("make", &[], dir, timeout) {
        Err(e) => {
            return TestReport {
                name: name.into(),
                status: Status::Fail,
                detail: e,
            }
        }
        Ok(out) => out,
    };
    if !matches!(out.kind, ExitKind::Code(0)) {
        return TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: truncate_bytes(&out.stderr, 400),
        };
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let build_line = stdout.lines().find(|l| {
        let first = l.split_whitespace().next().unwrap_or("");
        let tool = first.rsplit('/').next().unwrap_or(first);
        matches!(tool, "cc" | "gcc" | "clang" | "ar" | "ranlib" | "ld")
    });
    let touched = mtime(&path) != Some(before);
    match (touched, build_line) {
        (false, None) => TestReport {
            name: name.into(),
            status: Status::Pass,
            detail: String::new(),
        },
        (_, Some(line)) => TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: format!("a second make rebuilt it: {}", line.trim()),
        },
        (true, None) => TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: format!("a second make rewrote {artifact}"),
        },
    }
}

/// The Norm: every source is named in the Makefile, no `*.c` or `$(wildcard)`.
fn makefile_sources(norm: &norm::Norm) -> TestReport {
    TestReport {
        name: "makefile sources".into(),
        status: if norm.makefile_wildcards.is_empty() {
            Status::Pass
        } else {
            Status::Fail
        },
        detail: if norm.makefile_wildcards.is_empty() {
            String::new()
        } else {
            format!(
                "sources must be named, not matched:\n{}",
                norm.makefile_wildcards.join("\n")
            )
        },
    }
}

fn has_ext(dir: &Path, ext: &str) -> bool {
    let Ok(rd) = fs::read_dir(dir) else {
        return false;
    };
    rd.flatten().any(|e| {
        let path = e.path();
        if path.is_dir() {
            has_ext(&path, ext)
        } else {
            path.extension().and_then(|s| s.to_str()) == Some(ext)
        }
    })
}

/// C09 ex01: each object must be built next to its source.
fn objects_beside_sources(dir: &Path) -> TestReport {
    let missing: Vec<&str> = LIBFT_TREE
        .iter()
        .filter_map(|(rel, _)| rel.strip_suffix(".c"))
        .filter(|stem| !dir.join(format!("{stem}.o")).is_file())
        .collect();
    TestReport {
        name: "objects".into(),
        status: if missing.is_empty() {
            Status::Pass
        } else {
            Status::Fail
        },
        detail: if missing.is_empty() {
            String::new()
        } else {
            format!(
                "the .o files must be next to their .c files; missing {}",
                missing
                    .iter()
                    .map(|s| format!("{s}.o"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        },
    }
}

#[allow(clippy::too_many_arguments)]
fn run_linked_case(
    cc: &Cc,
    cache: &Cache,
    name: &str,
    source: &str,
    expected: &str,
    args: &[&str],
    student_objs: &[PathBuf],
    lib: &Path,
    includes: &[PathBuf],
    work: &Path,
    timeout: Duration,
    asan: bool,
) -> TestReport {
    let obj = match test_object(cc, cache, source, includes, work, name, asan) {
        Ok(p) => p,
        Err(e) => {
            progress::object_finished(asan);
            return TestReport {
                name: name.into(),
                status: Status::Fail,
                detail: truncate_bytes(e.as_bytes(), 800),
            };
        }
    };
    progress::object_finished(asan);
    let mut objs = vec![obj.clone()];
    objs.extend(student_objs.iter().cloned());
    if lib.is_file() {
        objs.push(lib.to_path_buf());
    }
    let bin = work.join(if asan {
        format!("asan-{name}")
    } else {
        format!("run-{name}")
    });
    let linked = cc::link(cc, &objs, &bin, asan);
    if !linked.ok {
        // A corrupt cached test object is discarded once.
        if cacheable(source) {
            if let Some(key) = cache_key(cc, source, asan) {
                cache.invalidate(&key);
            }
            if let Ok(obj2) = test_object(cc, cache, source, includes, work, name, asan) {
                objs[0] = obj2;
                let linked2 = cc::link(cc, &objs, &bin, asan);
                if !linked2.ok {
                    return TestReport {
                        name: name.into(),
                        status: Status::Fail,
                        detail: truncate_bytes(linked2.stderr.as_bytes(), 800),
                    };
                }
            } else {
                return TestReport {
                    name: name.into(),
                    status: Status::Fail,
                    detail: truncate_bytes(linked.stderr.as_bytes(), 800),
                };
            }
        } else {
            return TestReport {
                name: name.into(),
                status: Status::Fail,
                detail: truncate_bytes(linked.stderr.as_bytes(), 800),
            };
        }
    }
    let arg_s: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    let env: &[(&str, &str)] = if asan { asan_env() } else { &[] };
    let out = match exec::run(RunSpec {
        program: &bin,
        arg0: None,
        args: &arg_s,
        stdin: b"",
        cwd: work,
        timeout,
        extra_env: env,
    }) {
        Ok(o) => o,
        Err(e) => {
            return TestReport {
                name: name.into(),
                status: Status::Fail,
                detail: e,
            }
        }
    };
    judge(name, &out, expected.as_bytes(), true, asan)
}

#[allow(clippy::too_many_arguments)]
fn run_prog_case(
    name: &str,
    bin: &Path,
    args: &[&str],
    stdin: &[u8],
    fixtures: &[(&str, &[u8])],
    expect: Expect,
    work: &Path,
    timeout: Duration,
    asan: bool,
) -> TestReport {
    let cwd = work.join(format!("fx-{name}{}", if asan { "-asan" } else { "" }));
    if let Err(e) = fs::create_dir_all(&cwd) {
        return TestReport {
            name: name.into(),
            status: Status::Fail,
            detail: e.to_string(),
        };
    }
    for (n, bytes) in fixtures {
        let path = cwd.join(n);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&path, bytes) {
            return TestReport {
                name: name.into(),
                status: Status::Fail,
                detail: e.to_string(),
            };
        }
    }
    let arg_s: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    let expected = match expect {
        Expect::Text(t) => t.as_bytes().to_vec(),
        Expect::Stderr(_) => Vec::new(),
        Expect::Argv0 => {
            let mut v = b"mol-student\n".to_vec();
            v.clear();
            v.extend_from_slice(b"mol-student\n");
            v
        }
        Expect::Lines => join_lines(&arg_s),
        Expect::RevLines => {
            let mut a = arg_s.clone();
            a.reverse();
            join_lines(&a)
        }
        Expect::SortedLines => {
            let mut a = arg_s.clone();
            a.sort();
            join_lines(&a)
        }
        Expect::System(tool) => match system_stdout(tool, &arg_s, &cwd, stdin, timeout) {
            Ok(b) => b,
            Err(e) => {
                return TestReport {
                    name: name.into(),
                    status: Status::Fail,
                    detail: e,
                }
            }
        },
    };
    let env: &[(&str, &str)] = if asan { asan_env() } else { &[] };
    let arg0 = matches!(expect, Expect::Argv0).then_some("mol-student");
    let out = match exec::run(RunSpec {
        program: bin,
        arg0,
        args: &arg_s,
        stdin,
        cwd: &cwd,
        timeout,
        extra_env: env,
    }) {
        Ok(o) => o,
        Err(e) => {
            return TestReport {
                name: name.into(),
                status: Status::Fail,
                detail: e,
            }
        }
    };
    let must_zero = false;
    let mut report = judge(name, &out, &expected, must_zero, asan);
    if let Expect::Stderr(want) = expect {
        // stdout was already required to be empty; the message itself must be on stderr.
        if report.status == Status::Pass && out.stderr != want.as_bytes() {
            report.status = Status::Fail;
            report.detail = format!(
                "expected on stderr ({} bytes): {}\ngot on stderr ({} bytes): {}",
                want.len(),
                truncate_bytes(want.as_bytes(), 240),
                out.stderr.len(),
                truncate_bytes(&out.stderr, 240),
            );
        } else if report.status == Status::Fail && out.stdout == want.as_bytes() {
            report.detail = format!(
                "the message must go to stderr, not stdout: {}",
                truncate_bytes(want.as_bytes(), 240)
            );
        }
    }
    if report.status != Status::Pass {
        if !report.detail.ends_with('\n') {
            report.detail.push('\n');
        }
        let program = arg0.map(str::to_string).unwrap_or_else(|| {
            bin.file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "prog".into())
        });
        report.detail.push_str(&invocation(&program, &arg_s));
        report.detail.push('\n');
    }
    report
}

fn invocation(program: &str, args: &[String]) -> String {
    let mut line = format!("ran  ./{program}");
    for arg in args {
        line.push(' ');
        if arg.is_empty() || arg.chars().any(|c| c.is_whitespace()) {
            line.push('"');
            line.push_str(&arg.replace('\\', "\\\\").replace('"', "\\\""));
            line.push('"');
        } else {
            line.push_str(arg);
        }
    }
    line
}

fn join_lines(args: &[String]) -> Vec<u8> {
    let mut v = Vec::new();
    for a in args {
        v.extend_from_slice(a.as_bytes());
        v.push(b'\n');
    }
    v
}

fn system_stdout(
    tool: &str,
    args: &[String],
    cwd: &Path,
    stdin: &[u8],
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let bin = which(tool).ok_or_else(|| format!("system tool `{tool}` not found"))?;
    let out = exec::run(RunSpec {
        program: &bin,
        arg0: None,
        args,
        stdin,
        cwd,
        timeout,
        extra_env: &[],
    })?;
    match out.kind {
        ExitKind::Timeout => Err(format!("{tool} timed out")),
        ExitKind::TooLarge => Err(format!("{tool} output too large")),
        _ => Ok(out.stdout),
    }
}

fn judge(name: &str, out: &Output, expected: &[u8], must_zero: bool, asan: bool) -> TestReport {
    let asan_hit = asan
        && (String::from_utf8_lossy(&out.stderr).contains("ERROR: AddressSanitizer")
            || String::from_utf8_lossy(&out.stderr).contains("ERROR: LeakSanitizer"));
    let status = match &out.kind {
        ExitKind::Timeout => Status::Timeout,
        ExitKind::TooLarge => Status::Fail,
        ExitKind::Signal(_) if asan_hit || asan => Status::Asan,
        ExitKind::Signal(_) => Status::Crash,
        ExitKind::Code(_) if asan_hit => Status::Asan,
        ExitKind::Code(c) if must_zero && *c != 0 && out.stdout == expected => Status::Fail,
        // The sanitizer rerun is not the output comparison. A different stdout
        // with no sanitizer report must not turn a passing case into a failure.
        ExitKind::Code(_) if out.stdout != expected && !asan => Status::Fail,
        ExitKind::Code(_) => Status::Pass,
    };
    // A functional crash under asan recheck is still an asan/crash failure.
    let status = if asan && status == Status::Crash {
        Status::Asan
    } else {
        status
    };
    let detail = if status == Status::Pass {
        String::new()
    } else {
        format!(
            "expected ({} bytes): {}\ngot ({} bytes): {}\n{}",
            expected.len(),
            truncate_bytes(expected, 240),
            out.stdout.len(),
            truncate_bytes(&out.stdout, 240),
            truncate_bytes(&out.stderr, 300)
        )
    };
    TestReport {
        name: name.into(),
        status,
        detail,
    }
}

fn cacheable(source: &str) -> bool {
    !source.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with("#include \"")
    })
}

fn cache_key(cc: &Cc, source: &str, asan: bool) -> Option<String> {
    if !cacheable(source) {
        return None;
    }
    let flags = cc.flags.join(" ");
    Some(Cache::key(&[
        cc.ident.as_bytes(),
        flags.as_bytes(),
        std::env::consts::OS.as_bytes(),
        std::env::consts::ARCH.as_bytes(),
        if asan { b"asan" } else { b"plain" },
        source.as_bytes(),
    ]))
}

fn test_object(
    cc: &Cc,
    cache: &Cache,
    source: &str,
    includes: &[PathBuf],
    work: &Path,
    name: &str,
    asan: bool,
) -> Result<PathBuf, String> {
    if let Some(key) = cache_key(cc, source, asan) {
        if let Some(p) = cache.lookup(&key) {
            return Ok(p);
        }
    }
    let dir = work.join(if asan { "tm-asan" } else { "tm" });
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let c = dir.join(format!("{name}.c"));
    let o = dir.join(format!("{name}.o"));
    fs::write(&c, source).map_err(|e| e.to_string())?;
    let _flight = progress::CompileFlight::enter(asan);
    let r = cc::compile_obj(cc, &c, &o, includes, asan);
    drop(_flight);
    if !r.ok {
        return Err(r.stderr);
    }
    if let Some(key) = cache_key(cc, source, asan) {
        if let Ok(bytes) = fs::read(&o) {
            let _ = cache.store(&key, &bytes);
            if let Some(p) = cache.lookup(&key) {
                return Ok(p);
            }
        }
    }
    Ok(o)
}

fn rerun_asan(
    cc: &Cc,
    cache: &Cache,
    ex: &Exercise,
    staged: &Path,
    includes: &[PathBuf],
    work: &Path,
    timeout: Duration,
) -> Result<Vec<TestReport>, String> {
    if ex.kind == Kind::LibMake {
        // C09 ex01: the turn-in is only a Makefile and the sources are the
        // moulinette's own, so there is no student C code to sanitise.
        return Ok(Vec::new());
    }
    progress::add_leak_total(func_cases(ex));
    let mut tests = Vec::new();
    match ex.kind {
        Kind::Objects | Kind::Program | Kind::LibMake | Kind::LibScript => {
            let built =
                compile_students(cc, staged, includes, work, true, ex.kind == Kind::Objects)?;
            let Build::Objs(objs) = built else {
                return Ok(tests);
            };
            if matches!(ex.kind, Kind::Program) {
                let bin = work.join("prog-asan");
                link_objs(cc, &objs, &bin, true)?;
                for case in ex.tests {
                    if let Case::Prog {
                        name,
                        args,
                        stdin,
                        fixtures,
                        expect,
                    } = case
                    {
                        tests.push(run_prog_case(
                            name, &bin, args, stdin, fixtures, *expect, work, timeout, true,
                        ));
                    }
                }
            } else if matches!(ex.kind, Kind::LibMake | Kind::LibScript) {
                // Link the sanitised objects directly so the student's .c is what gets checked.
                for case in ex.tests {
                    if let Case::Func {
                        name,
                        source,
                        expected,
                        args,
                    } = case
                    {
                        tests.push(run_linked_case(
                            cc,
                            cache,
                            name,
                            source,
                            expected,
                            args,
                            &objs,
                            &work.join("nope.a"),
                            includes,
                            work,
                            timeout,
                            true,
                        ));
                    }
                }
            } else {
                for case in ex.tests {
                    if let Case::Func {
                        name,
                        source,
                        expected,
                        args,
                    } = case
                    {
                        tests.push(run_linked_case(
                            cc,
                            cache,
                            name,
                            source,
                            expected,
                            args,
                            &objs,
                            &work.join("nope.a"),
                            includes,
                            work,
                            timeout,
                            true,
                        ));
                    }
                }
            }
        }
        Kind::Make => {
            let built = compile_students(cc, staged, includes, work, true, false)?;
            let Build::Objs(objs) = built else {
                return Ok(tests);
            };
            let bin = work.join("do-op-asan");
            link_objs(cc, &objs, &bin, true)?;
            for case in ex.tests {
                if let Case::Prog {
                    name,
                    args,
                    stdin,
                    fixtures,
                    expect,
                } = case
                {
                    tests.push(run_prog_case(
                        name, &bin, args, stdin, fixtures, *expect, work, timeout, true,
                    ));
                }
            }
        }
        Kind::Header => {}
    }
    attach_sampled_leaks(ex, &mut tests, staged, work, timeout);
    Ok(tests)
}

struct LeakJob {
    index: usize,
    bin: PathBuf,
    args: Vec<String>,
    stdin: Vec<u8>,
    cwd: PathBuf,
}

/// Output was already compared on the normal run. On macOS, `leaks --atExit`
/// is a separate process and can only add a leak failure. A few cases per
/// exercise are enough to catch a student allocation, and they run together.
fn attach_sampled_leaks(
    ex: &Exercise,
    tests: &mut [TestReport],
    staged: &Path,
    work: &Path,
    timeout: Duration,
) {
    if crate::leaks::tool_path().is_none() {
        return;
    }
    let passing: Vec<usize> = tests
        .iter()
        .enumerate()
        .filter(|(_, test)| test.status == Status::Pass)
        .map(|(i, _)| i)
        .collect();
    let chosen: Vec<usize> = crate::leaks::sample_indices(passing.len())
        .into_iter()
        .map(|i| passing[i])
        .collect();
    let jobs: Vec<LeakJob> = chosen
        .into_iter()
        .filter_map(|index| leak_job(ex, index, staged, work))
        .collect();
    if jobs.is_empty() {
        return;
    }
    let verdicts: Vec<(usize, crate::leaks::Verdict)> = thread::scope(|scope| {
        let mut handles = Vec::new();
        for job in &jobs {
            handles.push(scope.spawn(|| {
                let _flight = progress::LeakTool::enter();
                let verdict =
                    crate::leaks::check(&job.bin, &job.args, &job.stdin, &job.cwd, timeout);
                (job.index, verdict)
            }));
        }
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    for (index, verdict) in verdicts {
        let crate::leaks::Verdict::Leak { detail } = verdict else {
            continue;
        };
        if let Some(slot) = tests.get_mut(index) {
            if slot.status == Status::Pass {
                *slot = TestReport {
                    name: slot.name.clone(),
                    status: Status::Asan,
                    detail,
                };
            }
        }
    }
}

fn leak_job(ex: &Exercise, index: usize, staged: &Path, work: &Path) -> Option<LeakJob> {
    let case = ex.tests.get(index)?;
    match case {
        Case::Func { name, args, .. } => {
            let bin = work.join(format!("run-{name}"));
            if !bin.is_file() {
                return None;
            }
            Some(LeakJob {
                index,
                bin,
                args: args.iter().map(|s| (*s).to_string()).collect(),
                stdin: Vec::new(),
                cwd: work.to_path_buf(),
            })
        }
        Case::Prog {
            name, args, stdin, ..
        } => {
            let bin = match ex.kind {
                Kind::Program => work.join("prog"),
                Kind::Make => staged.join(ex.artifact),
                _ => return None,
            };
            if !bin.is_file() {
                return None;
            }
            Some(LeakJob {
                index,
                bin,
                args: args.iter().map(|s| (*s).to_string()).collect(),
                stdin: stdin.to_vec(),
                cwd: work.join(format!("fx-{name}")),
            })
        }
    }
}

/// Touch `cc` so a missing compiler surfaces in `grade`.
#[allow(dead_code)]
fn _cc_version(cc: &Cc) -> &str {
    let _ = Command::new(&cc.bin);
    &cc.ident
}

#[cfg(test)]
mod tests {
    #[test]
    fn sanitizer_rerun_does_not_grade_output() {
        use crate::exec::{ExitKind, Output};
        use crate::model::Status;
        let out = Output {
            kind: ExitKind::Code(0),
            stdout: Vec::new(),
            stderr: Vec::new(),
        };
        let ignored = super::judge("a1", &out, b"a\n", false, true);
        assert_eq!(ignored.status, Status::Pass);
        let plain = super::judge("a1", &out, b"a\n", false, false);
        assert_eq!(plain.status, Status::Fail);
        let reported = Output {
            kind: ExitKind::Code(1),
            stdout: Vec::new(),
            stderr: b"ERROR: AddressSanitizer: heap-buffer-overflow".to_vec(),
        };
        let hit = super::judge("a1", &reported, b"a\n", false, true);
        assert_eq!(hit.status, Status::Asan);
    }

    #[test]
    fn sanitizer_leak_flag_matches_the_platform() {
        let opts = super::asan_env()[0].1;
        if cfg!(target_os = "macos") {
            assert!(opts.contains("detect_leaks=0"), "{opts}");
        } else {
            assert!(opts.contains("detect_leaks=1"), "{opts}");
            assert!(!opts.contains("detect_leaks=0"), "{opts}");
        }
    }

    #[test]
    fn failure_shows_the_command() {
        assert_eq!(super::invocation("prog", &["a".into()]), "ran  ./prog a");
        assert_eq!(
            super::invocation("prog", &["a".into(), "b c".into()]),
            "ran  ./prog a \"b c\""
        );
    }
}
