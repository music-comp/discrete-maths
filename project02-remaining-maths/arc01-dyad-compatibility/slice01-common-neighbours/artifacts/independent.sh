#!/usr/bin/env bash
# Supply baseline and adopter 'Verification directory' paths printed by gates.sh.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
out=$(mktemp -d "${TMPDIR:-/tmp}/independent-dyads.XXXXXXXX")
echo "Independent checks in $out"
probe() {
    local dir=$1 name=$2 stem=$3
    local libs=("$dir"/target/debug/deps/libmusic_comp_discrete_maths-*.rlib)
    [[ ${#libs[@]} == 1 ]]
    rustc --edition 2021 -D warnings -L "dependency=$dir/target/debug/deps" \
        --extern "music_comp_mt=$dir/target/debug/libmusic_comp_mt.rlib" \
        --extern "music_comp_discrete_maths=${libs[0]}" "$here/$name.rs" -o "$out/$stem"
    "$out/$stem" > "$out/$stem.txt"
    tail -1 "$out/$stem.txt"
}
probe "$1" legacy-baseline before
probe "$2" legacy-baseline after
cmp "$out/before.txt" "$out/after.txt"
probe "$2" graph-check graphs
probe "$2" public-check catalogue
probe "$2" compose composition
