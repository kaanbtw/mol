//! Refuse to build from a CRLF checkout.
//!
//! The expected outputs, test mains and reference solutions are compiled into
//! the binary. A Windows checkout with `core.autocrlf=true` turns every
//! expected `\n` into `\r\n`, and the binary then grades correct solutions as
//! "Wrong output" without saying why. `.gitattributes` prevents this for new
//! clones; this check catches a copy made before that or outside git.

use std::fs;
use std::path::{Path, PathBuf};

/// Text test data. `suite/blobs` holds byte-exact inputs, some with `\r` on purpose.
const TEXT_DIRS: &[&str] = &[
    "suite/expected",
    "suite/mains",
    "suite/reference",
    "suite/wrong",
];

fn main() {
    for dir in TEXT_DIRS {
        println!("cargo:rerun-if-changed={dir}");
    }
    println!("cargo:rerun-if-changed=build.rs");

    let mut bad = Vec::new();
    for dir in TEXT_DIRS {
        walk(Path::new(dir), &mut bad);
    }
    if bad.is_empty() {
        return;
    }
    bad.sort();
    let mut msg = format!(
        "\n\n{} test data file(s) have Windows (CRLF) line endings, so every \
         expected output would end in \\r\\n and correct solutions would fail.\n",
        bad.len()
    );
    for path in bad.iter().take(5) {
        msg.push_str(&format!("    {}\n", path.display()));
    }
    if bad.len() > 5 {
        msg.push_str(&format!("    ... and {} more\n", bad.len() - 5));
    }
    msg.push_str(
        "\nFix: clone again with LF line endings:\n\
         \n    git clone --config core.autocrlf=false https://github.com/kaanbtw/mol\n\
         \nor, in this clone (discards local changes to tracked files):\n\
         \n    git rm -r --cached -q . && git reset --hard\n\n",
    );
    panic!("{msg}");
}

fn walk(dir: &Path, bad: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, bad);
        } else if fs::read(&path).is_ok_and(|b| b.windows(2).any(|w| w == b"\r\n")) {
            bad.push(path);
        }
    }
}
