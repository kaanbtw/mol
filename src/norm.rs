//! Forbidden-call, unused-include and Norm checks.
//!
//! Comments and string literals are stripped first so a mention inside either
//! does not count. Only a fixed list of libc names is treated as a call, so a
//! student's own helpers are fine.
//!
//! The Norm (v4.1) marks with (*) the rules the norminette does not check and
//! an evaluator can still flag. Several of them are checked here as warnings:
//! the 42 header, comments in English, `#define` used only for constants, what
//! a header may hold, and the Makefile rules.

use std::collections::BTreeSet;
use std::path::Path;

use crate::model::Kind;

const CHEAT: &[&str] = &[
    "printf", "fprintf", "sprintf", "snprintf", "dprintf", "vprintf", "scanf", "fscanf", "sscanf",
    "puts", "putchar", "fputs", "fwrite", "fread", "fopen", "fclose", "perror", "getchar", "fgets",
    "getline", "exit", "abort", "system", "atoi", "atol", "atoll", "strtol", "strtoul", "malloc",
    "calloc", "realloc", "free", "strlen", "strcpy", "strncpy", "strcat", "strncat", "strcmp",
    "strncmp", "strdup", "strndup", "strstr", "strchr", "strrchr", "memcpy", "memmove", "memset",
    "memchr", "bzero", "bcopy", "read", "write", "open", "close", "strerror", "basename",
    "dirname", "qsort", "bsearch", "isalpha", "isdigit", "isalnum", "isascii", "isprint",
    "isspace", "tolower", "toupper", "abs", "labs", "fork", "pipe", "dup", "dup2", "execve",
    "mmap", "lseek", "getpid",
];

const TYPES: &[&str] = &[
    "void",
    "int",
    "char",
    "short",
    "long",
    "float",
    "double",
    "signed",
    "unsigned",
    "static",
    "const",
    "struct",
    "enum",
    "union",
    "inline",
    "extern",
    "volatile",
    "register",
    "size_t",
    "ssize_t",
    "t_list",
    "t_btree",
    "t_bool",
    "t_point",
    "t_stock_str",
    "off_t",
    "pid_t",
];

fn header_tokens(header: &str) -> Option<&'static [&'static str]> {
    Some(match header {
        "stdio.h" => &[
            "printf", "fprintf", "sprintf", "snprintf", "dprintf", "scanf", "fscanf", "sscanf",
            "puts", "putchar", "fputs", "fwrite", "fread", "fopen", "fclose", "perror", "stdin",
            "stdout", "stderr", "FILE", "EOF", "NULL", "size_t", "fflush", "getchar", "fgets",
            "getline", "putc", "fputc", "BUFSIZ", "SEEK_SET", "SEEK_CUR", "SEEK_END", "sprintf",
        ],
        "stdlib.h" => &[
            "malloc",
            "free",
            "calloc",
            "realloc",
            "exit",
            "atoi",
            "atol",
            "abs",
            "NULL",
            "size_t",
            "EXIT_SUCCESS",
            "EXIT_FAILURE",
            "qsort",
            "bsearch",
            "getenv",
            "system",
            "rand",
            "srand",
        ],
        "unistd.h" => &[
            "write",
            "read",
            "close",
            "STDIN_FILENO",
            "STDOUT_FILENO",
            "STDERR_FILENO",
            "pipe",
            "dup",
            "dup2",
            "fork",
            "execve",
            "getpid",
            "lseek",
            "unlink",
            "sleep",
            "usleep",
            "access",
        ],
        "string.h" => &[
            "strlen", "strerror", "strcpy", "strncpy", "strcat", "strncat", "strcmp", "strncmp",
            "strdup", "strstr", "strchr", "strrchr", "memcpy", "memmove", "memset", "memchr",
            "bzero", "NULL", "size_t",
        ],
        "strings.h" => &["bzero", "bcopy", "strcasecmp", "strncasecmp"],
        "fcntl.h" => &[
            "open", "O_RDONLY", "O_WRONLY", "O_RDWR", "O_CREAT", "O_TRUNC", "O_APPEND", "O_EXCL",
        ],
        "errno.h" => &[
            "errno", "ENOENT", "EACCES", "EAGAIN", "EINTR", "EBADF", "EISDIR", "EINVAL", "EIO",
            "EFAULT", "ENOMEM", "EPERM",
        ],
        "stddef.h" => &["size_t", "NULL", "ptrdiff_t", "wchar_t", "offsetof"],
        "stdint.h" => &[
            "int8_t",
            "int16_t",
            "int32_t",
            "int64_t",
            "uint8_t",
            "uint16_t",
            "uint32_t",
            "uint64_t",
            "intptr_t",
            "uintptr_t",
            "INT32_MAX",
            "UINT32_MAX",
        ],
        "limits.h" => &[
            "INT_MIN",
            "INT_MAX",
            "CHAR_BIT",
            "CHAR_MAX",
            "CHAR_MIN",
            "LONG_MAX",
            "LONG_MIN",
            "UINT_MAX",
            "UCHAR_MAX",
        ],
        "ctype.h" => &[
            "isalpha", "isdigit", "isalnum", "isascii", "isprint", "isspace", "tolower", "toupper",
            "isupper", "islower",
        ],
        "sys/types.h" => &["size_t", "ssize_t", "off_t", "pid_t", "mode_t"],
        "sys/stat.h" => &["stat", "fstat", "lstat", "S_ISREG", "S_ISDIR", "mode_t"],
        "libgen.h" => &["basename", "dirname"],
        _ => return None,
    })
}

