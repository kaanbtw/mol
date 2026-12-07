//! Release install for github.com/kaanbtw/mol.
//!
//! `mol update` downloads the latest release when it is newer than this binary
//! and replaces the executable by renaming a file in the same directory. That
//! leaves the running inode in place, which is what macOS and Linux allow.

use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use crate::util::{home_dir, is_object_file};

const API: &str = "https://api.github.com/repos/kaanbtw/mol/releases/latest";

const BOLD: &str = "\u{1b}[1m";
const RED: &str = "\u{1b}[31m";
const GREEN: &str = "\u{1b}[32m";
const YELLOW: &str = "\u{1b}[33m";
const CYAN: &str = "\u{1b}[36m";
const RESET: &str = "\u{1b}[0m";

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn target_asset() -> String {
    let plat = detect_platform();
    let mut parts = plat.label.split_whitespace();
    let os = parts.next().unwrap_or("unknown");
    let arch = parts.next().unwrap_or("unknown");
    format!("mol-{os}-{arch}")
}

struct Platform {
    label: String,
    supported: bool,
}

fn detect_platform() -> Platform {
    let os = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        std::env::consts::OS
    };
    let arch = std::env::consts::ARCH;
    let supported = matches!(os, "linux" | "macos") && matches!(arch, "x86_64" | "aarch64");
    Platform {
        label: format!("{os} {arch}"),
        supported,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ShellKind {
    Bash,
    Zsh,
    Other,
}

struct Opts {
    api: String,
    dest: PathBuf,
    data: PathBuf,
    current: String,
    home: PathBuf,
    shell: ShellKind,
    path_dirs: Vec<PathBuf>,
}

impl Opts {
    fn from_env() -> Self {
        let path_dirs = std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).collect())
            .unwrap_or_default();
        Self {
            api: std::env::var("MOL_RELEASE_API").unwrap_or_else(|_| API.to_string()),
            dest: install_dest(),
            data: crate::util::data_dir(),
            current: current().to_string(),
            home: home_dir(),
            shell: shell_from_env(),
            path_dirs,
        }
    }
}

fn shell_from_env() -> ShellKind {
    match std::env::var("SHELL") {
        Ok(s) if s == "zsh" || s.ends_with("/zsh") => ShellKind::Zsh,
        Ok(s) if s == "bash" || s.ends_with("/bash") => ShellKind::Bash,
        _ => ShellKind::Other,
    }
}

pub fn update() -> Result<(), String> {
    let mut ui = Ui::detect();
    install_release(&Opts::from_env(), &mut ui)
}

