#!/usr/bin/env bash
# Offline unpacker for the Orbit 1 Linux x86-64 snapshot only.
set -euo pipefail
cd -- "$(dirname -- "$0")"
out=PineyDeckOrbit
if [[ -e $out || -L $out ]]; then
    echo 'PineyDeckOrbit already exists. Move it aside or use that folder.' >&2
    exit 1
fi
temp=$(mktemp -d ./.orbit-XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
cat orbit-parts/Orbit.part-0{0,1,2,3,4,5} > "$temp/Orbit.tar.gz"
(
    cd "$temp"
    echo '6e9c138cd8e11a3cfbf1c9bda0276a5f1a54e094dc1535c9abf16ef3c9eae268  Orbit.tar.gz' | sha256sum --check
    tar -xzf Orbit.tar.gz
    cd PineyDeckOrbit
    sha256sum --check --quiet SHA256SUMS
)
mv -nT -- "$temp/$out" "$out"
[[ ! -e $temp/$out ]] || exit 1
printf 'Verified Orbit 1. Open PineyDeckOrbit and read START-HERE.txt.\n'
