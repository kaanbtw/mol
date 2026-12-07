//! Release check against github.com/kaanbtw/mol.
//! The repo may be private and have no published binaries. Any network or API
//! failure prints a source-install hint and returns success.

use std::path::PathBuf;
use std::process::Command;

use crate::util::{home_dir, is_object_file};

const API: &str = "https://api.github.com/repos/kaanbtw/mol/releases/latest";

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn target_asset() -> String {
    let os = if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    };
    let arch = if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "unknown"
    };
    format!("mol-{os}-{arch}")
}

pub fn update() -> Result<String, String> {
    let curl = which("curl").ok_or_else(|| {
        "curl is not installed. Rebuild from the source clone:\n  cargo build --release && ./install.sh".to_string()
    })?;
    let out = Command::new(curl)
        .args([
            "-fsSL",
            "--max-time",
            "15",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            "User-Agent: mol",
            API,
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Ok(format!(
            "No release is reachable for kaanbtw/mol ({}).\nRebuild from the source clone:\n  cargo build --release && ./install.sh",
            out.status
        ));
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let Some(tag) = json_string(&body, "tag_name") else {
        return Ok("The release list did not include a version. Rebuild from source.".into());
    };
    let latest = tag.trim().trim_start_matches('v').to_string();
    if version_cmp(&latest, current()) != std::cmp::Ordering::Greater {
        return Ok(format!(
            "mol {tag} is already the newest release (installed {}).",
            current()
        ));
    }
    let asset = target_asset();
    let url = find_asset_url(&body, &asset);
    let Some(url) = url else {
        return Ok(format!(
            "Release {tag} is newer than {} but has no `{asset}` binary.\nRebuild from the source clone:\n  cargo build --release && ./install.sh",
            current()
        ));
    };
    if !url.starts_with("https://github.com/") && !url.starts_with("https://api.github.com/") {
        return Ok("Refusing a release URL that is not on github.com. Rebuild from source.".into());
    }
    let tmp = std::env::temp_dir().join(format!("mol-update-{}-{}", std::process::id(), asset));
    let dl = Command::new(which("curl").unwrap())
        .args(["-fsSL", "--max-time", "60", "-o"])
        .arg(&tmp)
        .arg(&url)
        .status();
    if !matches!(dl, Ok(s) if s.success()) {
        let _ = std::fs::remove_file(&tmp);
        return Ok(format!(
            "Release {tag} could not be downloaded. Rebuild from source."
        ));
    }
    let bytes = std::fs::read(&tmp).unwrap_or_default();
    if !is_object_file(&bytes) && !bytes.starts_with(b"#!") {
        let _ = std::fs::remove_file(&tmp);
        return Ok("Downloaded file is not an executable. Rebuild from source.".into());
    }
    let dest = install_dest();
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::copy(&tmp, &dest).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&tmp);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755));
    }
    Ok(format!("Updated {} to {tag}.", dest.display()))
}

fn install_dest() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if exe.ends_with("mol") {
            return exe;
        }
    }
    home_dir().join(".local/bin/mol")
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
    // Look for the asset name, then the nearest browser_download_url after it
    // within a short window, or a browser_download_url that contains the name.
    let mut search = body;
    while let Some(url) = json_string_after_key(search, "browser_download_url") {
        if url.ends_with(&format!("/{name}"))
            || url.contains(&format!("/{name}?"))
            || url.ends_with(&format!("/{name}.tar.gz"))
        {
            return Some(url.clone());
        }
        if let Some(pos) = search.find("browser_download_url") {
            search = &search[pos + 1..];
        } else {
            break;
        }
        let _ = url;
    }
    None
}

fn json_string_after_key(body: &str, key: &str) -> Option<String> {
    json_string(body, key)
}

fn version_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let pa = parse_ver(a);
    let pb = parse_ver(b);
    pa.cmp(&pb)
}

fn parse_ver(s: &str) -> Vec<u64> {
    s.split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .filter_map(|p| p.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_order() {
        assert_eq!(version_cmp("0.2.0", "0.1.0"), std::cmp::Ordering::Greater);
        assert_eq!(version_cmp("0.1.0", "0.1.0"), std::cmp::Ordering::Equal);
        assert_eq!(version_cmp("v0.1.0", "0.2.0"), std::cmp::Ordering::Less);
    }

    #[test]
    fn strip_installer_line() {
        let s = "export A=1\n# added by mol installer\nexport PATH=\"$HOME/.local/bin:$PATH\"\nexport B=2\n";
        let c = strip_path_block(s);
        assert!(!c.contains("mol installer"));
        assert!(c.contains("export A=1"));
        assert!(c.contains("export B=2"));
    }
}