fn install_release(opts: &Opts, ui: &mut Ui) -> Result<(), String> {
    let plat = detect_platform();
    if !plat.supported {
        ui.open("");
        ui.step(Kind::Bad, "platform", &plat.label);
        return Err(format!(
            "unsupported platform: {}\nmol supports Linux and macOS (x86_64 and arm64).",
            plat.label
        ));
    }
    if which("curl").is_none() {
        ui.open("");
        ui.step(Kind::Ok, "platform", &plat.label);
        ui.step(Kind::Bad, "binary", "curl is not installed");
        return Err("curl is not installed".into());
    }
    if which("tar").is_none() {
        ui.open("");
        ui.step(Kind::Ok, "platform", &plat.label);
        ui.step(Kind::Bad, "data", "tar is not installed");
        return Err("tar is not installed".into());
    }

    ui.spin("release", "checking");
    let body = match curl_text(&opts.api) {
        Ok(body) => body,
        Err(e) => {
            ui.open("");
            ui.step(Kind::Bad, "release", "network error");
            return Err(e);
        }
    };
    ui.stop_spin();

    let Some(tag) = json_string(&body, "tag_name") else {
        ui.open("");
        ui.step(Kind::Bad, "release", "no version");
        return Err("the release list did not include a version".into());
    };
    let latest = tag.trim().trim_start_matches('v').to_string();
    if latest.is_empty() {
        ui.open("");
        ui.step(Kind::Bad, "release", "no version");
        return Err("the release list did not include a version".into());
    }

    let newer = version_cmp(&latest, &opts.current) == std::cmp::Ordering::Greater;
    let data_ok = opts.data.join("suite/mains").is_dir();
    if !newer && data_ok {
        ui.banner(&opts.current);
        ui.result("Already up to date.", "");
        return Ok(());
    }

    let show = if newer { &latest } else { &opts.current };
    ui.open(show);
    ui.step(Kind::Ok, "platform", &plat.label);

    let work = Work::new()?;
    let asset = target_asset();
    if newer {
        let url = match find_asset_url(&body, &asset) {
            Some(url) => url,
            None => {
                ui.step(Kind::Bad, "binary", "not in this release");
                return Err(format!("the release has no {asset} binary"));
            }
        };
        if !url_allowed(&url, &opts.api) {
            ui.step(Kind::Bad, "binary", "refused");
            return Err("refusing a release URL that is not hosted on github.com".into());
        }
        let bin = work.dir.join("bin");
        ui.spin("binary", "downloading");
        if let Err(e) = curl_file(&url, &bin) {
            ui.step(Kind::Bad, "binary", "network error");
            return Err(format!("could not download {asset} ({e})"));
        }
        ui.stop_spin();
        let bytes = std::fs::read(&bin).unwrap_or_default();
        if !is_object_file(&bytes) {
            ui.step(Kind::Bad, "binary", "not an executable");
            return Err("downloaded file is not an executable".into());
        }
        ui.step(Kind::Ok, "binary", &asset);
    }

    let data_url = match find_asset_url(&body, "mol-data.tar.gz") {
        Some(url) => url,
        None => {
            ui.step(Kind::Bad, "data", "not in this release");
            return Err("the release has no mol-data.tar.gz archive".into());
        }
    };
    if !url_allowed(&data_url, &opts.api) {
        ui.step(Kind::Bad, "data", "refused");
        return Err("refusing a release URL that is not hosted on github.com".into());
    }
    let archive = work.dir.join("data.tar.gz");
    ui.spin("data", "downloading");
    if let Err(e) = curl_file(&data_url, &archive) {
        ui.step(Kind::Bad, "data", "network error");
        return Err(format!("could not download mol-data.tar.gz ({e})"));
    }
    ui.stop_spin();
    let unpack = work.dir.join("unpack");
    std::fs::create_dir_all(&unpack).map_err(|e| e.to_string())?;
    if let Err(e) = unpack_archive(&archive, &unpack) {
        ui.step(Kind::Bad, "data", "could not unpack");
        return Err(e);
    }
    ui.step(Kind::Ok, "data", "refreshed");

    if newer {
        let bin = work.dir.join("bin");
        if let Err(e) = replace_executable(&bin, &opts.dest) {
            ui.step(Kind::Bad, "install", "could not replace the binary");
            return Err(e);
        }
    }
    if let Err(e) = install_suite(&unpack.join("suite"), &opts.data) {
        ui.step(Kind::Bad, "install", "could not install test data");
        return Err(e);
    }
    ui.step(Kind::Ok, "install", &opts.dest.display().to_string());
    finish_path(opts, ui)?;
    if newer {
        ui.result(
            &format!("Updated mol {} -> {latest}", opts.current),
            "Run: mol",
        );
    } else {
        ui.result(&format!("Installed mol {}", opts.current), "Run: mol");
    }
    Ok(())
}

fn finish_path(opts: &Opts, ui: &mut Ui) -> Result<(), String> {
    let user_bin = opts.dest == opts.home.join(".local/bin/mol");
    let (added_bash, added_zsh) = if user_bin {
        ensure_rc(&opts.home)?
    } else {
        (false, false)
    };
    let dir = opts.dest.parent().unwrap_or_else(|| Path::new("."));
    let on_path = opts.path_dirs.iter().any(|p| p == dir);
    if on_path {
        ui.step(Kind::Ok, "path", "on PATH");
        return Ok(());
    }
    ui.step(Kind::Warn, "path", "not on PATH");
    let note = if user_bin {
        path_note(opts.shell, added_bash, added_zsh)
    } else {
        format!(
            "{dir} is not on PATH. Run:\n\n  export PATH=\"{dir}:$PATH\"",
            dir = dir.display()
        )
    };
    ui.emit(&format!("\n{note}\n"));
    Ok(())
}

fn path_note(shell: ShellKind, added_bash: bool, added_zsh: bool) -> String {
    let line = "  export PATH=\"$HOME/.local/bin:$PATH\"";
    match shell {
        ShellKind::Zsh if added_zsh => {
            format!("Added to ~/.zshrc. Open a new terminal, or run:\n\n{line}")
        }
        ShellKind::Bash if added_bash => {
            format!("Added to ~/.bashrc. Open a new terminal, or run:\n\n{line}")
        }
        ShellKind::Zsh => {
            format!("~/.local/bin is not on PATH in this shell. Add this to ~/.zshrc:\n\n{line}")
        }
        ShellKind::Bash => {
            format!("~/.local/bin is not on PATH in this shell. Add this to ~/.bashrc:\n\n{line}")
        }
        ShellKind::Other if added_bash || added_zsh => {
            format!("Added to ~/.bashrc and ~/.zshrc. Open a new terminal, or run:\n\n{line}")
        }
        ShellKind::Other => {
            format!("~/.local/bin is not on PATH. Add this to ~/.bashrc or ~/.zshrc:\n\n{line}")
        }
    }
}

