#!/bin/sh
# Build mol from this clone and install it for the current user.
# No network access is required.
set -eu
cd "$(dirname "$0")"
cargo build --release
bindir="${HOME}/.local/bin"
mkdir -p "$bindir" "${HOME}/.mol"
install -m 755 target/release/mol "$bindir/mol"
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
echo "installed ${bindir}/mol"
echo "data directory: ${HOME}/.mol"
