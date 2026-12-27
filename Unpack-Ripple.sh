#!/usr/bin/env bash
# Offline unpacker for the Ripple 1 Linux x86-64 snapshot only.
set -euo pipefail
cd -- "$(dirname -- "$0")"
out=PineyDeckRipple
if [[ -e $out || -L $out ]]; then
    echo 'PineyDeckRipple already exists. Move it aside or use that folder.' >&2
    exit 1
fi
temp=$(mktemp -d ./.ripple-XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
cat ripple-parts/Ripple.part-{00..06} > "$temp/Ripple.tar.gz"
(
    cd "$temp"
    echo '237ac9ac30f58c9db65ca1133f9878e4a92fb1a588df3881991f7347bf823417  Ripple.tar.gz' | sha256sum --check
    tar -xzf Ripple.tar.gz
    cd PineyDeckRipple
    sha256sum --check --quiet SHA256SUMS
)
mv -nT -- "$temp/$out" "$out"
[[ ! -e $temp/$out ]] || exit 1
printf 'Verified Ripple 1. Open PineyDeckRipple and read START-HERE.txt.\n'