fn ensure_rc(home: &Path) -> Result<(bool, bool), String> {
    Ok((
        append_rc(&home.join(".bashrc"))?,
        append_rc(&home.join(".zshrc"))?,
    ))
}

fn append_rc(path: &Path) -> Result<bool, String> {
    let text = if path.is_file() {
        std::fs::read_to_string(path)
            .map_err(|e| format!("could not read {}: {e}", path.display()))?
    } else {
        String::new()
    };
    if text.contains(".local/bin") {
        return Ok(false);
    }
    let mut next = text;
    next.push_str("\n# added by mol installer\nexport PATH=\"$HOME/.local/bin:$PATH\"\n");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, next).map_err(|e| format!("could not update {}: {e}", path.display()))?;
    Ok(true)
}

fn install_dest() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if exe.ends_with("mol") {
            return exe;
        }
    }
    home_dir().join(".local/bin/mol")
}

struct Work {
    dir: PathBuf,
}

impl Work {
    fn new() -> Result<Self, String> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("mol-update-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("could not create a temp directory: {e}"))?;
        Ok(Self { dir })
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn curl_text(url: &str) -> Result<String, String> {
    let curl = which("curl").ok_or_else(|| "curl is not installed".to_string())?;
    let out = Command::new(curl)
        .args([
            "-fsSL",
            "--max-time",
            "20",
            "--connect-timeout",
            "15",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: mol",
            url,
        ])
        .output()
        .map_err(|e| format!("could not run curl ({e})"))?;
    if !out.status.success() || out.stdout.is_empty() {
        return Err("could not reach the release list (network error)".into());
    }
    String::from_utf8(out.stdout).map_err(|_| "the release list was not text".into())
}

fn curl_file(url: &str, dest: &Path) -> Result<(), String> {
    let curl = which("curl").ok_or_else(|| "curl is not installed".to_string())?;
    let out = Command::new(curl)
        .args([
            "-fsSL",
            "--max-time",
            "120",
            "--connect-timeout",
            "15",
            "-o",
        ])
        .arg(dest)
        .arg(url)
        .output()
        .map_err(|e| format!("could not run curl ({e})"))?;
    if !out.status.success() {
        let _ = std::fs::remove_file(dest);
        return Err("network error".into());
    }
    Ok(())
}

fn unpack_archive(archive: &Path, stage: &Path) -> Result<(), String> {
    let tar = which("tar").ok_or_else(|| "tar is not installed".to_string())?;
    let out = Command::new(tar)
        .args(["-xzf"])
        .arg(archive)
        .arg("-C")
        .arg(stage)
        .output()
        .map_err(|_| "tar is not installed".to_string())?;
    if !out.status.success() || !stage.join("suite/mains").is_dir() {
        return Err("could not unpack the test data".into());
    }
    Ok(())
}

fn install_suite(suite: &Path, data: &Path) -> Result<(), String> {
    if !suite.join("mains").is_dir() {
        return Err("could not unpack the test data".into());
    }
    std::fs::create_dir_all(data)
        .map_err(|e| format!("could not create {}: {e}", data.display()))?;
    let staged = data.join(format!("suite.new.{}", std::process::id()));
    let backup = data.join(format!("suite.old.{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staged);
    move_path(suite, &staged)?;
    let dest = data.join("suite");
    let had_old = dest.exists();
    if had_old {
        let _ = std::fs::remove_dir_all(&backup);
        move_path(&dest, &backup)?;
    }
    if let Err(e) = move_path(&staged, &dest) {
        if had_old {
            let _ = move_path(&backup, &dest);
        }
        return Err(e);
    }
    let _ = std::fs::remove_dir_all(&backup);
    Ok(())
}

fn move_path(from: &Path, to: &Path) -> Result<(), String> {
    match std::fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(e) if e.raw_os_error() == Some(18) => {
            if from.is_dir() {
                copy_dir(from, to).map_err(|err| err.to_string())?;
                std::fs::remove_dir_all(from).map_err(|err| err.to_string())?;
            } else {
                std::fs::copy(from, to).map_err(|err| err.to_string())?;
                std::fs::remove_file(from).map_err(|err| err.to_string())?;
            }
            Ok(())
        }
        Err(e) => Err(format!("could not install {}: {e}", to.display())),
    }
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for ent in std::fs::read_dir(from)? {
        let ent = ent?;
        let dest = to.join(ent.file_name());
        if ent.file_type()?.is_dir() {
            copy_dir(&ent.path(), &dest)?;
        } else {
            std::fs::copy(ent.path(), dest)?;
        }
    }
    Ok(())
}

/// Copy to the destination directory, then rename over the old file.
/// Renaming replaces a running executable without `ETXTBSY`.
fn replace_executable(from: &Path, dest: &Path) -> Result<(), String> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| format!("could not install {}", dest.display()))?;
    std::fs::create_dir_all(parent)
        .map_err(|e| format!("could not create {}: {e}", parent.display()))?;
    let tmp = parent.join(format!(".mol-new-{}", std::process::id()));
    std::fs::copy(from, &tmp).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("could not chmod {}: {e}", tmp.display()))?;
    }
    if let Err(e) = std::fs::rename(&tmp, dest) {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("could not install {}: {e}", dest.display()));
    }
    Ok(())
}

