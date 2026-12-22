#!/bin/sh
# Puts OpenWGT from this folder into your desktop: the program in
# ~/.local/bin, its menu entry and its icon (as the .deb and .rpm do for
# everyone). ./install.sh --uninstall takes them away again. PREFIX=/usr/local
# (run as root) installs for everyone instead.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
prefix=${PREFIX:-$HOME/.local}
apps=$prefix/share/applications
icons=$prefix/share/icons/hicolor
sizes="16 32 48 64 128 256 512"

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$prefix/bin/openwgt" "$apps/openwgt.desktop"
    for n in $sizes; do rm -f "$icons/${n}x${n}/apps/openwgt.png"; done
    echo "OpenWGT removed from $prefix."
else
    install -Dm755 "$here/openwgt" "$prefix/bin/openwgt"
    # the full path: ~/.local/bin isn't on every desktop's PATH
    mkdir -p "$apps"
    sed "s|^Exec=openwgt|Exec=\"$prefix/bin/openwgt\"|" "$here/share/openwgt.desktop" > "$apps/openwgt.desktop"
    chmod 644 "$apps/openwgt.desktop"
    for n in $sizes; do
        install -Dm644 "$here/share/icons/${n}x${n}.png" "$icons/${n}x${n}/apps/openwgt.png"
    done
    echo "OpenWGT installed in $prefix (the menu entry may take a moment to show)."
fi
# the desktops' caches, where they're kept
command -v update-desktop-database > /dev/null && update-desktop-database -q "$apps" || true
command -v gtk-update-icon-cache > /dev/null && [ -f "$icons/index.theme" ] && gtk-update-icon-cache -q "$icons" || true
