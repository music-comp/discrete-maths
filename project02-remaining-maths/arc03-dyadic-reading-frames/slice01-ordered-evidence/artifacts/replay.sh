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
dsha=29e18aec828837c27ad007393bc532d0f360384b
msha=821d5e854f67ec9f2289cd4169c21d19714fa469
record=$(mktemp -d "${TMPDIR:-/tmp}/frames.XXXXXXXX")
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
cp "$here/exercise.rs" "$stage/client/src/bin/exercise.rs"
cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin exercise
) > package.log 2>&1 &
package_pid=$!
check "$dsha" "$msha" provider provider.log &
provider_pid=$!
check d289b5e39af572d84fdafc9ba6f81d337f7ff028 a14d71d15e627f5c074773c4616fb349b5ec3640 baseline baseline.log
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
     cargo test --locked --release --test induced)
fi
# Test and development profiles may have different debug levels. Keep the
# independent clients on a dev-only export with a unique provider rlib.
coverage_dir=$after
check "$dsha" "$msha" baseline clients.log
after=$(sed -n '1s/^Verification directory //p' clients.log)
cmp "$after/orders.out" "$baseline/orders.out"
cmp "$after/cli.out" "$baseline/cli.out"
bash "$prior/independent.sh" "$baseline" "$after"
python3 - "$after" <<'PY'
import sys,re
from pathlib import Path
base=Path(sys.argv[1])
for n, (file,marker) in enumerate([
    ("dm/README.md", "finite_groups"),
    ("mt/README.md", "DyadSequence"),
    ("mt/docs/skills/library/guides/05-oth-sets-and-stacks.md", "DyadSequence"),
    ("dm/README.md", "induced_subgraph"),
    ("mt/README.md", ".holding("),
    ("mt/docs/skills/library/guides/05-oth-sets-and-stacks.md", ".holding(")]):
    blocks=re.findall(r"^```rust\n(.*?)^```",(base/file).read_text(),re.M|re.S)
    block,=[b for b in blocks if marker in b]
    if "fn main(" not in block:
        block="fn main() {\n"+block+"\n}\n"
    Path(f"example{n}.rs").write_text(block)
PY
deps="$after/target/debug/deps"
libs=("$deps"/libmusic_comp_discrete_maths-*.rlib)
[[ ${#libs[@]} == 1 ]]
for source in example{0,1,2,3,4,5}.rs "$held/symmetry.rs" "$held/oracle.rs" "$here/exercise.rs" "$here/oracle.rs"; do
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
python3 "$here/score.py" "$dp/project02-remaining-maths/artifacts/how-long.md" package.log
python3 "$here/duos.py" package.log
echo "Arc03 replay passed"
