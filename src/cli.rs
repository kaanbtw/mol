use std::path::PathBuf;

use crate::lang::Lang;
use crate::util::{self, canon_module};

#[derive(Debug)]
pub enum Cmd {
    Grade {
        modules: Vec<String>,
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
    let mut path = PathBuf::from(".");
    let mut strict = false;
    let mut lang = None;
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "--" {
            i += 1;
            while i < args.len() {
                push_mod(&mut modules, &args[i])?;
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
        push_mod(&mut modules, a)?;
        i += 1;
    }
    Ok(Cmd::Grade {
        modules,
        path,
        strict,
        lang,
    })
}

fn push_mod(modules: &mut Vec<String>, raw: &str) -> Result<(), String> {
    let Some(m) = canon_module(raw) else {
        return Err(format!("unknown module `{raw}`"));
    };
    if !modules.iter().any(|e| e == &m) {
        modules.push(m);
    }
    Ok(())
}

pub fn help(lang: Lang) -> String {
    let _ = lang;
    format!(
        "\
mol {ver} — local grader for the 42 C Piscine

usage:
  mol [Cxx] [--path dir] [--strict] [--lang en|fr|es]
  mol run C07 --path dir --strict
  mol lang <en|fr|es>
  mol update
  mol uninstall
  mol version
  mol cache clear

The module is detected from the current directory name or its exNN files.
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