fn url_allowed(url: &str, api: &str) -> bool {
    if url
        .chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '\'')
    {
        return false;
    }
    if url.starts_with("https://github.com/kaanbtw/mol/releases/download/") {
        return true;
    }
    if api != API {
        if let Some(origin) = http_origin(api) {
            return url.starts_with(&format!("{origin}/"));
        }
    }
    false
}

fn http_origin(url: &str) -> Option<String> {
    let (scheme, rest) = if let Some(rest) = url.strip_prefix("https://") {
        ("https", rest)
    } else if let Some(rest) = url.strip_prefix("http://") {
        ("http", rest)
    } else {
        return None;
    };
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() {
        return None;
    }
    Some(format!("{scheme}://{host}"))
}

#[derive(Clone, Copy)]
enum Kind {
    Ok,
    Bad,
    Warn,
}

struct Spin {
    flag: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

struct Ui {
    color: bool,
    tty: bool,
    buf: Option<Vec<u8>>,
    spin: Option<Spin>,
}

impl Ui {
    fn detect() -> Self {
        let tty = io::stdout().is_terminal();
        Self {
            color: tty && color_allowed(),
            tty,
            buf: None,
            spin: None,
        }
    }

    fn open(&mut self, ver: &str) {
        self.banner(ver);
        self.emit("\n");
    }

    fn banner(&mut self, ver: &str) {
        self.emit(&banner_text(self.color, ver));
    }

    fn step(&mut self, kind: Kind, label: &str, detail: &str) {
        self.emit(&step_text(self.color, kind, label, detail));
    }

    fn result(&mut self, title: &str, sub: &str) {
        self.emit(&result_text(self.color, title, sub));
    }

    fn emit(&mut self, text: &str) {
        self.stop_spin();
        self.write_all(text.as_bytes());
    }

    fn write_all(&mut self, bytes: &[u8]) {
        if let Some(buf) = &mut self.buf {
            buf.extend_from_slice(bytes);
            return;
        }
        let mut out = io::stdout().lock();
        let _ = out.write_all(bytes);
        let _ = out.flush();
    }

    fn spin(&mut self, label: &str, detail: &str) {
        self.stop_spin();
        if !self.tty {
            return;
        }
        let flag = Arc::new(AtomicBool::new(false));
        let flag_thread = Arc::clone(&flag);
        let color = self.color;
        let label = label.to_string();
        let detail = detail.to_string();
        let handle = std::thread::spawn(move || spin_loop(flag_thread, color, label, detail));
        self.spin = Some(Spin {
            flag,
            handle: Some(handle),
        });
    }

    fn stop_spin(&mut self) {
        if let Some(mut spin) = self.spin.take() {
            spin.flag.store(true, Ordering::SeqCst);
            if let Some(handle) = spin.handle.take() {
                let _ = handle.join();
            }
        }
    }