#[derive(Default)]
pub struct Norm {
    pub forbidden: Vec<String>,
    pub warnings: Vec<String>,
    /// Makefile lines that pick sources with a wildcard (`*.c`, `$(wildcard ...)`).
    /// The Norm asks for every source to be named, so this fails the exercise.
    pub makefile_wildcards: Vec<String>,
}

pub fn scan_source(filename: &str, src: &str, allow: &[&str]) -> Norm {
    let stripped = strip_literals(src);
    let mut norm = Norm::default();
    let allow_set: BTreeSet<&str> = allow.iter().copied().collect();
    let mut seen_forbid = BTreeSet::new();
    for (ident, prev) in calls(&stripped) {
        if TYPES.contains(&ident)
            || matches!(
                ident,
                "if" | "while" | "for" | "switch" | "return" | "sizeof" | "main"
            )
        {
            continue;
        }
        if TYPES.contains(&prev) || prev == "*" || prev == "," {
            continue;
        }
        if CHEAT.contains(&ident) && !allow_set.contains(ident) && seen_forbid.insert(ident) {
            norm.forbidden
                .push(format!("forbidden: {ident} in {filename}"));
        }
    }
    // A header may include a file for the translation unit that includes it
    // (ft_boolean.h includes unistd.h because the subject says so). Unused
    // includes are only reported in .c files.
    let mut seen_inc = BTreeSet::new();
    if !filename.ends_with(".h") {
        for header in includes(&stripped) {
            if !seen_inc.insert(header.clone()) {
                continue;
            }
            let Some(tokens) = header_tokens(&header) else {
                continue;
            };
            let used = idents(&stripped).any(|t| tokens.contains(&t));
            if !used {
                norm.warnings
                    .push(format!("unused #include <{header}> in {filename}"));
            }
        }
    }
    if filename.ends_with(".h") && !has_guard(&stripped) {
        norm.warnings
            .push(format!("missing include guard in {filename}"));
    }
    if filename.ends_with(".h") {
        check_header_contents(filename, &stripped, &mut norm.warnings);
    }
    check_42_header(filename, src, &mut norm.warnings);
    check_comments(filename, src, &mut norm.warnings);
    check_defines(filename, &stripped, &mut norm.warnings);
    norm
}

