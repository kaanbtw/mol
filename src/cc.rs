//! Compiler driver. Flags match the Piscine (`-Wall -Wextra -Werror`) and force
//! C17 so empty parameter lists in subject prototypes still compile on C23
//! compilers. Clang also needs `-Wno-deprecated-non-prototype` for that; the
//! flag is added only when this `cc` accepts it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::exec::{self, ExitKind, RunSpec};

#[derive(Clone)]
pub struct Cc {
    pub bin: String,
    pub flags: Vec<String>,
    /// Stable identity mixed into cache keys.
    pub ident: String,
    pub asan: bool,
}

impl Cc {
    pub fn detect() -> Result<Self, String> {
        let bin = std::env::var("MOL_CC").unwrap_or_else(|_| "cc".to_string());
        let probe = Command::new(&bin)
            .arg("-dumpmachine")
            .output()
            .map_err(|_| format!("compiler `{bin}` not found"))?;
        if !probe.status.success() {
            return Err(format!("compiler `{bin}` is not usable"));
        }
        let machine = String::from_utf8_lossy(&probe.stdout).trim().to_string();
        let ver = Command::new(&bin)
            .arg("-dumpversion")
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let banner = Command::new(&bin)
            .arg("--version")
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.lines().next().map(|l| l.to_string()))
            .unwrap_or_default();
        let mut flags = vec![
            "-Wall".into(),
            "-Wextra".into(),
            "-Werror".into(),
            "-std=gnu17".into(),
        ];
        if flag_ok(&bin, "-Wno-deprecated-non-prototype") {
            flags.push("-Wno-deprecated-non-prototype".into());
        }
        let asan = asan_ok(&bin, &flags);
        Ok(Self {
            bin,
            flags,
            ident: format!("{banner}\n{ver}\n{machine}"),
            asan,
        })
    }
}

fn flag_ok(bin: &str, flag: &str) -> bool {
    let src = "int main(void){return 0;}\n";
    let dir = std::env::temp_dir().join(format!("mol-flag-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let c = dir.join("t.c");
    let o = dir.join("t.o");
    let _ = std::fs::write(&c, src);
    let ok = Command::new(bin)
        .args([
            "-Wall",
            "-Wextra",
            "-Werror",
            "-std=gnu17",
            flag,
            "-c",
            c.to_str().unwrap(),
            "-o",
        ])
        .arg(&o)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    let _ = std::fs::remove_dir_all(&dir);
    ok
}

fn asan_ok(bin: &str, flags: &[String]) -> bool {
    let dir = std::env::temp_dir().join(format!("mol-asan-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let c = dir.join("a.c");
    let bin_out = dir.join("a.out");
    let _ = std::fs::write(&c, "int main(void){return 0;}\n");
    let mut cmd = Command::new(bin);
    cmd.args(flags)
        .arg("-fsanitize=address")
        .arg(&c)
        .arg("-o")
        .arg(&bin_out);
    let ok = cmd.output().map(|o| o.status.success()).unwrap_or(false);
    let _ = std::fs::remove_dir_all(&dir);
    exec::remove_dsym(&std::env::temp_dir());
    ok
}

pub struct CompileOut {
    pub ok: bool,
    pub stderr: String,
}

pub fn compile_obj(
    cc: &Cc,
    src: &Path,
    out: &Path,
    includes: &[PathBuf],
    asan: bool,
) -> CompileOut {
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut cmd = Command::new(&cc.bin);
    cmd.args(&cc.flags);
    if asan {
        cmd.arg("-fsanitize=address");
    }
    for inc in includes {
        cmd.arg("-I").arg(inc);
    }
    cmd.arg("-c").arg(src).arg("-o").arg(out);
    if let Some(dir) = out.parent() {
        cmd.current_dir(dir);
        cmd.env("TMPDIR", dir);
    }
    match cmd.output() {
        Ok(o) => {
            if let Some(dir) = out.parent() {
                exec::remove_dsym(dir);
            }
            CompileOut {
                ok: o.status.success() && out.exists(),
                stderr: String::from_utf8_lossy(&o.stderr).into_owned()
                    + &String::from_utf8_lossy(&o.stdout),
            }
        }
        Err(e) => CompileOut {
            ok: false,
            stderr: e.to_string(),
        },
    }
}

pub fn link(cc: &Cc, objs: &[PathBuf], out: &Path, asan: bool) -> CompileOut {
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut cmd = Command::new(&cc.bin);
    cmd.args(&cc.flags);
    if asan {
        cmd.arg("-fsanitize=address");
    }
    for o in objs {
        cmd.arg(o);
    }
    cmd.arg("-o").arg(out);
    if let Some(dir) = out.parent() {
        cmd.current_dir(dir);
        cmd.env("TMPDIR", dir);
    }
    match cmd.output() {
        Ok(o) => {
            if let Some(dir) = out.parent() {
                exec::remove_dsym(dir);
            }
            CompileOut {
                ok: o.status.success() && out.exists(),
                stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
            }
        }
        Err(e) => CompileOut {
            ok: false,
            stderr: e.to_string(),
        },
    }
}

pub fn run_tool(
    program: &Path,
    args: &[String],
    cwd: &Path,
    stdin: &[u8],
    timeout: Duration,
    env: &[(&str, &str)],
) -> Result<exec::Output, String> {
    exec::run(RunSpec {
        program,
        arg0: None,
        args,
        stdin,
        cwd,
        timeout,
        extra_env: env,
    })
}

pub fn spawn_ok(kind: &ExitKind) -> bool {
    matches!(kind, ExitKind::Code(0))
}
