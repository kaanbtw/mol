#!/bin/sh
# Install mol for the current user.
# From a clone, this builds with cargo and does not use the network.
# Piped from curl, it downloads the latest release binary and test data.
# MOL_RELEASE_API overrides the GitHub latest-release URL (tests and mirrors).
set -eu

default_api="https://api.github.com/repos/kaanbtw/mol/releases/latest"
API="${MOL_RELEASE_API:-$default_api}"
REPO="https://github.com/kaanbtw/mol"

if [ -z "${HOME:-}" ]; then
    printf 'mol: HOME is not set\n' >&2
    exit 1
fi

bindir="${HOME}/.local/bin"
datadir="${HOME}/.mol"
path_line='export PATH="$HOME/.local/bin:$PATH"'

SPIN_PID=
stage_bin=
stage_suite=
work=
tty=0
color=0
B=
R=
G=
Y=
C=
Z=
added_bash=0
added_zsh=0
on_path=0
os_name=
arch_name=
json=

if [ -t 1 ]; then
    tty=1
fi
if [ "$tty" -eq 1 ] && [ -z "${NO_COLOR-}" ]; then
    color=1
    B=$(printf '\033[1m')
    R=$(printf '\033[31m')
    G=$(printf '\033[32m')
    Y=$(printf '\033[33m')
    C=$(printf '\033[36m')
    Z=$(printf '\033[0m')
fi

stop_spin() {
    if [ -z "$SPIN_PID" ]; then
        return 0
    fi
    kill "$SPIN_PID" 2>/dev/null || true
    wait "$SPIN_PID" 2>/dev/null || true
    SPIN_PID=
    if [ "$tty" -eq 1 ]; then
        if [ "$color" -eq 1 ]; then
            printf '\r\033[K'
        else
            printf '\r%80s\r' ' '
        fi
    fi
}

cleanup() {
    stop_spin
    if [ -n "$stage_bin" ]; then
        rm -f "$stage_bin"
        stage_bin=
    fi
    if [ -n "$stage_suite" ] && [ -d "$stage_suite" ]; then
        rm -rf "$stage_suite"
        stage_suite=
    fi
    if [ -n "$work" ] && [ -d "$work" ]; then
        rm -rf "$work"
        work=
    fi
}

trap cleanup EXIT

die() {
    printf 'mol: %s\n' "$1" >&2
    exit 1
}

start_spin() {
    label=$1
    detail=$2
    if [ "$tty" -ne 1 ]; then
        return 0
    fi
    stop_spin
    (
        i=0
        while :; do
            case $((i % 4)) in
                0) ch='|' ;;
                1) ch='/' ;;
                2) ch='-' ;;
                3) ch='\' ;;
            esac
            i=$((i + 1))
            if [ "$color" -eq 1 ]; then
                printf '\r  %s%s%s   %-10s  %s\033[K' "$C" "$ch" "$Z" "$label" "$detail"
            else
                printf '\r  %s   %-10s  %-48s' "$ch" "$label" "$detail"
            fi
            sleep 0.1 || exit 0
        done
    ) </dev/null &
    SPIN_PID=$!
}

step_line() {
    kind=$1
    label=$2
    detail=$3
    stop_spin
    if [ "$color" -eq 1 ]; then
        case "$kind" in
            ok) mark="${G}✓${Z} " ;;
            bad) mark="${R}✗${Z} " ;;
            *) mark="${Y}!${Z} " ;;
        esac
    else
        case "$kind" in
            ok) mark="ok" ;;
            bad) mark="x " ;;
            *) mark="! " ;;
        esac
    fi
    printf '  %s  %-10s  %s\n' "$mark" "$label" "$detail"
}

banner() {
    ver=$1
    if [ -z "$ver" ]; then
        if [ "$color" -eq 1 ]; then
            printf '%s%smol%s\n' "$B" "$C" "$Z"
        else
            printf 'mol\n'
        fi
        return 0
    fi
    if [ "$color" -eq 1 ]; then
        printf '%s%smol%s %s%s%s\n' "$B" "$C" "$Z" "$B" "$ver" "$Z"
    else
        printf 'mol %s\n' "$ver"
    fi
}

