#!/usr/bin/env bash
# Offline unpacker for the Beacon 1 Linux x86-64 snapshot only.
set -euo pipefail
cd -- "$(dirname -- "$0")"
out=PineyDeckBeacon
if [[ -e $out || -L $out ]]; then
    echo 'PineyDeckBeacon already exists. Move it aside or use that folder.' >&2
    exit 1
fi
temp=$(mktemp -d ./.beacon-XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
cat beacon-parts/Beacon.part-{00..08} > "$temp/Beacon.tar.gz"
(
    cd "$temp"
    echo '50fbbbdae3f569575ebb766f5dd8918210e6d39bc9dfccda196d3c99a891fccc  Beacon.tar.gz' | sha256sum --check
    tar -xzf Beacon.tar.gz
    cd PineyDeckBeacon
    sha256sum --check --quiet SHA256SUMS
)
mv -nT -- "$temp/$out" "$out"
[[ ! -e $temp/$out ]] || exit 1
printf 'Verified Beacon 1. Open PineyDeckBeacon and read START-HERE.txt.\n'