/// (*) The 42 header must be up to date: the same login everywhere, a
/// `@student.` address, and an update that is not older than the creation.
/// A missing header is left to the norminette.
fn check_42_header(filename: &str, src: &str, out: &mut Vec<String>) {
    let head: Vec<&str> = src.lines().take(12).collect();
    let Some(by_line) = head.iter().find(|l| l.contains("By: ")) else {
        return;
    };
    let after_by = &by_line[by_line.find("By: ").unwrap_or(0) + 4..];
    let by_login = after_by.split_whitespace().next().unwrap_or("");
    let email = after_by
        .find('<')
        .and_then(|a| {
            after_by[a + 1..]
                .find('>')
                .map(|b| &after_by[a + 1..a + 1 + b])
        })
        .unwrap_or("");
    if !email.contains("@student.") {
        out.push(format!(
            "42 header in {filename}: email <{email}> is not a @student. address"
        ));
    }
    let stamp = |key: &str| -> Option<(String, String)> {
        let line = head.iter().find(|l| l.contains(key))?;
        let rest = line[line.find(key)? + key.len()..].trim_start();
        let date = rest.get(..19)?.to_string();
        let login = rest
            .split(" by ")
            .nth(1)?
            .split_whitespace()
            .next()?
            .to_string();
        Some((date, login))
    };
    let created = stamp("Created:");
    let updated = stamp("Updated:");
    let mut logins = vec![by_login.to_string()];
    for (_, login) in created.iter().chain(updated.iter()) {
        logins.push(login.clone());
    }
    if logins.iter().any(|l| l != &logins[0]) {
        out.push(format!(
            "42 header in {filename}: logins differ ({})",
            logins.join(", ")
        ));
    }
    if let (Some((c, _)), Some((u, _))) = (&created, &updated) {
        // `YYYY/MM/DD HH:MM:SS` sorts as text.
        if u < c {
            out.push(format!(
                "42 header in {filename}: updated {u} is before created {c}"
            ));
        }
    }
}

/// Words that mark a comment as Turkish even when it avoids Turkish letters.
const TURKISH_WORDS: &[&str] = &[
    "ve",
    "bir",
    "bu",
    "icin",
    "ile",
    "degil",
    "eger",
    "sayi",
    "dongu",
    "fonksiyon",
    "fonksiyonu",
    "deger",
    "dizi",
    "kadar",
    "sonra",
    "burada",
    "gibi",
    "yoksa",
    "yazdir",
    "ekrana",
    "karakteri",
    "olursa",
    "olarak",
    "simdi",
    "tane",
    "ediyor",
    "yapar",
    "dondurur",
    "yazar",
    "bulur",
    "kontrol",
    "eksi",
    "arti",
    "bosluk",
    "sifir",
];

/// (*) Comments should be in English. A comment with a Turkish letter, or with
/// two or more common Turkish words, is reported once per file.
fn check_comments(filename: &str, src: &str, out: &mut Vec<String>) {
    for (line, text) in comments(src) {
        // The 42 header is a comment block of ASCII art.
        if text.contains("By: ") || text.contains("Created: ") || text.contains("Updated: ") {
            continue;
        }
        let turkish_letter = text.chars().any(|c| "çğıöşüÇĞİÖŞÜ".contains(c));
        let lower = text.to_lowercase();
        let words: BTreeSet<&str> = lower
            .split(|c: char| !c.is_ascii_alphabetic())
            .filter(|w| TURKISH_WORDS.contains(w))
            .collect();
        if turkish_letter || words.len() >= 2 {
            out.push(format!("comment not in English in {filename}:{line}"));
            return;
        }
    }
}

/// Every comment in `src`, with the line it starts on.
fn comments(src: &str) -> Vec<(usize, String)> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut line = 1;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\n' => {
                line += 1;
                i += 1;
            }
            b'"' | b'\'' => {
                let q = b[i];
                i += 1;
                while i < b.len() && b[i] != q && b[i] != b'\n' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                i += 1;
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                let start = i + 2;
                while i < b.len() && b[i] != b'\n' {
                    i += 1;
                }
                out.push((line, String::from_utf8_lossy(&b[start..i]).into_owned()));
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let start = i + 2;
                let first = line;
                i += 2;
                while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                    if b[i] == b'\n' {
                        line += 1;
                    }
                    i += 1;
                }
                let end = i.min(b.len());
                out.push((first, String::from_utf8_lossy(&b[start..end]).into_owned()));
                i = (i + 2).min(b.len());
            }
            _ => i += 1,
        }
    }
    out
}

