#!/usr/bin/env bash
# Offline unpacker for the Journal 1 Linux x86-64 snapshot only.
set -euo pipefail
cd -- "$(dirname -- "$0")"
out=PineyDeckJournal
if [[ -e $out || -L $out ]]; then
    echo 'PineyDeckJournal already exists. Move it aside or use that folder.' >&2
    exit 1
fi
temp=$(mktemp -d ./.journal-XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
cat journal-parts/Journal.part-{00..06} > "$temp/Journal.tar.gz"
(
    cd "$temp"
    echo 'b67eb9be6f9269136c74f07641c41e48f15ca423221198ec19bc1c881502cb3e  Journal.tar.gz' | sha256sum --check
    tar -xzf Journal.tar.gz
    cd PineyDeckJournal
    sha256sum --check --quiet SHA256SUMS
)
mv -nT -- "$temp/$out" "$out"
[[ ! -e $temp/$out ]] || exit 1
printf 'Verified Journal 1. Open PineyDeckJournal and read START-HERE.txt.\n'
