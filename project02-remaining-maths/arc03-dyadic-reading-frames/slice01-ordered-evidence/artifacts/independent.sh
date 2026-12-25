#!/usr/bin/env bash
# Replay standalone acceptance from exact provider/adopter Git objects.
set -euo pipefail
if [[ $# -lt 4 || $# -gt 5 ]]; then
    echo 'usage: replay.sh DM_REPO DM_SHA MT_REPO MT_SHA [SCRATCH]' >&2
    exit 2
fi
oracle_dir=$(cd -- "$(dirname -- "$0")" && pwd)
dm_repo=$1
dm_sha=$2
mt_repo=$3
mt_sha=$4
scratch=${5:-$(mktemp -d "${TMPDIR:-/tmp}/arc03-oracle.XXXXXXXX")}
mkdir -p "$scratch/dm" "$scratch/mt" "$scratch/cargo-home/registry"
git -C "$dm_repo" rev-parse --verify "$dm_sha^{commit}"
git -C "$mt_repo" rev-parse --verify "$mt_sha^{commit}"
git -C "$dm_repo" archive "$dm_sha" | tar -xf - -C "$scratch/dm"
git -C "$mt_repo" archive "$mt_sha" | tar -xf - -C "$scratch/mt"
for cache in index cache; do
    if [[ -d "$HOME/.cargo/registry/$cache" ]]; then
        cp -R "$HOME/.cargo/registry/$cache" "$scratch/cargo-home/registry/"
    fi
done
cat > "$scratch/cargo-home/config.toml" <<EOF_CONFIG
[net]
offline = true
[patch.crates-io]
music-comp-discrete-maths = { path = "$scratch/dm" }
EOF_CONFIG
export CARGO_HOME="$scratch/cargo-home"
export CARGO_TARGET_DIR="$scratch/target"
cargo build --manifest-path "$scratch/dm/Cargo.toml" --locked --offline
cargo build --manifest-path "$scratch/mt/Cargo.toml" --locked --offline -p music-comp-mt
rustc --edition 2021 -D warnings "$oracle_dir/oracle.rs" \
    --extern "music_comp_discrete_maths=$CARGO_TARGET_DIR/debug/libmusic_comp_discrete_maths.rlib" \
    --extern "music_comp_mt=$CARGO_TARGET_DIR/debug/libmusic_comp_mt.rlib" \
    -L "dependency=$CARGO_TARGET_DIR/debug/deps" -o "$scratch/oracle"
"$scratch/oracle"
echo "Replay scratch: $scratch"
