#!/usr/bin/env bash
# Replay immutable Git objects from the two release and planning repositories.
set -euo pipefail
[[ $# == 4 ]] || { echo 'Supply dm mt dm-planning mt-planning' >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd -P)
dm=$(cd "$1" && pwd -P)
mt=$(cd "$2" && pwd -P)
dp=$(cd "$3" && pwd -P)
mp=$(cd "$4" && pwd -P)
prior=$dp/project02-remaining-maths/arc01-dyad-compatibility/slice01-common-neighbours/artifacts
held=$dp/project02-remaining-maths/arc02-held-dyad-paths/slice01-induced-paths/artifacts
frames=$dp/project02-remaining-maths/arc03-dyadic-reading-frames/slice01-ordered-evidence/artifacts
actions=$dp/project02-remaining-maths/arc04-finite-actions/slice01-transformations/artifacts
walk=$dp/artifacts/four-returns
voices=$mp/project08-discrete-maths-migration/arc04-ordered-stacks-and-voicings
placement=$mp/project08-discrete-maths-migration/arc02-coordinates-and-intervals/slice03-harmonizer-and-composition/artifacts
dsha=0220731d96ba984ae447615925bac105fd734880
msha=3f873eb2b849ec1ae3678ae3febfdf7c19613aef
record=$(mktemp -d "${TMPDIR:-/tmp}/geometry.XXXXXXXX")
echo "Evidence under $record"
cd "$record"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=4
unset PYTHONOPTIMIZE
check() {
    bash "$prior/gates.sh" "$dm" "$1" "$mt" "$2" "$dp" "$mp" "$3" > "$4" 2>&1 || { tail -40 "$4"; return 1; }
    head -1 "$4"
}
(
if [[ -n "${REPLAY_CACHE:-}" ]]; then
    export STAGE_CACHE_MODE=offline STAGE_CACHE_SEED="$REPLAY_CACHE"
fi
bash "$dp/project01-extract-general-maths/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/stage-packages.sh" \
    "$dm" "$dsha" "$mt" "$msha" | tee stage.log
stage=$(sed -n 's/^Stage evidence: //p' stage.log)
bash "$prior/extracted.sh" "$stage"
export CARGO_HOME="$stage/cargo-home" CARGO_TARGET_DIR="$stage/client-target" CARGO_NET_OFFLINE=true
cp "$held/held.rs" "$stage/client/src/bin/held.rs"
cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin held
cp "$frames/exercise.rs" "$stage/client/src/bin/exercise.rs"
cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin exercise
cp "$actions/actions.rs" "$stage/client/src/bin/actions.rs"
cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin actions
cp "$here/geometry.rs" "$stage/client/src/bin/geometry.rs"
cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin geometry
) > package.log 2>&1 &
package_pid=$!
check "$dsha" "$msha" provider provider.log &
provider_pid=$!
check 1bfa7ed4e06366917add1433532d7e6c285614d9 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 baseline baseline.log
baseline=$(sed -n '1s/^Verification directory //p' baseline.log)
test -s "$baseline/orders.out"
check "$dsha" "$msha" "$baseline" adopter.log
wait "$provider_pid"
wait "$package_pid" || { tail -30 package.log; exit 1; }
provider=$(sed -n '1s/^Verification directory //p' provider.log)
after=$(sed -n '1s/^Verification directory //p' adopter.log)
if [[ -f "$provider/dm/tests/induced.rs" ]]; then
    (cd "$provider/dm"
     export CARGO_HOME="$provider/cargo" CARGO_TARGET_DIR="$provider/target"
     if [[ -n "${REPLAY_CACHE:-}" ]]; then export CARGO_NET_OFFLINE=true; fi
     cargo test --locked --release --test induced --test finite_actions --test geometry)
fi
# Test and development profiles may have different debug levels. Keep the
# independent clients on a dev-only export with a unique provider rlib.
coverage_dir=$after
check "$dsha" "$msha" baseline clients.log
after=$(sed -n '1s/^Verification directory //p' clients.log)
python3 "$here/anchors.py" "$baseline/mt" "$after/mt"
cmp "$after/orders.out" "$baseline/orders.out"
cmp "$after/cli.out" "$baseline/cli.out"
bash "$prior/independent.sh" "$baseline" "$after"
python3 - "$after" "$baseline" <<'PY'
import sys,re
from pathlib import Path
base=Path(sys.argv[1])
for n, (file,marker) in enumerate([
    ("dm/README.md", "DirectedPaths::<3>"),
    ("dm/README.md", "lift_steps(12"),
    ("mt/README.md", None),
    ("dm/README.md", "centred_distance"),
    ("mt/README.md", "classify_all"),
    ("dm/README.md", "finite_groups"),
    ("mt/README.md", "DyadSequence"),
    ("mt/docs/skills/library/guides/05-oth-sets-and-stacks.md", "DyadSequence"),
    ("dm/README.md", "induced_subgraph"),
    ("mt/README.md", ".holding("),
    ("mt/docs/skills/library/guides/05-oth-sets-and-stacks.md", ".holding(")]):
    blocks=re.findall(r"^```rust\n(.*?)^```",(base/file).read_text(),re.M|re.S)
    if marker is None:
        old=(Path(sys.argv[2])/file).read_text()
        block,=[b for b in blocks if b not in old]
    else:
        block,=[b for b in blocks if marker in b]
    if "fn main(" not in block:
        block="fn main() {\n"+block+"\n}\n"
    Path(f"example{n}.rs").write_text(block)
PY
deps="$after/target/debug/deps"
libs=("$deps"/libmusic_comp_discrete_maths-*.rlib)
[[ ${#libs[@]} == 1 ]]
for source in example{0,1,2,3,4,5,6,7,8,9,10}.rs "$actions/actions.rs" "$actions/oracle.rs" "$here/geometry.rs" "$here/oracle.rs" "$held/symmetry.rs" "$held/oracle.rs" "$frames/exercise.rs" "$frames/oracle.rs"; do
    rustc -O --edition 2021 -D warnings -L "dependency=$deps" \
        --extern "music_comp_mt=$after/target/debug/libmusic_comp_mt.rlib" \
        --extern "music_comp_discrete_maths=${libs[0]}" "$source" -o example
    ./example
done
if [[ "${COVERAGE:-}" == yes ]]; then
    python3 "$prior/diagnostics.py" "$provider/target/llvm-cov-target"
    python3 "$prior/diagnostics.py" "$coverage_dir/target/llvm-cov-target"
fi
python3 "$held/study.py" package.log study.mid
python3 "$held/check-study.py" study.mid
python3 "$frames/score.py" "$dp/project02-remaining-maths/artifacts/how-long.md" package.log
python3 "$frames/duos.py" package.log
for tree in "$baseline" "$after"; do
    rustc -O --edition 2021 -D warnings -L "dependency=$tree/target/debug/deps" \
        --extern "music_comp_mt=$tree/target/debug/libmusic_comp_mt.rlib" "$actions/compare.rs" -o actions-compare
    ./actions-compare > "$tree/actions-compare.out"
done
cmp "$baseline/actions-compare.out" "$after/actions-compare.out"
wc -l "$after/actions-compare.out"
shasum -a 256 "$after/actions-compare.out"
python3 "$actions/mirror.py" package.log
for tree in "$baseline" "$after"; do
    for src in "$here/compare.rs" "$voices/slice01-stack-identities/artifacts/stack-check.rs" "$placement/voices.rs" "$walk/transport.rs"; do
        name=$(basename "$src" .rs)
        rustc -O --edition 2021 -L "dependency=$tree/target/debug/deps" \
            --extern "music_comp_mt=$tree/target/debug/libmusic_comp_mt.rlib" "$src" -o client
        ./client > "$tree/$name.out"
    done
    cmp "$walk/walk.txt" "$tree/transport.out"
done
for name in compare stack-check voices transport; do
    cmp "$baseline/$name.out" "$after/$name.out"
    wc -l "$after/$name.out"
    shasum -a 256 "$after/$name.out"
done
cp "$after/transport.out" walk.txt
python3 "$walk/render.py"
cmp Four-returns.mid "$walk/Four-returns.mid"
shasum -a 256 Four-returns.mid
mkdir -p check/src
cp "$walk/check/Cargo.toml" "$walk/check/Cargo.lock" check/
cp "$walk/check/src/main.rs" check/src/
(
    export CARGO_HOME="$after/cargo" CARGO_TARGET_DIR="$after/target"
    if [[ -n "${REPLAY_CACHE:-}" ]];then export CARGO_NET_OFFLINE=true;fi
    # This independent MIDI client depends only on midly. Cargo would
    # record the unused provider patch and invalidate its historical lock.
    mkdir -p "$record/midi-home/registry"
    cp -R "$after/cargo/registry/index" "$after/cargo/registry/cache" "$record/midi-home/registry/"
    CARGO_HOME="$record/midi-home" cargo run --locked --manifest-path check/Cargo.toml
    cd "$after/mt"
    cargo build --locked --release -p music-comp-mt
    rustc -O --edition 2021 -L "dependency=$after/target/release/deps" \
        --extern "music_comp_mt=$after/target/release/libmusic_comp_mt.rlib" \
        "$voices/slice02-physical-voices/artifacts/all-voices.rs" -o "$record/all-voices"
    "$record/all-voices"
)
python3 "$here/returns.py" walk.txt package.log
echo "Arc05 replay passed"
