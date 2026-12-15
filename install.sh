#!/bin/sh
# Do not change this file. It builds the plugin file with `cargo wasm` and copies
# it into the plugin folder of sss-zine.
#
#   ./install.sh               copies into ~/.sss-zine/drawing-functions
#   ./install.sh shapes        copies into ~/.sss-zine/drawing-functions/shapes
#   ./install.sh shapes/stars  copies into ~/.sss-zine/drawing-functions/shapes/stars
set -eu

subfolder="${1:-}"
case "$subfolder" in
    /* | *..* | *\\* | *:* | -*)
        echo "error: the subfolder must be a place under the plugin folder, with / between the names." >&2
        exit 1
        ;;
esac

cd "$(dirname "$0")"
cargo wasm

name=$(sed -n 's/^name *= *"\(.*\)" *$/\1/p' Cargo.toml | head -n 1)
folder="$HOME/.sss-zine/drawing-functions${subfolder:+/$subfolder}"
mkdir -p "$folder"
cp "dist/$name.wasm" "$folder/"
echo "Copied to $folder/$name.wasm"
