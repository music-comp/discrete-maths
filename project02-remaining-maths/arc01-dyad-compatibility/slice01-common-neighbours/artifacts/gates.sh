#!/usr/bin/env bash
# Pass local repository, full commit for each side, then both planning roots and phase.
set -euo pipefail
dm=$1; dsha=$2; mt=$3; msha=$4; dp=$5; mp=$6; phase=$7
probes=$dp/project02-remaining-maths/artifacts
previous=$mp/project08-discrete-maths-migration
work=$(mktemp -d "${TMPDIR:-/tmp}/dyad-check.XXXXXXXX")
cd "$work"
echo "Verification directory $work"
mkdir dm mt cargo
git -C "$dm" archive "$dsha" | tar -xf - -C dm
git -C "$mt" archive "$msha" | tar -xf - -C mt
export CARGO_HOME="$work/cargo" CARGO_TARGET_DIR="$work/target"
if [[ -n "${REPLAY_CACHE:-}" ]]; then
    mkdir cargo/registry
    cp -R "$REPLAY_CACHE/registry/index" "$REPLAY_CACHE/registry/cache" cargo/registry/
    export CARGO_NET_OFFLINE=true
fi
rustc --version
cargo --version
if [[ "$phase" == provider ]]; then
    cd dm
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets --all-features -- -D warnings
    cargo test --locked --all-features
    cargo test --locked --release --test cyclic --test sequence --test finite --test traversal --test graph --test optimisation
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
    cargo package --locked --list
    cargo package --locked
    if [[ "${COVERAGE:-}" == yes ]]; then
        cargo llvm-cov --locked --all-features --summary-only
    fi
    exit 0
fi
printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "dm" }\n' > cargo/config.toml
cd mt
grep -Fq "ref: $dsha" .github/actions/discrete-maths/action.yml
grep -Fq "$dsha" docs/discrete-maths-development.md
grep -Fq "$dsha" docs/skills/library/guides/12-maintenance-and-release.md
cargo metadata --format-version 1 --locked > ../metadata.json
python3 - <<'PY'
from pathlib import Path
import json
packages = json.loads(Path('../metadata.json').read_text())['packages']
sources = [Path(p['manifest_path']).resolve() for p in packages if p['name']=='music-comp-discrete-maths']
assert sources == [Path('../dm/Cargo.toml').resolve()], sources
print('Verified provider', sources)
PY
cargo tree --locked -e normal -p music-comp-mt
cargo build --locked --workspace
cd ..
deps="$CARGO_TARGET_DIR/debug/deps"
libs=("$deps"/libmusic_comp_discrete_maths-*.rlib)
test "${#libs[@]}" = 1
run_probe() {
    rustc --edition 2021 -D warnings -L "dependency=$deps" \
        --extern "music_comp_mt=$CARGO_TARGET_DIR/debug/libmusic_comp_mt.rlib" \
        --extern "music_comp_discrete_maths=${libs[0]}" "$1" -o "$2"
    "./$2" > "$2.out"
}
run_probe "$previous/arc01-cyclic-baseline/slice02-dyad-integration/artifacts/compare-dyads.rs" orders
for name in dyad-graph fixed-dyad reading-frames; do
    run_probe "$probes/$name.rs" "$name"
    file="$name.txt"
    if [[ $name == dyad-graph ]]; then file=expected.txt; fi
    diff -u "$probes/$file" "$name.out"
done
{
  target/debug/mt oth identify G C B E
  target/debug/mt oth identify C G D A
  target/debug/mt oth identify --dyads C G D A
  target/debug/mt oth identify --dyads E B C G
} > cli.out
wc -l orders.out cli.out
shasum -a 256 orders.out cli.out
if [[ "$phase" == baseline ]]; then exit 0; fi
python3 - <<'PY'
import re
from pathlib import Path
for name, marker, output in [
    ('dm/README.md','routes.common_neighbors','graph_example'),
    ('mt/README.md','DyadSpace::new','dyad_example'),
    ('mt/docs/skills/library/guides/05-oth-sets-and-stacks.md','DyadSpace::new','guide_example')]:
    blocks = re.findall(r'^```rust\n(.*?)^```',Path(name).read_text(),re.M | re.S)
    source, = [b for b in blocks if marker in b]
    if 'fn main(' not in source:
        source='fn main() {\n'+source+'\n}\n'
    Path(output+'.rs').write_text(source)
PY
for ex in graph_example dyad_example guide_example; do
    run_probe "$ex.rs" "$ex"
done
echo 'All three changed documentation examples passed.'
cmp orders.out "$phase/orders.out"
cmp cli.out "$phase/cli.out"
cd mt
cargo test --locked --workspace --all-features
cargo test --locked -p music-comp-mt
cargo test --locked -p music-comp-mt --no-default-features
for features in midi serde midi,serde; do
    cargo test --locked -p music-comp-mt --no-default-features --features "$features"
done
make lint
make docs
python3 "$previous/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/check-symbols-final.py" .
if [[ "${COVERAGE:-}" == yes ]]; then make coverage-check; fi
echo PASS
