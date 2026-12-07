//! The install script, exercised the way `curl | sh` runs it: not from a
//! checkout, so it takes the release path. A local server stands in for GitHub.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[test]
fn release_install_clean_then_update_then_current() {
    let plat = platform();
    let asset = asset_name(&plat);
    let home = temp("home");
    let bin = version_bin(&home, "1.0.3");
    let data = sample_tar(&home);
    let hits = home.join("hits");
    let origin = serve(
        &hits,
        vec![
            (
                "/latest".into(),
                format!(
                    r#"{{"tag_name":"v1.0.3","assets":[{{"name":"mol-data.tar.gz","browser_download_url":"PLACE/mol-data.tar.gz"}},{{"name":"{asset}","browser_download_url":"PLACE/{asset}"}}]}}"#
                )
                .into_bytes(),
            ),
            ("/mol-data.tar.gz".into(), data),
            (format!("/{asset}"), bin.clone()),
        ],
    );

    let script = copy_script(&home);
    let first = run(&script, &home, Some(&origin));
    assert!(first.status.success(), "stderr {}", first.stderr);
    assert!(
        !first.stdout.contains('\u{1b}'),
        "plain stdout:\n{}",
        first.stdout
    );
    assert!(!first.stdout.contains('\r'), "{}", first.stdout);
    let dest = home.join(".local/bin/mol");
    let expected = format!(
        "\
mol 1.0.3

  ok  platform    {plat}
  ok  binary      {asset}
  ok  data        refreshed
  ok  install     {dest}
  !   path        not on PATH

Added to ~/.bashrc. Open a new terminal, or run:

  export PATH=\"$HOME/.local/bin:$PATH\"

Installed mol 1.0.3
Run: mol
",
        dest = dest.display()
    );
    assert_eq!(first.stdout, expected);
    assert_eq!(fs::read(&dest).unwrap(), bin);
    assert_eq!(
        fs::read(home.join(".mol/suite/mains/marker")).unwrap(),
        b"ok"
    );
    let bashrc = fs::read_to_string(home.join(".bashrc")).unwrap();
    let zshrc = fs::read_to_string(home.join(".zshrc")).unwrap();
    assert!(bashrc.contains("export PATH=\"$HOME/.local/bin:$PATH\""));
    assert!(zshrc.contains("# added by mol installer"));

    fs::write(&dest, "#!/bin/sh\nprintf '%s\\n' 'mol 1.0.0'\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dest, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let updated = run(&script, &home, Some(&origin));
    assert!(updated.status.success(), "{}", updated.stderr);
    assert!(
        updated
            .stdout
            .contains("Updated mol 1.0.0 -> 1.0.3\nRun: mol\n"),
        "{}",
        updated.stdout
    );
    assert!(updated
        .stdout
        .contains(&format!("  ok  binary      {asset}\n")));
    assert_eq!(fs::read(&dest).unwrap(), bin);

    let again = run(&script, &home, Some(&origin));
    assert!(again.status.success(), "{}", again.stderr);
    assert_eq!(again.stdout, "mol 1.0.3\n\nAlready up to date.\n");
    let hit_log = fs::read_to_string(&hits).unwrap_or_default();
    assert_eq!(
        hit_log.matches(&format!("/{asset}")).count(),
        2,
        "{hit_log}"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn installer_errors_are_explicit() {
    let home = temp("err");
    let script = copy_script(&home);

    let net = run_with(&script, &home, Some("http://127.0.0.1:1"), None);
    assert!(!net.status.success());
    assert!(
        net.stderr
            .contains("could not reach the release list (network error)"),
        "{}",
        net.stderr
    );
    assert!(
        net.stdout.contains("  x   release     network error\n"),
        "{}",
        net.stdout
    );

    let fake = home.join("fakebin");
    fs::create_dir_all(&fake).unwrap();
    fs::write(
        fake.join("uname"),
        "#!/bin/sh\ncase \"$1\" in -s) echo MolOS;; -m) echo x86_64;; esac\n",
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(fake.join("uname"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let path = format!(
        "{}:{}",
        fake.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let bad_os = run_with(&script, &home, None, Some(path));
    assert!(!bad_os.status.success());
    assert!(
        bad_os.stderr.contains("unsupported platform: MolOS x86_64"),
        "{}",
        bad_os.stderr
    );
    assert!(
        bad_os.stderr.contains("Linux and macOS"),
        "{}",
        bad_os.stderr
    );

    let no_curl = tools_except(&home, &["curl"]);
    let missing_curl = run_with(&script, &home, None, Some(no_curl.display().to_string()));
    assert!(!missing_curl.status.success());
    assert!(
        missing_curl.stderr.contains("curl is not installed"),
        "{}",
        missing_curl.stderr
    );

    let no_tar = tools_except(&home, &["tar"]);
    let missing_tar = run_with(&script, &home, None, Some(no_tar.display().to_string()));
    assert!(!missing_tar.status.success());
    assert!(
        missing_tar.stderr.contains("tar is not installed"),
        "{}",
        missing_tar.stderr
    );

    let plat = platform();
    let asset = asset_name(&plat);
    let hits = home.join("bad-hits");
    let origin = serve(
        &hits,
        vec![
            (
                "/latest".into(),
                format!(
                    r#"{{"tag_name":"v2.0.0","assets":[{{"browser_download_url":"PLACE/{asset}"}}]}}"#
                )
                .into_bytes(),
            ),
            (format!("/{asset}"), b"#!/bin/sh\necho no\n".to_vec()),
        ],
    );
    let bad_bin = run(&script, &home, Some(&origin));
    assert!(!bad_bin.status.success());
    assert!(
        bad_bin
            .stderr
            .contains("downloaded file is not an executable"),
        "{}",
        bad_bin.stderr
    );
    assert!(!home.join(".local/bin/mol").exists());
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn tty_spinner_is_erased_and_color_respects_no_color() {
    let py = Command::new("python3").arg("-V").output();
    if py.map(|o| o.status.success()).unwrap_or(false) {
        let plat = platform();
        let asset = asset_name(&plat);
        let home = temp("tty");
        let bin = version_bin(&home, "4.0.0");
        let data = sample_tar(&home);
        let hits = home.join("hits");
        let origin = serve(
            &hits,
            vec![
                (
                    "/latest".into(),
                    format!(
                        r#"{{"tag_name":"v4.0.0","assets":[{{"browser_download_url":"PLACE/mol-data.tar.gz"}},{{"browser_download_url":"PLACE/{asset}"}}]}}"#
                    )
                    .into_bytes(),
                ),
                ("/mol-data.tar.gz".into(), data),
                (format!("/{asset}"), bin),
            ],
        );
        let script = copy_script(&home);
        let color = pty_run(&home, &script, &origin, false);
        assert!(color.contains('\u{1b}'), "expected color, got {color:?}");
        assert!(
            color.contains('✓') || color.contains('|') || color.contains('/'),
            "{color}"
        );
        assert!(color.contains("Installed mol 4.0.0"), "{color}");
        let plain = pty_run(&home, &script, &origin, true);
        assert!(!plain.contains('\u{1b}'), "{plain}");
        assert!(plain.contains("Already up to date."), "{plain}");
        let _ = fs::remove_dir_all(&home);
    }
}

struct Ran {
    status: std::process::ExitStatus,
    stdout: String,
    stderr: String,
}

fn run(script: &Path, home: &Path, origin: Option<&str>) -> Ran {
    run_with(script, home, origin, None)
}

fn run_with(script: &Path, home: &Path, origin: Option<&str>, path: Option<String>) -> Ran {
    let mut cmd = Command::new("/bin/sh");
    cmd.arg(script)
        .current_dir(home)
        .env("HOME", home)
        .env("SHELL", "/bin/bash")
        .env("NO_COLOR", "1")
        .env_remove("MOL_RELEASE_API");
    if let Some(path) = path {
        cmd.env("PATH", path);
    }
    if let Some(origin) = origin {
        cmd.env("MOL_RELEASE_API", format!("{origin}/latest"));
    }
    let out = cmd.output().unwrap();
    Ran {
        status: out.status,
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn copy_script(home: &Path) -> PathBuf {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("install.sh");
    let dest = home.join("install.sh");
    fs::copy(&src, &dest).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dest, fs::Permissions::from_mode(0o755)).unwrap();
    }
    dest
}

fn platform() -> String {
    let os = text(Command::new("uname").arg("-s").output().unwrap().stdout);
    let arch = text(Command::new("uname").arg("-m").output().unwrap().stdout);
    let os = match os.as_str() {
        "Linux" => "linux",
        "Darwin" => "macos",
        other => other,
    };
    let arch = match arch.as_str() {
        "x86_64" | "amd64" => "x86_64",
        "arm64" | "aarch64" => "aarch64",
        other => other,
    };
    format!("{os} {arch}")
}

fn asset_name(plat: &str) -> String {
    let mut parts = plat.split_whitespace();
    format!(
        "mol-{}-{}",
        parts.next().unwrap_or("unknown"),
        parts.next().unwrap_or("unknown")
    )
}

fn version_bin(home: &Path, ver: &str) -> Vec<u8> {
    let src = home.join("ver.c");
    fs::write(
        &src,
        format!("#include <stdio.h>\nint main(void) {{ printf(\"mol {ver}\\n\"); return 0; }}\n"),
    )
    .unwrap();
    let out = home.join("verbin");
    let status = Command::new("cc")
        .arg("-o")
        .arg(&out)
        .arg(&src)
        .status()
        .unwrap();
    assert!(status.success(), "cc failed");
    fs::read(out).unwrap()
}

fn sample_tar(home: &Path) -> Vec<u8> {
    let stage = home.join("stage");
    fs::create_dir_all(stage.join("suite/mains")).unwrap();
    fs::write(stage.join("suite/mains/marker"), b"ok").unwrap();
    let archive = home.join("data.tar.gz");
    let status = Command::new("tar")
        .args(["-czf"])
        .arg(&archive)
        .arg("-C")
        .arg(&stage)
        .arg("suite")
        .status()
        .unwrap();
    assert!(status.success());
    fs::read(archive).unwrap()
}

fn tools_except(home: &Path, skip: &[&str]) -> PathBuf {
    let dir = home.join(format!("path-{}", skip.join("-")));
    fs::create_dir_all(&dir).unwrap();
    for name in [
        "uname", "curl", "tar", "awk", "od", "mktemp", "grep", "sed", "touch", "cat",
    ] {
        if skip.contains(&name) {
            continue;
        }
        if let Ok(src) = which(name) {
            let _ = std::os::unix::fs::symlink(&src, dir.join(name));
        }
    }
    dir
}

fn which(name: &str) -> Result<PathBuf, ()> {
    let path = std::env::var_os("PATH").ok_or(())?;
    for dir in std::env::split_paths(&path) {
        let p = dir.join(name);
        if p.is_file() {
            return Ok(p);
        }
    }
    Err(())
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).trim().to_string()
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mol-inst-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn serve(hits: &Path, routes: Vec<(String, Vec<u8>)>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let origin = format!("http://127.0.0.1:{port}");
    let routes: Vec<(String, Vec<u8>)> = routes
        .into_iter()
        .map(|(path, body)| {
            let text = String::from_utf8_lossy(&body);
            let body = if text.contains("PLACE") {
                text.replace("PLACE", &origin).into_bytes()
            } else {
                body
            };
            (path, body)
        })
        .collect();
    let hit_path = hits.to_path_buf();
    std::thread::spawn(move || {
        for _ in 0..64 {
            let Ok((mut sock, _)) = listener.accept() else {
                break;
            };
            let req = read_http(&mut sock);
            let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
            let path = path.split('?').next().unwrap_or("/").to_string();
            let mut log = fs::read_to_string(&hit_path).unwrap_or_default();
            log.push_str(&path);
            log.push('\n');
            let _ = fs::write(&hit_path, log);
            if let Some((_, body)) = routes.iter().find(|(p, _)| p == &path) {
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

fn pty_run(home: &Path, script: &Path, origin: &str, no_color: bool) -> String {
    let flag = if no_color { "1" } else { "" };
    let code = format!(
        r#"
import os, pty, select
env = os.environ.copy()
env["HOME"] = {home:?}
env["SHELL"] = "/bin/zsh"
env["MOL_RELEASE_API"] = {api:?}
env["PATH"] = os.environ.get("PATH", "")
if {flag:?}:
    env["NO_COLOR"] = {flag:?}
else:
    env.pop("NO_COLOR", None)
pid, fd = pty.fork()
if pid == 0:
    os.execvpe("/bin/sh", ["/bin/sh", {script:?}], env)
chunks = []
while True:
    r, _, _ = select.select([fd], [], [], 5)
    if not r:
        break
    try:
        data = os.read(fd, 4096)
    except OSError:
        break
    if not data:
        break
    chunks.append(data)
os.waitpid(pid, 0)
print(b"".join(chunks).decode("utf-8", "replace"), end="")
"#,
        home = home,
        api = format!("{origin}/latest"),
        script = script,
        flag = flag,
    );
    let out = Command::new("python3")
        .arg("-c")
        .arg(code)
        .current_dir(home)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}