    #[cfg(test)]
    fn text(&self) -> String {
        let bytes = self.buf.as_deref().unwrap_or(&[]);
        String::from_utf8_lossy(bytes).into_owned()
    }
}

impl Drop for Ui {
    fn drop(&mut self) {
        self.stop_spin();
    }
}

fn color_allowed() -> bool {
    match std::env::var("NO_COLOR") {
        Ok(value) => value.is_empty(),
        Err(_) => true,
    }
}

fn banner_text(color: bool, ver: &str) -> String {
    if ver.is_empty() {
        if color {
            format!("{BOLD}{CYAN}mol{RESET}\n")
        } else {
            "mol\n".into()
        }
    } else if color {
        format!("{BOLD}{CYAN}mol{RESET} {BOLD}{ver}{RESET}\n")
    } else {
        format!("mol {ver}\n")
    }
}

fn step_text(color: bool, kind: Kind, label: &str, detail: &str) -> String {
    let mark = if color {
        match kind {
            Kind::Ok => format!("{GREEN}✓{RESET} "),
            Kind::Bad => format!("{RED}✗{RESET} "),
            Kind::Warn => format!("{YELLOW}!{RESET} "),
        }
    } else {
        match kind {
            Kind::Ok => "ok".to_string(),
            Kind::Bad => "x ".to_string(),
            Kind::Warn => "! ".to_string(),
        }
    };
    format!("  {mark}  {label:<10}  {detail}\n")
}

fn result_text(color: bool, title: &str, sub: &str) -> String {
    if color {
        box_text(title, sub)
    } else if sub.is_empty() {
        format!("\n{title}\n")
    } else {
        format!("\n{title}\n{sub}\n")
    }
}

fn box_text(title: &str, sub: &str) -> String {
    let mut width = title.chars().count();
    if !sub.is_empty() {
        width = width.max(sub.chars().count());
    }
    width = width.max(24);
    let bar = "─".repeat(width + 2);
    let mut out = String::new();
    out.push('\n');
    out.push_str(&format!("  {CYAN}┌{bar}┐{RESET}\n"));
    out.push_str(&box_row(title, true, width));
    if !sub.is_empty() {
        out.push_str(&box_row(sub, false, width));
    }
    out.push_str(&format!("  {CYAN}└{bar}┘{RESET}\n"));
    out
}

fn box_row(text: &str, bold: bool, width: usize) -> String {
    let pad = " ".repeat(width - text.chars().count());
    if bold {
        format!("  {CYAN}│{RESET} {BOLD}{text}{RESET}{pad} {CYAN}│{RESET}\n")
    } else {
        format!("  {CYAN}│{RESET} {text}{pad} {CYAN}│{RESET}\n")
    }
}

fn spin_loop(flag: Arc<AtomicBool>, color: bool, label: String, detail: String) {
    let frames: &[char] = if color {
        &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏']
    } else {
        &['|', '/', '-', '\\']
    };
    let mut i = 0usize;
    let mut width = 0usize;
    while !flag.load(Ordering::SeqCst) {
        let frame = frames[i % frames.len()];
        i = i.wrapping_add(1);
        width = paint_spin(color, frame, &label, &detail);
        for _ in 0..8 {
            if flag.load(Ordering::SeqCst) {
                erase_spin(color, width);
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    erase_spin(color, width);
}

fn paint_spin(color: bool, frame: char, label: &str, detail: &str) -> usize {
    let visible = format!("  {frame}   {label:<10}  {detail}");
    let line = if color {
        format!("\r  {CYAN}{frame}{RESET}   {label:<10}  {detail}\u{1b}[K")
    } else {
        format!("\r  {frame}   {label:<10}  {detail:<48}")
    };
    stdout_raw(line.as_bytes());
    visible.chars().count()
}

fn erase_spin(color: bool, width: usize) {
    if color {
        stdout_raw(b"\r\x1b[K");
    } else {
        let mut buf = vec![b'\r'];
        buf.extend(std::iter::repeat(b' ').take(width.max(80)));
        buf.push(b'\r');
        stdout_raw(&buf);
    }
}

fn stdout_raw(bytes: &[u8]) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(bytes);
    let _ = out.flush();
}

fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

fn json_string(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{key}\"");
    let i = body.find(&pat)?;
    let rest = &body[i + pat.len()..];
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(n) = chars.next() {
                out.push(n);
            }
            continue;
        }
        if c == '"' {
            return Some(out);
        }
        out.push(c);
    }
    None
}

fn find_asset_url(body: &str, name: &str) -> Option<String> {
    let key = "\"browser_download_url\"";
    let mut rest = body;
    while let Some(i) = rest.find(key) {
        if let Some(url) = json_string(&rest[i..], "browser_download_url") {
            if asset_file_name(&url) == name {
                return Some(url);
            }
        }
        rest = &rest[i + key.len()..];
    }
    None
}

fn asset_file_name(url: &str) -> &str {
    let path = url.split('?').next().unwrap_or(url);
    path.rsplit('/').next().unwrap_or("")
}

fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    parse_ver(a).cmp(&parse_ver(b))
}

fn parse_ver(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect()
}

pub fn uninstall() -> Result<String, String> {
    let bin = home_dir().join(".local/bin/mol");
    let mut notes = Vec::new();
    if bin.exists() {
        std::fs::remove_file(&bin).map_err(|e| e.to_string())?;
        notes.push(format!("removed {}", bin.display()));
    }
    let data = crate::util::data_dir();
    if data.exists() && data.ends_with(".mol") {
        std::fs::remove_dir_all(&data).map_err(|e| e.to_string())?;
        notes.push(format!("removed {}", data.display()));
    }
    for name in [".bashrc", ".zshrc"] {
        let p = home_dir().join(name);
        if let Ok(text) = std::fs::read_to_string(&p) {
            let cleaned = strip_path_block(&text);
            if cleaned != text {
                std::fs::write(&p, cleaned).map_err(|e| e.to_string())?;
                notes.push(format!("updated {}", p.display()));
            }
        }
    }
    if notes.is_empty() {
        notes.push("nothing to remove".into());
    }
    Ok(notes.join("\n"))
}

