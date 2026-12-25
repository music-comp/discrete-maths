#!/usr/bin/env bash
# Replay from the two local Git object databases. Keep the caller's worktrees intact.
set -euo pipefail
if [[ $# != 2 ]]; then
    echo "Usage: bash replay.sh /path/to/discrete-maths /path/to/mt-rs" >&2
    exit 2
fi

here=$(cd "$(dirname "$0")" && pwd -P)
provider=$(cd "$1" && pwd -P)
adopter=$(cd "$2" && pwd -P)
dm_rev=2f32bf25ec4bca03190626ffd6351d9b56ad703f
mt_rev=e0481968d9b093d381e169a0305c89e002a05259
git -C "$provider" cat-file -e "$dm_rev^{commit}"
git -C "$adopter" cat-file -e "$mt_rev^{commit}"

work=$(mktemp -d "${TMPDIR:-/tmp}/dyad-replay.XXXXXXXX")
cd "$work"
echo "Retaining temporary build in $PWD" >&2
mkdir dm mt cargo
git -C "$provider" archive "$dm_rev" | tar -xf - -C dm
git -C "$adopter" archive "$mt_rev" | tar -xf - -C mt

# A private home keeps the unpublished dependency override out of other builds.
export CARGO_HOME="$PWD/cargo" CARGO_TARGET_DIR="$PWD/target"
if [[ -n "${REPLAY_CACHE:-}" ]]; then
    mkdir "$CARGO_HOME/registry"
    cp -R "$REPLAY_CACHE/registry/index" "$REPLAY_CACHE/registry/cache" "$CARGO_HOME/registry/"
    export CARGO_NET_OFFLINE=true
fi
printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "dm" }\n' > "$CARGO_HOME/config.toml"
rustc --version >&2
cargo --version >&2
cargo build --manifest-path mt/Cargo.toml --locked --lib -p music-comp-mt
deps="$CARGO_TARGET_DIR/debug/deps"
maths=("$deps"/libmusic_comp_discrete_maths-*.rlib)
[[ ${#maths[@]} == 1 && -f "${maths[0]}" ]]
rustc --edition 2021 -D warnings -L "dependency=$deps" \
    --extern "music_comp_mt=$CARGO_TARGET_DIR/debug/libmusic_comp_mt.rlib" \
    --extern "music_comp_discrete_maths=${maths[0]}" \
    "$here/dyad-graph.rs" -o check
./check | tee observed.txt
diff -u "$here/expected.txt" observed.txt
echo "PASS. All ordered lineage comparisons and the complete transcript agree." >&2