const CODE_KEYWORDS: &[&str] = &[
    "if", "else", "while", "for", "do", "return", "switch", "case", "goto", "break", "continue",
];
const TYPE_KEYWORDS: &[&str] = &[
    "int", "char", "void", "long", "short", "unsigned", "signed", "float", "double", "struct",
    "union", "enum", "typedef", "const", "static",
];

/// Macros a Piscine subject asks for by name (C08 `ft_boolean.h`, `ft_abs.h`).
const SUBJECT_MACROS: &[&str] = &["EVEN", "ABS"];

/// (*) A `#define` may only name a literal or constant value. Macros with
/// parameters, or whose body is code or a type, are reported.
fn check_defines(filename: &str, stripped: &str, out: &mut Vec<String>) {
    for raw in stripped.lines() {
        let Some(rest) = raw.trim_start().strip_prefix('#') else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix("define") else {
            continue;
        };
        let rest = rest.trim_start();
        let name_len = rest.bytes().take_while(|c| is_ident_cont(*c)).count();
        let name = &rest[..name_len];
        let tail = &rest[name_len..];
        if SUBJECT_MACROS.contains(&name) {
            continue;
        }
        if tail.starts_with('(') {
            out.push(format!(
                "#define {name} takes parameters in {filename}: only constants are allowed"
            ));
            continue;
        }
        let body = tail.trim();
        let toks: Vec<&str> = idents(body).collect();
        let is_code = body.contains(';')
            || body.contains('{')
            || body.contains('}')
            || toks.iter().any(|t| CODE_KEYWORDS.contains(t));
        let is_type = !toks.contains(&"sizeof") && toks.iter().any(|t| TYPE_KEYWORDS.contains(t));
        if is_code || is_type {
            out.push(format!(
                "#define {name} hides code in {filename}: only constants are allowed"
            ));
        }
    }
}

/// (*) A header may hold includes, declarations, defines, prototypes and
/// macros. A function body or an initialised variable is reported.
fn check_header_contents(filename: &str, stripped: &str, out: &mut Vec<String>) {
    let mut depth = 0i32;
    let mut stmt = String::new();
    let mut last = b' ';
    for line in stripped.lines() {
        if line.trim_start().starts_with('#') {
            continue;
        }
        for c in line.bytes() {
            match c {
                b'{' => {
                    if depth == 0 && last == b')' {
                        out.push(format!("function body in header {filename}"));
                        return;
                    }
                    depth += 1;
                }
                b'}' => depth -= 1,
                b';' if depth == 0 => {
                    if stmt.contains('=') {
                        out.push(format!("initialised variable in header {filename}"));
                        return;
                    }
                    stmt.clear();
                }
                _ if depth == 0 => stmt.push(c as char),
                _ => {}
            }
            if !c.is_ascii_whitespace() {
                last = c;
            }
        }
        stmt.push(' ');
    }
}