pub fn strip_path_block(text: &str) -> String {
    let mut out = String::new();
    let mut skip = false;
    for line in text.lines() {
        if line == "# added by mol installer" {
            skip = true;
            continue;
        }
        if skip && line == "export PATH=\"$HOME/.local/bin:$PATH\"" {
            skip = false;
            continue;
        }
        skip = false;
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::{TcpListener, TcpStream};

    #[test]
    fn version_order() {
        assert_eq!(version_cmp("0.2.0", "0.1.0"), std::cmp::Ordering::Greater);
        assert_eq!(version_cmp("0.1.0", "0.1.0"), std::cmp::Ordering::Equal);
        assert_eq!(version_cmp("v0.1.0", "0.2.0"), std::cmp::Ordering::Less);
        assert_eq!(version_cmp("1.0.10", "1.0.9"), std::cmp::Ordering::Greater);
        assert_eq!(version_cmp("v1.0.3", "1.0.3"), std::cmp::Ordering::Equal);
    }

    #[test]
    fn strip_installer_line() {
        let s = "export A=1\n# added by mol installer\nexport PATH=\"$HOME/.local/bin:$PATH\"\nexport B=2\n";
        let c = strip_path_block(s);
        assert!(!c.contains("mol installer"));
        assert!(c.contains("export A=1"));
        assert!(c.contains("export B=2"));
    }

    #[test]
    fn asset_lookup_skips_the_data_archive() {
        let body = r#"{"tag_name":"v1.2.3","assets":[
            {"name":"mol-data.tar.gz","browser_download_url":"https://github.com/kaanbtw/mol/releases/download/v1.2.3/mol-data.tar.gz"},
            {"name":"mol-linux-x86_64","browser_download_url":"https://github.com/kaanbtw/mol/releases/download/v1.2.3/mol-linux-x86_64?extra=1"}
        ]}"#;
        assert_eq!(
            find_asset_url(body, "mol-linux-x86_64").as_deref(),
            Some(
                "https://github.com/kaanbtw/mol/releases/download/v1.2.3/mol-linux-x86_64?extra=1"
            )
        );
        assert!(url_allowed(
            "https://github.com/kaanbtw/mol/releases/download/v1.2.3/mol-linux-x86_64",
            API
        ));
        assert!(!url_allowed("https://evil.example/mol-linux-x86_64", API));
        assert!(url_allowed(
            "http://127.0.0.1:9/mol-linux-x86_64",
            "http://127.0.0.1:9/latest"
        ));
    }

    #[test]
    fn plain_step_matches_the_installer_columns() {
        let line = step_text(false, Kind::Ok, "platform", "linux x86_64");
        assert_eq!(line, "  ok  platform    linux x86_64\n");
        let bad = step_text(false, Kind::Bad, "binary", "network error");
        assert_eq!(bad, "  x   binary      network error\n");
        let warn = step_text(false, Kind::Warn, "path", "not on PATH");
        assert_eq!(warn, "  !   path        not on PATH\n");
        assert!(!line.contains('\u{1b}'));
        let colored = step_text(true, Kind::Ok, "platform", "linux x86_64");
        assert!(colored.contains('✓'));
        assert!(colored.contains('\u{1b}'));
    }

    #[test]
    fn append_rc_is_removed_by_uninstall_strip() {
        let dir = temp_dir("rc");
        let bash = dir.join(".bashrc");
        std::fs::write(&bash, "export A=1\n").unwrap();
        assert!(append_rc(&bash).unwrap());
        assert!(!append_rc(&bash).unwrap());
        let text = std::fs::read_to_string(&bash).unwrap();
        assert!(text.contains("# added by mol installer"));
        let cleaned = strip_path_block(&text);
        assert!(cleaned.contains("export A=1"));
        assert!(!cleaned.contains("mol installer"));
        assert!(!cleaned.contains(".local/bin"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replace_running_binary_keeps_the_process() {
        let dir = temp_dir("replace");
        let sleep_src = first_file(&["/bin/sleep", "/usr/bin/sleep"]);
        let true_src = first_file(&["/bin/true", "/usr/bin/true"]);
        let dest = dir.join("mol");
        std::fs::copy(&sleep_src, &dest).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let mut child = Command::new(&dest).arg("30").spawn().unwrap();
        replace_executable(&true_src, &dest).unwrap();
        assert!(
            child.try_wait().unwrap().is_none(),
            "running binary was killed"
        );
        child.kill().unwrap();
        let _ = child.wait();
        assert_eq!(
            std::fs::read(&dest).unwrap(),
            std::fs::read(&true_src).unwrap()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_says_when_the_release_is_already_installed() {
        let plat = detect_platform();
        if !plat.supported {
            return;
        }
        let home = temp_dir("already");
        std::fs::create_dir_all(home.join(".mol/suite/mains")).unwrap();
        let base = serve(vec![(
            "/latest".into(),
            br#"{"tag_name":"v1.0.3"}"#.to_vec(),
        )]);
        let opts = opts(&home, &base, "1.0.3", ShellKind::Bash, false);
        let mut ui = buffer_ui(false);
        install_release(&opts, &mut ui).unwrap();
        assert_eq!(ui.text(), "mol 1.0.3\n\nAlready up to date.\n");
        assert!(!ui.text().contains('\u{1b}'));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn update_replaces_binary_and_data_with_step_output() {
        let plat = detect_platform();
        if !plat.supported {
            return;
        }
        let home = temp_dir("upgrade");
        let asset = target_asset();
        let bin = object_bytes();
        let data = sample_tar(&home);
        let base = serve(vec![
            (
                "/latest".into(),
                format!(
                    r#"{{"tag_name":"v9.9.9","assets":[{{"browser_download_url":"PLACE/mol-data.tar.gz"}},{{"browser_download_url":"PLACE/{asset}"}}]}}"#
                )
                .into_bytes(),
            ),
            (format!("/{asset}"), bin.clone()),
            ("/mol-data.tar.gz".into(), data),
        ]);
        let opts = opts(&home, &base, "1.0.0", ShellKind::Bash, false);
        let mut ui = buffer_ui(false);
        install_release(&opts, &mut ui).unwrap();
        let dest = home.join(".local/bin/mol");
        let text = ui.text();
        let expected = format!(
            "\
mol 9.9.9

  ok  platform    {label}
  ok  binary      {asset}
  ok  data        refreshed
  ok  install     {dest}
  !   path        not on PATH

Added to ~/.bashrc. Open a new terminal, or run:

  export PATH=\"$HOME/.local/bin:$PATH\"

Updated mol 1.0.0 -> 9.9.9
Run: mol
",
            label = plat.label,
            dest = dest.display()
        );
        assert_eq!(text, expected);
        assert_eq!(std::fs::read(&dest).unwrap(), bin);
        assert_eq!(
            std::fs::read(home.join(".mol/suite/mains/marker")).unwrap(),
            b"ok"
        );
        let rc = std::fs::read_to_string(home.join(".bashrc")).unwrap();
        assert!(rc.contains("# added by mol installer"));
        assert!(strip_path_block(&rc).trim().is_empty());

        let mut again = buffer_ui(true);
        let mut opts_same = opts;
        opts_same.current = "9.9.9".into();
        // The installed test double is not the release version. The check uses
        // opts.current, which mol update sets from its own binary.
        std::fs::create_dir_all(home.join(".mol/suite/mains")).unwrap();
        install_release(&opts_same, &mut again).unwrap();
        assert!(again.text().contains("Already up to date."));
        assert!(again.text().contains('\u{1b}'));
        assert!(again.text().contains('┌'));
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn missing_data_is_refreshed_without_replacing_the_binary() {
        let plat = detect_platform();
        if !plat.supported {
            return;
        }
        let home = temp_dir("data-only");
        let dest = home.join(".local/bin/mol");
        std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
        std::fs::write(&dest, b"kept").unwrap();
        let data = sample_tar(&home);
        let base = serve(vec![
            (
                "/latest".into(),
                br#"{"tag_name":"v1.0.3","assets":[{"browser_download_url":"PLACE/mol-data.tar.gz"}]}"#
                    .to_vec(),
            ),
            ("/mol-data.tar.gz".into(), data),
        ]);
        let mut opts = opts(&home, &base, "1.0.3", ShellKind::Zsh, true);
        opts.path_dirs = vec![dest.parent().unwrap().to_path_buf()];
        let mut ui = buffer_ui(false);
        install_release(&opts, &mut ui).unwrap();
        let text = ui.text();
        assert!(text.starts_with("mol 1.0.3\n"));
        assert!(text.contains("  ok  data        refreshed\n"), "{text}");
        assert!(!text.contains("binary"), "{text}");
        assert!(text.contains("Installed mol 1.0.3\nRun: mol\n"), "{text}");
        assert!(text.contains("  ok  path        on PATH\n"), "{text}");
        assert_eq!(std::fs::read(&dest).unwrap(), b"kept");
        assert_eq!(
            std::fs::read(home.join(".mol/suite/mains/marker")).unwrap(),
            b"ok"
        );
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn network_and_bad_download_errors_are_explicit() {
        let plat = detect_platform();
        if !plat.supported {
            return;
        }
        let home = temp_dir("net");
        let mut opts = opts(&home, "http://127.0.0.1:1", "1.0.0", ShellKind::Bash, false);
        let mut ui = buffer_ui(false);
        let err = install_release(&opts, &mut ui).unwrap_err();
        assert!(err.contains("network error"), "{err}");
        assert!(
            ui.text().contains("  x   release     network error\n"),
            "{}",
            ui.text()
        );
        assert!(!ui.text().contains('\u{1b}'));

        let asset = target_asset();
        let base = serve(vec![
            (
                "/latest".into(),
                format!(
                    r#"{{"tag_name":"v3.0.0","assets":[{{"browser_download_url":"https://evil.example/{asset}"}}]}}"#
                )
                .into_bytes(),
            ),
        ]);
        opts.api = format!("{base}/latest");
        let mut ui = buffer_ui(false);
        let err = install_release(&opts, &mut ui).unwrap_err();
        assert!(err.contains("not hosted on github.com"), "{err}");

        let base = serve(vec![
            (
                "/latest".into(),
                format!(
                    r#"{{"tag_name":"v3.0.0","assets":[{{"browser_download_url":"PLACE/{asset}"}}]}}"#
                )
                .into_bytes(),
            ),
            (format!("/{asset}"), b"not a binary".to_vec()),
        ]);
        opts.api = format!("{base}/latest");
        let mut ui = buffer_ui(false);
        let err = install_release(&opts, &mut ui).unwrap_err();
        assert_eq!(err, "downloaded file is not an executable");
        assert!(!home.join(".local/bin/mol").exists());
        let _ = std::fs::remove_dir_all(&home);
    }

    fn buffer_ui(color: bool) -> Ui {
        Ui {
            color,
            tty: false,
            buf: Some(Vec::new()),
            spin: None,
        }
    }

    fn opts(home: &Path, base: &str, current: &str, shell: ShellKind, _on_path: bool) -> Opts {
        Opts {
            api: format!("{base}/latest"),
            dest: home.join(".local/bin/mol"),
            data: home.join(".mol"),
            current: current.to_string(),
            home: home.to_path_buf(),
            shell,
            path_dirs: Vec::new(),
        }
    }

    fn object_bytes() -> Vec<u8> {
        for path in ["/bin/true", "/usr/bin/true"] {
            if let Ok(bytes) = std::fs::read(path) {
                if is_object_file(&bytes) {
                    return bytes;
                }
            }
        }
        panic!("expected an ELF or Mach-O true binary");
    }

    fn first_file(paths: &[&str]) -> PathBuf {
        paths
            .iter()
            .map(PathBuf::from)
            .find(|p| p.is_file())
            .unwrap_or_else(|| panic!("missing {paths:?}"))
    }

    fn sample_tar(home: &Path) -> Vec<u8> {
        let stage = home.join("tar-stage");
        std::fs::create_dir_all(stage.join("suite/mains")).unwrap();
        std::fs::write(stage.join("suite/mains/marker"), b"ok").unwrap();
        let archive = home.join("sample.tar.gz");
        let status = Command::new("tar")
            .args(["-czf"])
            .arg(&archive)
            .arg("-C")
            .arg(&stage)
            .arg("suite")
            .status()
            .unwrap();
        assert!(status.success());
        std::fs::read(&archive).unwrap()
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "mol-upd-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Routes are path -> body. A body is rewritten so the token PLACE becomes
    /// the server origin. Hits are recorded for tests that care.
    fn serve(routes: Vec<(String, Vec<u8>)>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let origin = format!("http://127.0.0.1:{port}");
        let routes: Vec<(String, Vec<u8>)> = routes
            .into_iter()
            .map(|(path, body)| {
                let text = String::from_utf8_lossy(&body);
                if text.contains("PLACE") {
                    (path, text.replace("PLACE", &origin).into_bytes())
                } else {
                    (path, body)
                }
            })
            .collect();
        std::thread::spawn(move || {
            for _ in 0..32 {
                let Ok((mut sock, _)) = listener.accept() else {
                    break;
                };
                let req = read_http(&mut sock);
                let path = req.split_whitespace().nth(1).unwrap_or("/");
                let path = path.split('?').next().unwrap_or(path);
                if let Some((_, body)) = routes.iter().find(|(p, _)| p == path) {
                    write_http(&mut sock, 200, body);
                } else {
                    write_http(&mut sock, 404, b"");
                }
            }
        });
        origin
    }

    fn read_http(sock: &mut TcpStream) -> String {
        sock.set_read_timeout(Some(Duration::from_secs(2))).ok();
        let mut buf = Vec::new();
        let mut tmp = [0u8; 1024];
        while !buf.windows(4).any(|w| w == b"\r\n\r\n") && buf.len() < 8192 {
            match sock.read(&mut tmp) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
            }
        }
        String::from_utf8_lossy(&buf).into_owned()
    }

    fn write_http(sock: &mut TcpStream, status: u16, body: &[u8]) {
        let reason = if status == 200 { "OK" } else { "Not Found" };
        let header = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = sock.write_all(header.as_bytes());
        let _ = sock.write_all(body);
    }
}
