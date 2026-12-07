use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
    Es,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::Es => "es",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let s = raw.trim().to_ascii_lowercase();
        let s = s.split(['.', '_', '@']).next().unwrap_or("");
        match s {
            "en" | "english" => Some(Lang::En),
            "fr" | "french" | "francais" | "français" => Some(Lang::Fr),
            "es" | "spanish" | "espanol" | "español" => Some(Lang::Es),
            _ => None,
        }
    }
}

/// CLI flag, then MOL_LANG, then ~/.mol/config, then LC_ALL / LANG.
pub fn resolve(cli: Option<Lang>, data_dir: &Path) -> Lang {
    if let Some(l) = cli {
        return l;
    }
    if let Ok(v) = std::env::var("MOL_LANG") {
        if let Some(l) = Lang::parse(&v) {
            return l;
        }
    }
    if let Some(l) = read_config(data_dir) {
        return l;
    }
    for key in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(key) {
            if v.is_empty() || v == "C" || v == "POSIX" {
                continue;
            }
            if let Some(l) = Lang::parse(&v) {
                return l;
            }
        }
    }
    Lang::En
}

pub fn read_config(data_dir: &Path) -> Option<Lang> {
    let text = std::fs::read_to_string(data_dir.join("config")).ok()?;
    for line in text.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("lang=") {
            return Lang::parse(v);
        }
    }
    None
}

pub fn write_config(data_dir: &Path, lang: Lang) -> std::io::Result<()> {
    std::fs::create_dir_all(data_dir)?;
    std::fs::write(data_dir.join("config"), format!("lang={}\n", lang.code()))
}

pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        (Lang::En, "score") => "score",
        (Lang::Fr, "score") => "note",
        (Lang::Es, "score") => "nota",
        (Lang::En, "time") => "time",
        (Lang::Fr, "time") => "temps",
        (Lang::Es, "time") => "tiempo",
        (Lang::En, "warnings") => "warnings",
        (Lang::Fr, "warnings") => "avertissements",
        (Lang::Es, "warnings") => "avisos",
        (Lang::En, "none") => "none",
        (Lang::Fr, "none") => "aucun",
        (Lang::Es, "none") => "ninguno",
        (Lang::En, "forbidden") => "forbidden",
        (Lang::Fr, "forbidden") => "interdit",
        (Lang::Es, "forbidden") => "prohibido",
        (Lang::En, "missing") => "missing",
        (Lang::Fr, "missing") => "manquant",
        (Lang::Es, "missing") => "ausente",
        (Lang::En, "stopped") => "stopped at first failure",
        (Lang::Fr, "stopped") => "arrêt à la première erreur",
        (Lang::Es, "stopped") => "parada en el primer fallo",
        (Lang::En, "compile") => "compile",
        (Lang::Fr, "compile") => "compilation",
        (Lang::Es, "compile") => "compilacion",
        (Lang::En, "exercises") => "exercises",
        (Lang::Fr, "exercises") => "exercices",
        (Lang::Es, "exercises") => "ejercicios",
        (Lang::En, "grand") | (Lang::Fr, "grand") | (Lang::Es, "grand") => "total",
        _ => "",
    }
}
