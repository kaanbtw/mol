//! Forbidden-call and unused-include checks.
//!
//! Comments and string literals are stripped first so a mention inside either
//! does not count. Only a fixed list of libc names is treated as a call, so a
//! student's own helpers are fine.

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
            "strlen", "strcpy", "strncpy", "strcat", "strncat", "strcmp", "strncmp", "strdup",
            "strstr", "strchr", "strrchr", "memcpy", "memmove", "memset", "memchr", "bzero",
            "NULL", "size_t",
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
    norm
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
            if name.ends_with(".dSYM") {
                norm.warnings.push(format!("extra file {name}"));
            } else if kind != Kind::Make && kind != Kind::LibMake && kind != Kind::LibScript {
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
