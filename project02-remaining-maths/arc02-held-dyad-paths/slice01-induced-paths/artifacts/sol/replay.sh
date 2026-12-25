#!/usr/bin/env bash
# Exact candidate archive/reproduction; mutates only this script's containing directory.
set -euo pipefail
cd "$(dirname "$0")"
dm_sha=${1:?provider SHA required}
mt_sha=${2:?adopter SHA required}
[[ $dm_sha =~ ^[0-9a-f]{40}$ && $mt_sha =~ ^[0-9a-f]{40}$ ]]
review_root="$PWD/review/${dm_sha}_${mt_sha}"
mkdir -p "$review_root/dm" "$review_root/mt" "$review_root/client/src"
git -C ../dm rev-parse --verify "$dm_sha^{commit}"
git -C ../mt rev-parse --verify "$mt_sha^{commit}"
git -C ../dm archive "$dm_sha" | tar -xf - -C "$review_root/dm"
git -C ../mt archive "$mt_sha" | tar -xf - -C "$review_root/mt"
cp oracle.rs "$review_root/client/src/main.rs"
cat > "$review_root/client/Cargo.toml" <<'TOML'
[package]
name = "held-arc02-independent-oracle"
version = "0.0.0"
edition = "2024"
[dependencies]
music-comp-discrete-maths = { path = "../dm" }
music-comp-mt = { path = "../mt/crates/mt" }
[patch.crates-io]
music-comp-discrete-maths = { path = "../dm" }
TOML
printf 'provider=%s\nadopter=%s\n' "$dm_sha" "$mt_sha" > "$review_root/revisions.txt"
export CARGO_HOME="$PWD/cargo-home"
export CARGO_TARGET_DIR="$review_root/target"
cargo +stable generate-lockfile --offline --manifest-path "$review_root/client/Cargo.toml"
cargo +stable run --offline --locked --release --bin held-arc02-independent-oracle --manifest-path "$review_root/client/Cargo.toml" > "$review_root/oracle.log" 2>&1
cat "$review_root/oracle.log"
python3 extract-examples.py "$review_root"
for example in provider-readme held-readme held-guide; do
    cargo +stable run --offline --locked --release --manifest-path "$review_root/client/Cargo.toml" --bin "$example" > "$review_root/$example.log" 2>&1
    cat "$review_root/$example.log"
done
