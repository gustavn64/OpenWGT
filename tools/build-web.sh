#!/bin/sh
# Builds the browser version (docs/web.md) into web/: the page, the
# wasm-bindgen glue and the module. Needs the wasm32-unknown-unknown
# target, the wasm-bindgen CLI of the version the crates pin
# (crates/openwgt/Cargo.toml), clang and llvm-ar for QuickJS, and the
# TypeScript compiler of package.json (the page's glue is TypeScript;
# node and npm):
#
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.130
#   apt install clang llvm   (or the flake's shell: nix develop)
#   npm ci
#
#   tools/build-web.sh            # release build into web/
#   tools/build-web.sh --debug    # debug build (slow editor, quick build)
#   tools/build-web.sh --out DIR  # somewhere else
#
# Then serve the directory over HTTP, e.g.
#   python3 -m http.server -d web 8000
# and open http://localhost:8000/.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
out="$root/web"
profile=release
while [ $# -gt 0 ]; do
    case "$1" in
        --debug) profile=debug ;;
        --out) out=$2; shift ;;
        *) echo "usage: $0 [--debug] [--out DIR]" >&2; exit 2 ;;
    esac
    shift
done

bindgen=${WASM_BINDGEN:-wasm-bindgen}
if ! command -v "$bindgen" >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/wasm-bindgen" ]; then
    bindgen=$HOME/.cargo/bin/wasm-bindgen
fi
want=$(sed -n 's/^wasm-bindgen = "=\(.*\)"$/\1/p' "$root/crates/openwgt/Cargo.toml")
have=$("$bindgen" --version | cut -d' ' -f2)
if [ "$want" != "$have" ]; then
    echo "wasm-bindgen $have, but the crates need $want: cargo install wasm-bindgen-cli --version $want" >&2
    exit 1
fi

# QuickJS (the feature js: scripts in JavaScript) is C, built for wasm32
# by a clang with that backend, its objects archived by llvm-ar (GNU ar
# can't index them). The flake's shell sets both; else the ones on the
# path.
if [ -z "${CC_wasm32_unknown_unknown:-}" ]; then
    export CC_wasm32_unknown_unknown=clang
fi
if [ -z "${AR_wasm32_unknown_unknown:-}" ]; then
    ar=$(command -v llvm-ar || ls /usr/bin/llvm-ar-* 2>/dev/null | sort -V | tail -n 1 || true)
    if [ -n "$ar" ]; then
        export AR_wasm32_unknown_unknown="$ar"
    fi
fi

# The TypeScript compiler: the crates' build.rs run it too (src/web.ts,
# src/web_text.ts), finding it in the same place.
tsc=${TSC:-$root/node_modules/.bin/tsc}
if ! [ -x "$tsc" ] && ! command -v "$tsc" >/dev/null 2>&1; then
    echo "no TypeScript compiler ($tsc): run npm ci in $root" >&2
    exit 1
fi
export TSC="$tsc"

flag=
[ "$profile" = release ] && flag=--release
cargo build --manifest-path "$root/Cargo.toml" -p openwgt --target wasm32-unknown-unknown $flag

mkdir -p "$out"
rm -rf "$out/snippets"
"$bindgen" --target web --no-typescript --out-dir "$out" --out-name widget \
    "${CARGO_TARGET_DIR:-$root/target}/wasm32-unknown-unknown/$profile/openwgt.wasm"
cp "$root/crates/openwgt/web/index.html" "$out/index.html"
"$tsc" -p "$root/crates/openwgt/web" --outDir "$out"
cp "$root/crates/openwgt/web/manifest.webmanifest" "$out/manifest.webmanifest"
cp "$root/crates/openwgt/res/icon.png" "$out/icon.png"
echo "built $out: serve it over HTTP (python3 -m http.server -d $out 8000)"
