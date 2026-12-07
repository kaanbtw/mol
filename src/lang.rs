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
        (Lang::En, "pass") => "pass",
        (Lang::Fr, "pass") => "ok",
        (Lang::Es, "pass") => "ok",
        (Lang::En, "fail") => "fail",
        (Lang::Fr, "fail") => "ko",
        (Lang::Es, "fail") => "ko",
        (Lang::En, "details") => "details",
        (Lang::Fr, "details") => "details",
        (Lang::Es, "details") => "detalles",
        (Lang::En, "totals") => "totals",
        (Lang::Fr, "totals") => "total",
        (Lang::Es, "totals") => "total",
        (Lang::En, "passed") => "passed",
        (Lang::Fr, "passed") => "reussis",
        (Lang::Es, "passed") => "aprobados",
        (Lang::En, "failed") => "failed",
        (Lang::Fr, "failed") => "echoues",
        (Lang::Es, "failed") => "fallidos",
        (Lang::En, "expected") => "expected",
        (Lang::Fr, "expected") => "attendu",
        (Lang::Es, "expected") => "esperado",
        (Lang::En, "got") => "got",
        (Lang::Fr, "got") => "obtenu",
        (Lang::Es, "got") => "obtenido",
        (Lang::En, "truncated") => "truncated",
        (Lang::Fr, "truncated") => "tronque",
        (Lang::Es, "truncated") => "truncado",
        (Lang::En, "miss_h") => "Missing",
        (Lang::Fr, "miss_h") => "Manquant",
        (Lang::Es, "miss_h") => "Ausente",
        (Lang::En, "comp_h") => "Compile error",
        (Lang::Fr, "comp_h") => "Erreur de compilation",
        (Lang::Es, "comp_h") => "Error de compilacion",
        (Lang::En, "forb_h") => "Forbidden function",
        (Lang::Fr, "forb_h") => "Fonction interdite",
        (Lang::Es, "forb_h") => "Funcion prohibida",
        (Lang::En, "crash_h") => "Crash",
        (Lang::Fr, "crash_h") => "Crash",
        (Lang::Es, "crash_h") => "Caida",
        (Lang::En, "time_h") => "Timeout",
        (Lang::Fr, "time_h") => "Temps depasse",
        (Lang::Es, "time_h") => "Tiempo agotado",
        (Lang::En, "leak_h") => "Memory leak",
        (Lang::Fr, "leak_h") => "Fuite memoire",
        (Lang::Es, "leak_h") => "Fuga de memoria",
        (Lang::En, "mem_h") => "Memory error",
        (Lang::Fr, "mem_h") => "Erreur memoire",
        (Lang::Es, "mem_h") => "Error de memoria",
        (Lang::En, "wrong_h") => "Wrong output",
        (Lang::Fr, "wrong_h") => "Sortie incorrecte",
        (Lang::Es, "wrong_h") => "Salida incorrecta",
        (Lang::En, "fail_h") => "Failed test",
        (Lang::Fr, "fail_h") => "Test echoue",
        (Lang::Es, "fail_h") => "Prueba fallida",
        (Lang::En, "warn_h") => "Warning",
        (Lang::Fr, "warn_h") => "Avertissement",
        (Lang::Es, "warn_h") => "Aviso",
        (Lang::En, "compiler") => "Checking compiler",
        (Lang::Fr, "compiler") => "Verification du compilateur",
        (Lang::Es, "compiler") => "Comprobando el compilador",
        (Lang::En, "preparing") => "Preparing tests",
        (Lang::Fr, "preparing") => "Preparation des tests",
        (Lang::Es, "preparing") => "Preparando pruebas",
        (Lang::En, "leaks") => "Preparing leak checks",
        (Lang::Fr, "leaks") => "Controle des fuites",
        (Lang::Es, "leaks") => "Preparando fugas",
        (Lang::En, "grading") => "Grading",
        (Lang::Fr, "grading") => "Correction",
        (Lang::Es, "grading") => "Corrigiendo",
        (Lang::En, "leaktool") => "Checking leaks",
        (Lang::Fr, "leaktool") => "Controle des fuites",
        (Lang::Es, "leaktool") => "Revisando fugas",
        _ => "",
    }
}
