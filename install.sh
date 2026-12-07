#!/bin/sh
# Install mol for the current user.
# From a clone of the repo this builds with cargo and does not use the network.
# Piped from curl, it downloads the latest release binary for this machine
# and the test-data archive. If no binary matches, it clones the repo and
# builds with cargo.
set -eu

REPO="https://github.com/kaanbtw/mol"
API="https://api.github.com/repos/kaanbtw/mol/releases/latest"

bindir="${HOME}/.local/bin"
datadir="${HOME}/.mol"

ensure_path() {
    path_line='export PATH="$HOME/.local/bin:$PATH"'
    for rc in "${HOME}/.bashrc" "${HOME}/.zshrc"; do
        if [ -f "$rc" ] && grep -q '\.local/bin' "$rc"; then
            continue
        fi
        touch "$rc"
        if ! grep -q '\.local/bin' "$rc"; then
            printf '\n# added by mol installer\n%s\n' "$path_line" >> "$rc"
        fi
    done
}

install_bin() {
    mkdir -p "$bindir" "$datadir"
    install -m 755 "$1" "$bindir/mol"
}

install_tree_data() {
    suite="$1"
    mkdir -p "$datadir/suite"
    rm -rf "$datadir/suite/mains" "$datadir/suite/expected" "$datadir/suite/blobs"
    cp -R "$suite/mains" "$suite/expected" "$datadir/suite/"
    if [ -d "$suite/blobs" ]; then
        cp -R "$suite/blobs" "$datadir/suite/"
    fi
}

finish() {
    ensure_path
    echo "installed ${bindir}/mol"
    echo "data directory: ${datadir}"
}

build_tree() {
    root=$1
    ( cd "$root" && cargo build --release )
    install_bin "$root/target/release/mol"
    if [ -d "$root/suite/mains" ]; then
        install_tree_data "$root/suite"
    fi
    finish
}

is_exec() {
    sig=$(od -An -N 4 -t x1 "$1" 2>/dev/null | tr -d ' \n' || true)
    case "$sig" in
        7f454c46|cafebabe|bebafeca|feedface|cefaedfe|feedfacf|cffaedfe) return 0 ;;
    esac
    return 1
}

asset_url() {
    # The release JSON is often one line, and the data archive is listed before
    # the binaries. Keep scanning every download URL, not just the first.
    printf '%s\n' "$1" | awk -v name="$2" '
        {
            rest = $0
            while (match(rest, /https:\/\/github.com\/kaanbtw\/mol\/releases\/download\/[^"]+/)) {
                url = substr(rest, RSTART, RLENGTH)
                n = split(url, p, "/")
                if (p[n] == name) {
                    print url
                    exit
                }
                rest = substr(rest, RSTART + RLENGTH)
            }
        }
    '
}

if [ -f "$0" ]; then
    root=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
    if [ -f "$root/Cargo.toml" ] && [ -f "$root/src/main.rs" ]; then
        build_tree "$root"
        exit 0
    fi
fi

os=$(uname -s)
arch=$(uname -m)
case "$os" in
    Linux) plat=linux ;;
    Darwin) plat=macos ;;
    *) plat=unknown ;;
esac
case "$arch" in
    x86_64|amd64) arch=x86_64 ;;
    arm64|aarch64) arch=aarch64 ;;
    *) arch=unknown ;;
esac
asset="mol-${plat}-${arch}"

try_release() {
    command -v curl >/dev/null 2>&1 || return 1
    [ "$plat" != unknown ] && [ "$arch" != unknown ] || return 1
    json=$(curl -fsSL --max-time 20 -H "Accept: application/vnd.github+json" -H "User-Agent: mol" "$API") || return 1
    url=$(asset_url "$json" "$asset")
    [ -n "$url" ] || return 1
    case "$url" in
        https://github.com/kaanbtw/mol/releases/download/*) ;;
        *) return 1 ;;
    esac
    tmp=$(mktemp "${TMPDIR:-/tmp}/mol-bin.XXXXXX")
    if ! curl -fsSL --max-time 120 -o "$tmp" "$url"; then
        rm -f "$tmp"
        return 1
    fi
    if ! is_exec "$tmp"; then
        rm -f "$tmp"
        return 1
    fi
    install_bin "$tmp"
    rm -f "$tmp"
    data_url=$(asset_url "$json" "mol-data.tar.gz")
    case "$data_url" in
        https://github.com/kaanbtw/mol/releases/download/*)
            tarball=$(mktemp "${TMPDIR:-/tmp}/mol-data.XXXXXX")
            if curl -fsSL --max-time 120 -o "$tarball" "$data_url" && tar -xzf "$tarball" -C "$datadir"; then
                rm -f "$tarball"
            else
                rm -f "$tarball"
                echo "installed the binary; the test-data archive could not be unpacked" >&2
            fi
            ;;
    esac
    finish
}

if try_release; then
    exit 0
fi

echo "No release binary for ${asset}. Building from source." >&2
command -v git >/dev/null 2>&1 || {
    echo "git is required to build from source." >&2
    exit 1
}
command -v cargo >/dev/null 2>&1 || {
    echo "cargo is required to build from source." >&2
    exit 1
}
src=$(mktemp -d "${TMPDIR:-/tmp}/mol-src.XXXXXX")
if ! git clone --depth 1 "${REPO}.git" "$src/mol"; then
    rm -rf "$src"
    echo "Could not clone ${REPO}." >&2
    exit 1
fi
build_tree "$src/mol"
rm -rf "$src"
