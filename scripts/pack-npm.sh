#!/bin/sh
# Build one npm tarball for Node and browsers. The optional argument is the output directory.
set -eu

root=$(CDPATH= cd "$(dirname "$0")/.." && pwd)
out=${1:-"$root/dist"}
mkdir -p "$out"
out=$(CDPATH= cd "$out" && pwd)
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
trap 'exit 1' HUP INT TERM

for target in nodejs web; do
    wasm-pack build "$root/bindings/wasm" --target "$target" --release --no-opt \
        --out-dir "$stage/$target" -- --locked
    rm -f "$stage/$target/.gitignore"
done

cd "$stage"
cp nodejs/package.json package.json
cp "$root/README.md" "$root/LICENSE" .
mkdir -p core/data
cp "$root/core/data/SOURCES.md" "$root/core/data/COPYING.apertium" core/data/
printf '\nThe bundled Apertium lexicon is covered by core/data/COPYING.apertium. See core/data/SOURCES.md.\n' >> LICENSE

npm pkg set main=./nodejs/kaz_morph_wasm.js types=./nodejs/kaz_morph_wasm.d.ts \
    browser=./web/kaz_morph_wasm.js 'license=SEE LICENSE IN LICENSE'
npm pkg set --json 'files=["nodejs","web","core/data"]' 'exports={
    ".": {
        "browser": "./web/kaz_morph_wasm.js",
        "node": "./nodejs/kaz_morph_wasm.js",
        "default": "./web/kaz_morph_wasm.js"
    },
    "./web": "./web/kaz_morph_wasm.js"
}'
npm pack --pack-destination "$out"
