#!/usr/bin/env bash
# Offline unpacker for the Ember 1 Linux x86-64 snapshot only.
set -euo pipefail
cd -- "$(dirname -- "$0")"
out=PineyDeckEmber
if [[ -e $out || -L $out ]]; then
    echo 'PineyDeckEmber already exists. Move it aside or use that folder.' >&2
    exit 1
fi
temp=$(mktemp -d ./.ember-XXXXXXXX)
trap 'rm -rf -- "$temp"' EXIT
cat ember-parts/Ember.part-{00..08} > "$temp/Ember.tar.gz"
(
    cd "$temp"
    echo 'f8e079b10e6555c03d8e0ca9cfad344a1f419c104f5c30b6da0c9a95e93181e9  Ember.tar.gz' | sha256sum --check
    tar -xzf Ember.tar.gz
    cd PineyDeckEmber
    sha256sum --check --quiet SHA256SUMS
)
mv -nT -- "$temp/$out" "$out"
[[ ! -e $temp/$out ]] || exit 1
printf 'Verified Ember 1. Open PineyDeckEmber and read START-HERE.txt.\n'
