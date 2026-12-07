use std::path::PathBuf;

use crate::detect;
use crate::lang::Lang;
use crate::util::{self, canon_exercise, canon_module};

#[derive(Debug)]
pub enum Cmd {
    Grade {
        modules: Vec<String>,
        /// Exercise ids to grade (`ex00`). Empty grades every exercise.
        exercises: Vec<String>,
        path: PathBuf,
        strict: bool,
        lang: Option<Lang>,
    },
    Lang(Lang),
    Update,
    Uninstall,
    Version,
    CacheClear,
    Help,
}

pub fn parse(args: &[String]) -> Result<Cmd, String> {
    let mut modules = Vec::new();
    let mut exercises = Vec::new();
    let mut path = PathBuf::from(".");
    let mut strict = false;
    let mut lang = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            i += 1;
            while i < args.len() {
                push_target(&mut modules, &mut exercises, &args[i])?;
                i += 1;
            }
            break;
        }
        if a == "-h" || a == "--help" || a == "help" {
            return Ok(Cmd::Help);
        }
        if a == "--version" || a == "version" || a == "-V" {
            return Ok(Cmd::Version);
        }
        if a == "update" {
            return Ok(Cmd::Update);
        }
        if a == "uninstall" {
            return Ok(Cmd::Uninstall);
        }
        if a == "cache" {
            let sub = args.get(i + 1).map(String::as_str).unwrap_or("");
            if sub == "clear" {
                return Ok(Cmd::CacheClear);
            }
            return Err("usage: mol cache clear".into());
        }
        if a == "lang" {
            let code = args.get(i + 1).ok_or("usage: mol lang <en|fr|es>")?;
            let l = Lang::parse(code).ok_or_else(|| format!("unknown language `{code}`"))?;
            return Ok(Cmd::Lang(l));
        }
        if a == "--strict" {
            strict = true;
            i += 1;
            continue;
        }
        if a == "--lang" {
            let code = args.get(i + 1).ok_or("usage: mol --lang <en|fr|es>")?;
            lang = Some(Lang::parse(code).ok_or_else(|| format!("unknown language `{code}`"))?);
            i += 2;
            continue;
        }
        if a == "--path" {
            let p = args.get(i + 1).ok_or("usage: mol --path <dir>")?;
            path = PathBuf::from(p);
            i += 2;
            continue;
        }
        if let Some(v) = a.strip_prefix("--path=") {
            path = PathBuf::from(v);
            i += 1;
            continue;
        }
        if let Some(v) = a.strip_prefix("--lang=") {
            lang = Some(Lang::parse(v).ok_or_else(|| format!("unknown language `{v}`"))?);
            i += 1;
            continue;
        }
        if a == "run" {
            i += 1;
            continue;
        }
        if a.starts_with('-') {
            return Err(format!("unknown flag `{a}`"));
        }
        push_target(&mut modules, &mut exercises, a)?;
        i += 1;
    }
    Ok(Cmd::Grade {
        modules,
        exercises,
        path,
        strict,
        lang,
    })
}

fn push_target(
    modules: &mut Vec<String>,
    exercises: &mut Vec<String>,
    raw: &str,
) -> Result<(), String> {
    if let Some(m) = canon_module(raw) {
        if !modules.iter().any(|e| e == &m) {
            modules.push(m);
        }
        return Ok(());
    }
    if util::looks_like_exercise(raw) {
        let known = detect::known_exercise_ids();
        let Some(id) = canon_exercise(raw) else {
            return Err(detect::unknown_exercise_message(&[raw], &known));
        };
        if !known.contains(&id.as_str()) {
            return Err(detect::unknown_exercise_message(&[raw], &known));
        }
        if !exercises.iter().any(|e| e == &id) {
            exercises.push(id);
        }
        return Ok(());
    }
    Err(format!("unknown module `{raw}`"))
}

