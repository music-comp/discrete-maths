#!/bin/sh
# Run from any directory with a checkout of music-comp/mt-rs as the only argument.
set -eu
here=$(CDPATH='' cd "$(dirname "$0")" && pwd)
mt=$(CDPATH='' cd "${1:?pass the mt-rs checkout directory}" && pwd)
case "$(git -C "$mt" rev-parse HEAD)" in
  df9fab8e69cd0fbfac0f8b19b6918215a60b3fcb|f56c915b2afe715f7f21c0fb4fca24e4669d2d60) ;;
  *) echo "Use the mt-rs 0.7.2 tag or the recorded main merge." >&2; exit 1 ;;
esac
git -C "$mt" diff --quiet HEAD -- crates Cargo.toml Cargo.lock || {
    echo "Tracked source or manifest changes in mt-rs. Use a clean checkout." >&2
    exit 1
}
scratch=$(mktemp -d "${TMPDIR:-/tmp}/oth-replay.XXXXXX")
echo "Replay directory: $scratch"
export CARGO_TARGET_DIR="$scratch/target"
cd "$mt"
cargo build --locked -p music-comp-mt
cargo test --locked -p music-comp-mt --test tests oth::
for src in "$here/check-harmony.rs" "$here/four-returns/transport.rs"; do
    rustc --edition 2021 -L "dependency=$CARGO_TARGET_DIR/debug/deps" \
        --extern "music_comp_mt=$CARGO_TARGET_DIR/debug/libmusic_comp_mt.rlib" \
        "$src" -o "$scratch/$(basename "$src" .rs)"
done
cd "$scratch"
./check-harmony
python3 "$here/check-orbits.py"
./transport > walk.txt
cmp walk.txt "$here/four-returns/walk.txt"
python3 "$here/four-returns/render.py"
cmp Four-returns.mid "$here/four-returns/Four-returns.mid"
mkdir -p check/src
cp "$here"/four-returns/check/Cargo.toml "$here"/four-returns/check/Cargo.lock check/
cp "$here"/four-returns/check/src/main.rs check/src/
cargo run --locked --manifest-path check/Cargo.toml
echo "The 49 rows and original MIDI agree byte for byte. All assertions passed."