/// The Norm's Makefile rules: `all`, `clean`, `fclean` and `re` exist, `all`
/// is the default goal, and sources are named rather than matched with a
/// wildcard. Returns (wildcard lines, warnings). `rm` lines may use a wildcard.
pub fn scan_makefile(text: &str) -> (Vec<String>, Vec<String>) {
    let mut wildcards = Vec::new();
    let mut warnings = Vec::new();
    let mut first_rule: Option<String> = None;
    let mut targets = BTreeSet::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("");
        let recipe = raw.starts_with('\t');
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let rm = recipe && t.trim_start_matches(['@', '-']).starts_with("rm ");
        if !rm && (t.contains("*.c") || t.contains("*.o") || t.contains("wildcard")) {
            wildcards.push(format!("Makefile:{}: {t}", n + 1));
        }
        if recipe {
            continue;
        }
        let Some(colon) = t.find(':') else {
            continue;
        };
        if t[..colon].contains('=') || t[colon + 1..].starts_with('=') {
            continue;
        }
        let names: Vec<&str> = t[..colon].split_whitespace().collect();
        if first_rule.is_none()
            && names
                .iter()
                .any(|s| !s.starts_with('.') && !s.contains('%'))
        {
            first_rule = Some(t[..colon].trim().to_string());
        }
        targets.extend(names.into_iter().map(str::to_string));
    }
    if let Some(first) = &first_rule {
        if !first.split_whitespace().any(|s| s == "all") {
            warnings.push(format!(
                "Makefile: the default rule is `{first}`, not `all`"
            ));
        }
    }
    for rule in ["all", "clean", "fclean", "re"] {
        if !targets.contains(rule) {
            warnings.push(format!("Makefile: missing rule `{rule}`"));
        }
    }
    (wildcards, warnings)
}

fn has_guard(src: &str) -> bool {
    src.contains("#ifndef") || src.contains("#pragma once") || src.contains("!defined")
}

pub fn scan_tree(dir: &Path, expected: &[&str], kind: Kind, allow: &[&str]) -> Norm {
    let mut norm = Norm::default();
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return norm,
    };
    let mut names = Vec::new();
    for ent in entries.flatten() {
        let name = ent.file_name().to_string_lossy().to_string();
        if name == ".DS_Store" || name.starts_with("._") {
            continue;
        }
        names.push(name);
    }
    names.sort();
    for name in &names {
        let path = dir.join(name);
        if path.is_dir() {
            if name.ends_with(".dSYM")
                || (kind != Kind::Make && kind != Kind::LibMake && kind != Kind::LibScript)
            {
                norm.warnings.push(format!("extra file {name}"));
            }
            continue;
        }
        let listed = expected.iter().any(|f| *f == name);
        // do-op accepts whatever sources the student needs. Other exercises are
        // limited to the turn-in list so a stray main.c is reported.
        let artifact_ok = match kind {
            Kind::Make => {
                name.ends_with(".c")
                    || name.ends_with(".h")
                    || name == "Makefile"
                    || name == "makefile"
            }
            _ => listed,
        };
        if !artifact_ok {
            norm.warnings.push(format!("extra file {name}"));
        }
        if name == "Makefile" || name == "makefile" {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let (wild, warn) = scan_makefile(&text);
                norm.makefile_wildcards.extend(wild);
                norm.warnings.extend(warn);
            }
        }
        if name.ends_with(".c") || name.ends_with(".h") {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let part = scan_source(name, &text, allow);
                norm.forbidden.extend(part.forbidden);
                norm.warnings.extend(part.warnings);
            }
        }
    }
    norm
}

/// Remove comments, string literals and char literals so they cannot trigger checks.
fn strip_literals(src: &str) -> String {
    let b = src.as_bytes();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'/' {
            i += 2;
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'*' {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
            out.push(' ');
            continue;
        }
        if b[i] == b'"' {
            i += 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            i = (i + 1).min(b.len());
            out.push_str("\"\"");
            continue;
        }
        if b[i] == b'\'' {
            i += 1;
            while i < b.len() && b[i] != b'\'' {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            i = (i + 1).min(b.len());
            out.push_str("''");
            continue;
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

fn idents(src: &str) -> impl Iterator<Item = &str> {
    IdentIter { src, i: 0 }
}

struct IdentIter<'a> {
    src: &'a str,
    i: usize,
}

impl<'a> Iterator for IdentIter<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<Self::Item> {
        let b = self.src.as_bytes();
        while self.i < b.len() && !is_ident_start(b[self.i]) {
            self.i += 1;
        }
        if self.i >= b.len() {
            return None;
        }
        let start = self.i;
        self.i += 1;
        while self.i < b.len() && is_ident_cont(b[self.i]) {
            self.i += 1;
        }
        Some(&self.src[start..self.i])
    }
}

fn is_ident_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}
fn is_ident_cont(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// (callee, previous token) for every `ident (` that looks like a call or declarator.
fn calls(src: &str) -> Vec<(&str, &str)> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    let mut prev = "";
    while i < b.len() {
        if !is_ident_start(b[i]) {
            if !b[i].is_ascii_whitespace() {
                // single-char token, remembered when it matters
                if b[i] == b'*'
                    || b[i] == b','
                    || b[i] == b'('
                    || b[i] == b';'
                    || b[i] == b'{'
                    || b[i] == b'='
                {
                    // store as a static-like slice into src (one byte)
                    prev = &src[i..i + 1];
                }
            }
            i += 1;
            continue;
        }
        let start = i;
        i += 1;
        while i < b.len() && is_ident_cont(b[i]) {
            i += 1;
        }
        let ident = &src[start..i];
        let mut j = i;
        while j < b.len() && b[j].is_ascii_whitespace() {
            j += 1;
        }
        if j < b.len() && b[j] == b'(' {
            out.push((ident, prev));
        }
        prev = ident;
    }
    out
}