pub fn help(lang: Lang) -> String {
    let _ = lang;
    format!(
        "\
mol {ver} — local grader for the 42 C Piscine

usage:
  mol [Cxx] [--path dir] [--strict] [--lang en|fr|es]
  mol ex00 [ex03 ...]
  mol run C07 --path dir --strict
  mol lang <en|fr|es>
  mol update
  mol uninstall
  mol --version
  mol version
  mol cache clear

The module is detected from the current directory name or its exNN files.
An exNN argument grades only those exercises.
MOL_LANG overrides the saved language. --lang overrides both for one run.
",
        ver = env!("CARGO_PKG_VERSION")
    )
}

pub fn default_root() -> PathBuf {
    PathBuf::from(".")
}

pub fn data() -> PathBuf {
    util::data_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_args(args: &[&str]) -> Result<Cmd, String> {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        parse(&owned)
    }

    fn grade_cmd(args: &[&str]) -> (Vec<String>, Vec<String>, PathBuf, bool) {
        match parse_args(args).unwrap() {
            Cmd::Grade {
                modules,
                exercises,
                path,
                strict,
                ..
            } => (modules, exercises, path, strict),
            other => panic!("expected grade, got {other:?}"),
        }
    }

    #[test]
    fn one_exercise_and_several() {
        let (modules, exercises, _, _) = grade_cmd(&["ex00"]);
        assert!(modules.is_empty());
        assert_eq!(exercises, vec!["ex00".to_string()]);

        let (modules, exercises, path, strict) =
            grade_cmd(&["ex03", "C07", "ex00", "ex03", "--strict", "--path", "proj"]);
        assert_eq!(modules, vec!["C07".to_string()]);
        assert_eq!(exercises, vec!["ex03".to_string(), "ex00".to_string()]);
        assert_eq!(path, PathBuf::from("proj"));
        assert!(strict);

        let (_, exercises, _, _) = grade_cmd(&["run", "EX0", "--", "ex3"]);
        assert_eq!(exercises, vec!["ex00".to_string(), "ex03".to_string()]);
    }

    #[test]
    fn bare_numbers_stay_modules() {
        let (modules, exercises, _, _) = grade_cmd(&["0"]);
        assert_eq!(modules, vec!["C00".to_string()]);
        assert!(exercises.is_empty());
        let (modules, exercises, _, _) = grade_cmd(&["03"]);
        assert_eq!(modules, vec!["C03".to_string()]);
        assert!(exercises.is_empty());
    }

    #[test]
    fn unknown_exercise_lists_valid_ids() {
        let err = parse_args(&["ex99"]).unwrap_err();
        assert!(err.starts_with("unknown exercise `ex99`"), "{err}");
        let valid = err.split("valid: ").nth(1).unwrap();
        assert!(valid.split_whitespace().any(|id| id == "ex00"));
        assert!(valid.split_whitespace().any(|id| id == "ex17"));
        assert!(!valid.split_whitespace().any(|id| id == "ex18"));
        assert!(!valid.split_whitespace().any(|id| id == "ex99"));

        let err = parse_args(&["ex100"]).unwrap_err();
        assert!(err.contains("unknown exercise `ex100`"), "{err}");
        assert_eq!(parse_args(&["nope"]).unwrap_err(), "unknown module `nope`");
    }

    #[test]
    fn help_mentions_exercise_runs() {
        let text = help(Lang::En);
        assert!(text.contains("mol ex00 [ex03 ...]"));
        assert!(text.contains("grades only those exercises"));
        assert!(text.contains("mol --version"));
    }

    #[test]
    fn version_and_update_commands() {
        assert!(matches!(parse_args(&["--version"]).unwrap(), Cmd::Version));
        assert!(matches!(parse_args(&["-V"]).unwrap(), Cmd::Version));
        assert!(matches!(parse_args(&["version"]).unwrap(), Cmd::Version));
        assert!(matches!(parse_args(&["update"]).unwrap(), Cmd::Update));
    }
}