draw_box() {
    title=$1
    sub=$2
    w=${#title}
    if [ -n "$sub" ] && [ "${#sub}" -gt "$w" ]; then
        w=${#sub}
    fi
    if [ "$w" -lt 24 ]; then
        w=24
    fi
    bar=$(awk -v n="$((w + 2))" 'BEGIN { for (i = 0; i < n; i++) printf "%s", "─" }')
    printf '\n  %s┌%s┐%s\n' "$C" "$bar" "$Z"
    pad=$((w - ${#title}))
    printf '  %s│%s %s%s%s%*s %s│%s\n' "$C" "$Z" "$B" "$title" "$Z" "$pad" "" "$C" "$Z"
    if [ -n "$sub" ]; then
        pad=$((w - ${#sub}))
        printf '  %s│%s %s%*s %s│%s\n' "$C" "$Z" "$sub" "$pad" "" "$C" "$Z"
    fi
    printf '  %s└%s┘%s\n' "$C" "$bar" "$Z"
}

emit_result() {
    title=$1
    sub=${2-}
    if [ "$color" -eq 1 ]; then
        draw_box "$title" "$sub"
        return 0
    fi
    if [ -n "$sub" ]; then
        printf '\n%s\n%s\n' "$title" "$sub"
    else
        printf '\n%s\n' "$title"
    fi
}

detect_platform() {
    os=$(uname -s 2>/dev/null) || die "could not detect the platform (uname failed)"
    arch=$(uname -m 2>/dev/null) || die "could not detect the platform (uname failed)"
    case "$os" in
        Linux) os_name=linux ;;
        Darwin) os_name=macos ;;
        *) os_name=$os ;;
    esac
    case "$arch" in
        x86_64|amd64) arch_name=x86_64 ;;
        arm64|aarch64) arch_name=aarch64 ;;
        *) arch_name=$arch ;;
    esac
}

platform_supported() {
    case "$os_name" in
        linux|macos) ;;
        *) return 1 ;;
    esac
    case "$arch_name" in
        x86_64|aarch64) return 0 ;;
    esac
    return 1
}

read_ver() {
    bin=$1
    if [ ! -x "$bin" ]; then
        return 0
    fi
    out=$("$bin" --version 2>/dev/null) || out=
    printf '%s\n' "$out" | awk 'NR == 1 { print $2; exit }'
}

version_cmp() {
    printf '%s\n%s\n' "$1" "$2" | awk '
        function nums(s, a, i, c, v, n) {
            n = 0
            i = 1
            while (i <= length(s)) {
                c = substr(s, i, 1)
                if (c >= "0" && c <= "9") {
                    v = 0
                    while (i <= length(s)) {
                        c = substr(s, i, 1)
                        if (c < "0" || c > "9") break
                        v = v * 10 + (c + 0)
                        i++
                    }
                    n++
                    a[n] = v
                } else {
                    i++
                }
            }
            return n
        }
        NR == 1 { na = nums($0, aa) }
        NR == 2 {
            nb = nums($0, bb)
            n = na
            if (nb > n) n = nb
            for (i = 1; i <= n; i++) {
                av = (i in aa) ? aa[i] : 0
                bv = (i in bb) ? bb[i] : 0
                if (av > bv) { print "gt"; exit }
                if (av < bv) { print "lt"; exit }
            }
            print "eq"
        }
    '
}

release_origin() {
    case "$API" in
        https://*) rest=${API#https://} ; scheme=https ;;
        http://*) rest=${API#http://} ; scheme=http ;;
        *) die "the release URL must start with http:// or https://" ;;
    esac
    host=${rest%%/*}
    printf '%s://%s' "$scheme" "$host"
}

url_ok() {
    case "$1" in
        https://github.com/kaanbtw/mol/releases/download/*) return 0 ;;
    esac
    if [ "$API" != "$default_api" ]; then
        origin=$(release_origin)
        case "$1" in
            "$origin"/*) return 0 ;;
        esac
    fi
    return 1
}

json_value() {
    key=$1
    printf '%s' "$json" | tr -d '\n' | awk -v key="$key" '
        BEGIN { pat = "\"" key "\"" }
        {
            rest = $0
            i = index(rest, pat)
            if (i == 0) exit
            chunk = substr(rest, i)
            if (match(chunk, "\"" key "\"[[:space:]]*:[[:space:]]*\"")) {
                val = substr(chunk, RSTART + RLENGTH)
                q = index(val, "\"")
                if (q > 0) print substr(val, 1, q - 1)
            }
        }
    '
}

asset_url() {
    name=$1
    printf '%s' "$json" | tr -d '\n' | awk -v name="$name" '
        BEGIN { key = "\"browser_download_url\"" }
        {
            rest = $0
            while ((i = index(rest, key)) > 0) {
                chunk = substr(rest, i)
                if (match(chunk, /"browser_download_url"[[:space:]]*:[[:space:]]*"/)) {
                    val = substr(chunk, RSTART + RLENGTH)
                    q = index(val, "\"")
                    if (q > 0) {
                        url = substr(val, 1, q - 1)
                        n = split(url, parts, "/")
                        base = parts[n]
                        sub(/\?.*/, "", base)
                        if (base == name) {
                            print url
                            exit
                        }
                    }
                }
                rest = substr(rest, i + 1)
            }
        }
    '
}

