use std::path::{Path, PathBuf};

use crate::catalog_gen::EXERCISES;
use crate::model::Exercise;
use crate::util::canon_module;

pub fn by_module(module: &str) -> Vec<&'static Exercise> {
    EXERCISES.iter().filter(|e| e.module == module).collect()
}

pub fn known_modules() -> Vec<&'static str> {
    let mut v = Vec::new();
    for e in EXERCISES {
        if !v.contains(&e.module) {
            v.push(e.module);
        }
    }
    v
}

/// Exercise ids in catalog order, without duplicates (`ex00` … `ex17`).
pub fn known_exercise_ids() -> Vec<&'static str> {
    let mut v = Vec::new();
    for e in EXERCISES {
        if !v.contains(&e.id) {
            v.push(e.id);
        }
    }
    v
}

pub fn exercise_ids_for(modules: &[String]) -> Vec<&'static str> {
    let mut v = Vec::new();
    for module in modules {
        for e in by_module(module) {
            if !v.contains(&e.id) {
                v.push(e.id);
            }
        }
    }
    v
}

pub fn unknown_exercise_message(names: &[&str], valid: &[&str]) -> String {
    let quoted = names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let label = if names.len() == 1 {
        "exercise"
    } else {
        "exercises"
    };
    format!("unknown {label} {quoted}\nvalid: {}", valid.join(" "))
}

/// Folder name `C07`, or a directory that contains `C00`…`C13`, or the module
/// whose turn-in files match the `exNN` tree best.
pub fn detect(root: &Path) -> Vec<String> {
    if let Some(name) = root.file_name().and_then(|s| s.to_str()) {
        if let Some(m) = canon_module(name) {
            if (known_modules().iter().any(|k| *k == m) || !EXERCISES.is_empty())
                && canon_module(name).is_some()
            {
                return vec![m];
            }
        }
    }
    let mut nested = Vec::new();
    if let Ok(rd) = std::fs::read_dir(root) {
        for ent in rd.flatten() {
            if !ent.path().is_dir() {
                continue;
            }
            if let Some(m) = ent.file_name().to_str().and_then(canon_module) {
                nested.push(m);
            }
        }
    }
    nested.sort();
    nested.dedup();
    if !nested.is_empty() {
        return nested;
    }
    let mut best: Option<(String, usize)> = None;
    for module in known_modules() {
        let mut score = 0usize;
        for ex in by_module(module) {
            for f in ex.files {
                if root.join(ex.id).join(f).is_file() {
                    score += 1;
                }
            }
        }
        if score > 0 && best.as_ref().map(|b| score > b.1).unwrap_or(true) {
            best = Some((module.to_string(), score));
        }
    }
    best.map(|b| vec![b.0]).unwrap_or_default()
}

pub fn module_dir(root: &Path, module: &str) -> PathBuf {
    for cand in [
        module.to_string(),
        module.to_ascii_lowercase(),
        module.to_ascii_uppercase(),
    ] {
        let p = root.join(&cand);
        if p.is_dir() {
            return p;
        }
    }
    if let Some(name) = root.file_name().and_then(|s| s.to_str()) {
        if canon_module(name).as_deref() == Some(module) {
            return root.to_path_buf();
        }
    }
    // Inside a module directory already (ex00 present) and the user named it.
    if root.join("ex00").is_dir() || root.join("ex01").is_dir() {
        return root.to_path_buf();
    }
    root.join(module)
}
