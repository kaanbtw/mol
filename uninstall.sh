#!/bin/sh
# Remove the user install created by install.sh.
set -eu
if [ -x "${HOME}/.local/bin/mol" ]; then
    "${HOME}/.local/bin/mol" uninstall
    exit 0
fi
rm -f "${HOME}/.local/bin/mol"
if [ -d "${HOME}/.mol" ]; then
    rm -rf "${HOME}/.mol"
fi
for rc in "${HOME}/.bashrc" "${HOME}/.zshrc"; do
    [ -f "$rc" ] || continue
    tmp="$(mktemp "${TMPDIR:-/tmp}/mol-uninstall.XXXXXX")"
    awk '
        $0 == "# added by mol installer" { skip = 1; next }
        skip && $0 == "export PATH=\"$HOME/.local/bin:$PATH\"" { skip = 0; next }
        { skip = 0; print }
    ' "$rc" > "$tmp"
    mv "$tmp" "$rc"
done
echo "removed mol"