is_exec() {
    sig=$(od -An -N 4 -t x1 "$1" 2>/dev/null | tr -d ' \n' || true)
    case "$sig" in
        7f454c46|cafebabe|bebafeca|feedface|cefaedfe|feedfacf|cffaedfe) return 0 ;;
    esac
    return 1
}

path_has_bindir() {
    rest=${PATH:-}
    while [ -n "$rest" ]; do
        case "$rest" in
            *:*) dir=${rest%%:*} ; rest=${rest#*:} ;;
            *) dir=$rest ; rest= ;;
        esac
        if [ "$dir" = "$bindir" ] || [ "$dir" = "$HOME/.local/bin" ]; then
            on_path=1
            return 0
        fi
    done
    on_path=0
    return 0
}

append_rc() {
    rc=$1
    if [ -f "$rc" ] && grep -q '\.local/bin' "$rc"; then
        return 1
    fi
    touch "$rc" || return 1
    if grep -q '\.local/bin' "$rc"; then
        return 1
    fi
    printf '\n# added by mol installer\n%s\n' "$path_line" >> "$rc"
}

shell_kind() {
    case "${SHELL:-}" in
        */zsh|zsh) printf 'zsh' ;;
        */bash|bash) printf 'bash' ;;
        *) printf 'other' ;;
    esac
}

path_note() {
    line="  $path_line"
    case "$(shell_kind)" in
        zsh)
            if [ "$added_zsh" -eq 1 ]; then
                printf 'Added to ~/.zshrc. Open a new terminal, or run:\n\n%s\n' "$line"
            else
                printf '~/.local/bin is not on PATH in this shell. Add this to ~/.zshrc:\n\n%s\n' "$line"
            fi
            ;;
        bash)
            if [ "$added_bash" -eq 1 ]; then
                printf 'Added to ~/.bashrc. Open a new terminal, or run:\n\n%s\n' "$line"
            else
                printf '~/.local/bin is not on PATH in this shell. Add this to ~/.bashrc:\n\n%s\n' "$line"
            fi
            ;;
        *)
            if [ "$added_bash" -eq 1 ] || [ "$added_zsh" -eq 1 ]; then
                printf 'Added to ~/.bashrc and ~/.zshrc. Open a new terminal, or run:\n\n%s\n' "$line"
            else
                printf '~/.local/bin is not on PATH. Add this to ~/.bashrc or ~/.zshrc:\n\n%s\n' "$line"
            fi
            ;;
    esac
}

finish_path() {
    added_bash=0
    added_zsh=0
    if append_rc "${HOME}/.bashrc"; then
        added_bash=1
    fi
    if append_rc "${HOME}/.zshrc"; then
        added_zsh=1
    fi
    path_has_bindir
    if [ "$on_path" -eq 1 ]; then
        step_line ok path "on PATH"
        return 0
    fi
    step_line warn path "not on PATH"
    note=$(path_note)
    printf '\n%s\n' "$note"
}

# Rename into place so a running mol (mol update) is not overwritten in place.
atomic_install() {
    src=$1
    mkdir -p "$bindir" || return 1
    stage_bin="$bindir/.mol-new.$$"
    cp "$src" "$stage_bin" || return 1
    chmod 755 "$stage_bin" || return 1
    mv -f "$stage_bin" "$bindir/mol" || return 1
    stage_bin=
    return 0
}