fn includes(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in src.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("#") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix("include") else {
            continue;
        };
        let rest = rest.trim_start();
        if let Some(rest) = rest.strip_prefix('<') {
            if let Some(end) = rest.find('>') {
                out.push(rest[..end].to_string());
            }
        }
    }
    out
}

/// True when `src` defines `name` (a type or `*` sits immediately before it).
pub fn defines_fn(src: &str, name: &str) -> bool {
    let stripped = strip_literals(src);
    calls(&stripped)
        .into_iter()
        .any(|(id, prev)| id == name && (TYPES.contains(&prev) || prev == "*"))
}

pub fn calls_fn(src: &str, name: &str) -> bool {
    let stripped = strip_literals(src);
    calls(&stripped).into_iter().any(|(id, _)| id == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printf_in_comment_is_ignored() {
        let n = scan_source("a.c", "int ft(void){ /* printf */ return 0; }\n", &[]);
        assert!(n.forbidden.is_empty());
    }

    #[test]
    fn printf_call_is_forbidden() {
        let n = scan_source("a.c", "void ft(void){ printf(\"hi\"); }\n", &["write"]);
        assert!(n.forbidden.iter().any(|s| s.contains("printf")));
    }

    #[test]
    fn write_allowed() {
        let n = scan_source(
            "a.c",
            "#include <unistd.h>\nvoid ft(char c){ write(1, &c, 1); }\n",
            &["write"],
        );
        assert!(n.forbidden.is_empty(), "{:?}", n.forbidden);
        assert!(n.warnings.is_empty(), "{:?}", n.warnings);
    }

    #[test]
    fn unused_stdio() {
        let n = scan_source(
            "a.c",
            "#include <stdio.h>\n#include <unistd.h>\nvoid ft(char c){ write(1, &c, 1); }\n",
            &["write"],
        );
        assert!(n.warnings.iter().any(|s| s.contains("stdio.h")));
        assert!(!n.warnings.iter().any(|s| s.contains("unistd.h")));
    }

    const HEADER: &str = "\
/* ************************************************************************** */
/*                                                                            */
/*                                                        :::      ::::::::   */
/*   a.c                                                :+:      :+:    :+:   */
/*                                                    +:+ +:+         +:+     */
/*   By: kaan <kaan@student.42istanbul.com.tr>      +#+  +:+       +#+        */
/*                                                +#+#+#+#+#+   +#+           */
/*   Created: 2026/12/01 10:00:00 by kaan              #+#    #+#             */
/*   Updated: 2026/12/02 10:00:00 by kaan             ###   ########.fr       */
/*                                                                            */
/* ************************************************************************** */
";

    #[test]
    fn good_42_header_is_quiet() {
        let n = scan_source("a.c", &format!("{HEADER}int\tft(void)\n{{\n\treturn (0);\n}}\n"), &[]);
        assert!(n.warnings.is_empty(), "{:?}", n.warnings);
    }

    #[test]
    fn stale_42_header() {
        let src = HEADER
            .replace("kaan@student.42istanbul.com.tr", "marvin@42.fr")
            .replace("Updated: 2026/12/02 10:00:00 by kaan ", "Updated: 2026/11/02 10:00:00 by ali  ");
        let n = scan_source("a.c", &src, &[]);
        assert!(n.warnings.iter().any(|w| w.contains("@student.")), "{:?}", n.warnings);
        assert!(n.warnings.iter().any(|w| w.contains("logins differ")), "{:?}", n.warnings);
        assert!(n.warnings.iter().any(|w| w.contains("before created")), "{:?}", n.warnings);
    }

    #[test]
    fn turkish_comment() {
        let n = scan_source("a.c", "// sayıyı yazdırır\nint x;\n", &[]);
        assert!(n.warnings.iter().any(|w| w.contains("a.c:1")), "{:?}", n.warnings);
        let n = scan_source("a.c", "int x;\n/* bu fonksiyon sayi yazar */\n", &[]);
        assert!(n.warnings.iter().any(|w| w.contains("a.c:2")), "{:?}", n.warnings);
        let n = scan_source("a.c", "/* prints the number */\nint x;\n", &[]);
        assert!(n.warnings.is_empty(), "{:?}", n.warnings);
    }

    #[test]
    fn define_rules() {
        let src = "#ifndef A_H\n# define A_H\n# define SIZE 42\n# define MSG \"hi\"\n\
                   # define BYTES (sizeof(int) * 2)\n# define EVEN(n) ((n) % 2 == 0)\n\
                   # define MAX(a, b) a\n# define LOOP while (1)\n# define INT int\n#endif\n";
        let n = scan_source("a.h", src, &[]);
        let bad: Vec<_> = n.warnings.iter().filter(|w| w.contains("#define")).collect();
        assert_eq!(bad.len(), 3, "{bad:?}");
        assert!(bad.iter().any(|w| w.contains("MAX")));
        assert!(bad.iter().any(|w| w.contains("LOOP")));
        assert!(bad.iter().any(|w| w.contains("INT")));
    }

    #[test]
    fn header_contents() {
        let ok = "#ifndef A_H\n# define A_H\ntypedef struct s_a\n{\n\tint\tx;\n}\tt_a;\n\
                  enum e_b\n{\n\tB = 1\n};\nint\tft(void);\n#endif\n";
        assert!(scan_source("a.h", ok, &[]).warnings.is_empty());
        let body = "#ifndef A_H\n# define A_H\nint\tft(void)\n{\n\treturn (0);\n}\n#endif\n";
        assert!(scan_source("a.h", body, &[]).warnings.iter().any(|w| w.contains("function body")));
        let init = "#ifndef A_H\n# define A_H\nint\tg_x = 3;\n#endif\n";
        assert!(scan_source("a.h", init, &[]).warnings.iter().any(|w| w.contains("initialised")));
    }

    #[test]
    fn makefile_rules() {
        let good = "NAME = a\nSRC = a.c b.c\nall: $(NAME)\n$(NAME): $(SRC)\n\tcc $(SRC) -o $(NAME)\n\
                    clean:\n\trm -f *.o\nfclean: clean\n\trm -f $(NAME)\nre: fclean all\n\
                    .PHONY: all clean fclean re\n";
        let (wild, warn) = scan_makefile(good);
        assert!(wild.is_empty() && warn.is_empty(), "{wild:?} {warn:?}");
        let bad = "SRC = $(wildcard *.c)\n$(NAME): $(SRC)\n\tcc *.c -o a\nall: $(NAME)\n";
        let (wild, warn) = scan_makefile(bad);
        assert_eq!(wild.len(), 2, "{wild:?}");
        assert!(warn.iter().any(|w| w.contains("default rule")), "{warn:?}");
        assert!(warn.iter().any(|w| w.contains("`re`")), "{warn:?}");
    }

    #[test]
    fn string_mention_not_a_call() {
        let n = scan_source(
            "a.c",
            "void ft(void){ char *s = \"printf\"; (void)s; }\n",
            &[],
        );
        assert!(n.forbidden.is_empty());
    }
}
