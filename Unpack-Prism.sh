#!/usr/bin/env bash
# Offline unpacker for the Prism 1 Linux x86-64 snapshot only.
set -euo pipefail
cd -- "$(dirname -- "$0")"
out=PineyDeckPrism
if [[ -e $out || -L $out ]]; then
    echo 'PineyDeckPrism already exists. Move it aside or use that folder.' >&2
    exit 1
fi
temp=$(mktemp -d ./.prism-XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
cat prism-parts/Prism.part-{00..08} > "$temp/Prism.tar.gz"
(
    cd "$temp"
    echo '5c6922b3c9f42609c4256d9e869fd677178b816baf6399977fede55112128faa  Prism.tar.gz' | sha256sum --check
    tar -xzf Prism.tar.gz
    cd PineyDeckPrism
    sha256sum --check --quiet SHA256SUMS
)
mv -nT -- "$temp/$out" "$out"
[[ ! -e $temp/$out ]] || exit 1
printf 'Verified Prism 1. Open PineyDeckPrism and read START-HERE.txt.\n'