swap_suite() {
    src=$1
    mkdir -p "$datadir" || return 1
    stage_suite="$datadir/suite.new.$$"
    saved="$datadir/suite.old.$$"
    rm -rf "$stage_suite"
    mv "$src" "$stage_suite" || return 1
    if [ -d "$datadir/suite" ]; then
        mv "$datadir/suite" "$saved" || return 1
    fi
    if ! mv "$stage_suite" "$datadir/suite"; then
        if [ -d "$saved" ]; then
            mv "$saved" "$datadir/suite" || true
        fi
        stage_suite=
        return 1
    fi
    stage_suite=
    rm -rf "$saved"
    return 0
}

copy_tree_data() {
    suite=$1
    if [ ! -d "$suite/mains" ] || [ ! -d "$suite/expected" ]; then
        return 1
    fi
    stage_suite="$datadir/suite.new.$$"
    rm -rf "$stage_suite"
    mkdir -p "$stage_suite" || return 1
    cp -R "$suite/mains" "$suite/expected" "$stage_suite/" || return 1
    if [ -d "$suite/blobs" ]; then
        cp -R "$suite/blobs" "$stage_suite/" || return 1
    fi
    mkdir -p "$datadir" || return 1
    saved="$datadir/suite.old.$$"
    if [ -d "$datadir/suite" ]; then
        mv "$datadir/suite" "$saved" || return 1
    fi
    if ! mv "$stage_suite" "$datadir/suite"; then
        if [ -d "$saved" ]; then
            mv "$saved" "$datadir/suite" || true
        fi
        return 1
    fi
    stage_suite=
    rm -rf "$saved"
    return 0
}

data_ready() {
    [ -d "$datadir/suite/mains" ]
}

require_release_tools() {
    if ! command -v curl >/dev/null 2>&1; then
        banner ""
        printf '\n'
        step_line ok platform "$os_name $arch_name"
        step_line bad binary "curl is not installed"
        die "curl is not installed"
    fi
    if ! command -v tar >/dev/null 2>&1; then
        banner ""
        printf '\n'
        step_line ok platform "$os_name $arch_name"
        step_line bad data "tar is not installed"
        die "tar is not installed"
    fi
}

fetch_release() {
    start_spin release "checking"
    if ! curl -fsSL --max-time 20 --connect-timeout 15 \
        -H "Accept: application/vnd.github+json" \
        -H "User-Agent: mol" \
        -o "$work/release.json" "$API" 2>"$work/curl.err"
    then
        stop_spin
        banner ""
        printf '\n'
        step_line bad release "network error"
        die "could not reach the release list (network error)"
    fi
    stop_spin
    json=$(cat "$work/release.json")
}

