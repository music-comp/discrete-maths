#!/usr/bin/env bash
set -euo pipefail
sol=$(cd "$(dirname "$0")" && pwd)
review_root=$(dirname "$sol")
provider=${1:?usage: replay.sh provider-full-sha adopter-full-sha [toolchain]}
adopter=${2:?usage: replay.sh provider-full-sha adopter-full-sha [toolchain]}
toolchain=${3:-1.91.0}
case "$provider:$adopter" in *[!0-9a-f:]* ) echo 'full hexadecimal commits required' >&2; exit 2;; esac
if [[ ${#provider} != 40 || ${#adopter} != 40 ]]; then echo 'full commits required' >&2; exit 2; fi
snapshot="$sol/snapshot-${provider:0:12}-${adopter:0:12}-$toolchain"
mkdir -p "$snapshot/dm" "$snapshot/mt" "$sol/cargo-home/registry"
if [[ ! -d "$sol/cargo-home/registry/cache" ]]; then cp -R "$HOME/.cargo/registry/cache" "$sol/cargo-home/registry/"; fi
if [[ ! -d "$sol/cargo-home/registry/index" ]]; then cp -R "$HOME/.cargo/registry/index" "$sol/cargo-home/registry/"; fi
git -C "$review_root/dm" archive "$provider" | tar -x -C "$snapshot/dm"
git -C "$review_root/mt" archive "$adopter" | tar -x -C "$snapshot/mt"
printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "%s" }\n' "$snapshot/dm" > "$snapshot/patch.toml"
export CARGO_HOME="$sol/cargo-home"
export CARGO_TARGET_DIR="$snapshot/target"
unset RUSTUP_HOME
cargo_cmd="$HOME/.cargo/bin/cargo"
rustc_cmd="$HOME/.cargo/bin/rustc"
"$rustc_cmd" "+$toolchain" --version
"$cargo_cmd" "+$toolchain" build --manifest-path "$snapshot/mt/Cargo.toml" -p music-comp-mt --locked --offline --config "$snapshot/patch.toml"
mtlib=$(find "$CARGO_TARGET_DIR/debug/deps" -maxdepth 1 -name 'libmusic_comp_mt-*.rlib' -print -quit)
dmlib=$(find "$CARGO_TARGET_DIR/debug/deps" -maxdepth 1 -name 'libmusic_comp_discrete_maths-*.rlib' -print -quit)
"$rustc_cmd" "+$toolchain" --edition 2021 -D warnings "$sol/oracle.rs" --extern "music_comp_mt=$mtlib" --extern "music_comp_discrete_maths=$dmlib" -L "dependency=$CARGO_TARGET_DIR/debug/deps" -o "$snapshot/oracle"
"$snapshot/oracle"
printf 'provider=%s\nadopter=%s\ntoolchain=%s\n' "$provider" "$adopter" "$toolchain"