source_install() {
    root=$1
    if ! command -v cargo >/dev/null 2>&1; then
        banner ""
        printf '\n'
        step_line ok platform "$os_name $arch_name"
        step_line bad build "cargo is not installed"
        die "cargo is not installed"
    fi
    ver=$(awk '
        $1 == "version" && $2 == "=" {
            gsub(/"/, "", $3)
            print $3
            exit
        }
    ' "$root/Cargo.toml")
    if [ -z "$ver" ]; then
        die "could not read the version from Cargo.toml"
    fi
    old=$(read_ver "$bindir/mol")
    banner "$ver"
    printf '\n'
    step_line ok platform "$os_name $arch_name"
    start_spin build "cargo release"
    if ! (cd "$root" && CARGO_TERM_COLOR=never cargo build --release >"$work/build.log" 2>&1); then
        stop_spin
        step_line bad build "cargo failed"
        if [ -f "$work/build.log" ]; then
            tail -n 40 "$work/build.log" >&2 || true
        fi
        die "cargo build --release failed"
    fi
    stop_spin
    step_line ok build "cargo release"
    if ! copy_tree_data "$root/suite"; then
        step_line bad data "suite not found"
        die "the source tree has no suite/mains"
    fi
    step_line ok data "refreshed"
    if ! atomic_install "$root/target/release/mol"; then
        step_line bad install "could not replace the binary"
        die "could not install $bindir/mol"
    fi
    step_line ok install "$bindir/mol"
    finish_path
    if [ -n "$old" ] && [ "$old" != "$ver" ]; then
        emit_result "Updated mol $old -> $ver" "Run: mol"
    else
        emit_result "Installed mol $ver" "Run: mol"
    fi
}

release_install() {
    if ! platform_supported; then
        banner ""
        printf '\n'
        step_line bad platform "$os_name $arch_name"
        die "unsupported platform: $os_name $arch_name
mol supports Linux and macOS (x86_64 and arm64)."
    fi
    require_release_tools
    asset="mol-${os_name}-${arch_name}"
    fetch_release
    tag=$(json_value tag_name)
    ver=$(printf '%s' "$tag" | sed 's/^v//')
    if [ -z "$ver" ]; then
        banner ""
        printf '\n'
        step_line bad release "no version"
        die "the release list did not include a version"
    fi
    old=$(read_ver "$bindir/mol")
    replace_bin=1
    if [ -n "$old" ]; then
        rel=$(version_cmp "$ver" "$old")
        if [ "$rel" != gt ]; then
            replace_bin=0
        fi
    fi
    if [ "$replace_bin" -eq 0 ] && data_ready; then
        banner "$old"
        emit_result "Already up to date."
        return 0
    fi
    if [ "$replace_bin" -eq 1 ]; then
        banner "$ver"
    else
        banner "$old"
    fi
    printf '\n'
    step_line ok platform "$os_name $arch_name"

    if [ "$replace_bin" -eq 1 ]; then
        url=$(asset_url "$asset")
        if [ -z "$url" ]; then
            step_line bad binary "not in this release"
            die "the release has no $asset binary"
        fi
        if ! url_ok "$url"; then
            step_line bad binary "refused"
            die "refusing a release URL that is not hosted on github.com"
        fi
        start_spin binary "downloading"
        if ! curl -fsSL --max-time 120 --connect-timeout 15 \
            -o "$work/bin" "$url" 2>"$work/curl.err"
        then
            stop_spin
            step_line bad binary "network error"
            die "could not download $asset (network error)"
        fi
        stop_spin
        if ! is_exec "$work/bin"; then
            step_line bad binary "not an executable"
            die "downloaded file is not an executable"
        fi
        step_line ok binary "$asset"
    fi

    data_url=$(asset_url "mol-data.tar.gz")
    if [ -z "$data_url" ]; then
        step_line bad data "not in this release"
        die "the release has no mol-data.tar.gz archive"
    fi
    if ! url_ok "$data_url"; then
        step_line bad data "refused"
        die "refusing a release URL that is not hosted on github.com"
    fi
    start_spin data "downloading"
    if ! curl -fsSL --max-time 120 --connect-timeout 15 \
        -o "$work/data.tar.gz" "$data_url" 2>"$work/curl.err"
    then
        stop_spin
        step_line bad data "network error"
        die "could not download mol-data.tar.gz (network error)"
    fi
    stop_spin
    unpack="$work/unpack"
    mkdir -p "$unpack"
    if ! tar -xzf "$work/data.tar.gz" -C "$unpack" || [ ! -d "$unpack/suite/mains" ]; then
        step_line bad data "could not unpack"
        die "could not unpack the test data"
    fi
    step_line ok data "refreshed"

    if [ "$replace_bin" -eq 1 ]; then
        if ! atomic_install "$work/bin"; then
            step_line bad install "could not replace the binary"
            die "could not install $bindir/mol"
        fi
    fi
    if ! swap_suite "$unpack/suite"; then
        step_line bad install "could not install test data"
        die "could not install the test data"
    fi
    step_line ok install "$bindir/mol"
    finish_path
    if [ "$replace_bin" -eq 1 ]; then
        if [ -n "$old" ]; then
            emit_result "Updated mol $old -> $ver" "Run: mol"
        else
            emit_result "Installed mol $ver" "Run: mol"
        fi
    else
        emit_result "Installed mol $old" "Run: mol"
    fi
}

work=$(mktemp -d "${TMPDIR:-/tmp}/mol-install.XXXXXX")
detect_platform

if [ -f "$0" ]; then
    root=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd) || root=
    if [ -n "$root" ] && [ -f "$root/Cargo.toml" ] && [ -f "$root/src/main.rs" ]; then
        source_install "$root"
        exit 0
    fi
fi

release_install
