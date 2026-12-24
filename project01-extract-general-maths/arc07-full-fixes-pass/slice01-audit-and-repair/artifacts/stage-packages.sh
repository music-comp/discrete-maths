#!/bin/bash
# Stage exact committed inputs and verify extracted consumers. No publication.
set -euo pipefail
if [ "$#" -ne 4 ]; then
    echo "usage: $0 PROVIDER_DIR PROVIDER_FULL_SHA ADOPTER_DIR ADOPTER_FULL_SHA" >&2
    exit 2
fi
provider=$1
provider_sha=$2
adopter=$3
adopter_sha=$4
test "$(git -C "$provider" rev-parse "$provider_sha^{commit}")" = "$provider_sha"
test "$(git -C "$adopter" rev-parse "$adopter_sha^{commit}")" = "$adopter_sha"
# Each run owns all mutable Cargo state. Offline mode needs a complete seed.
mode=${STAGE_CACHE_MODE:-cold}
case "$mode" in
  cold|warm|offline) ;;
  *) echo "STAGE_CACHE_MODE must be cold, warm or offline" >&2; exit 2 ;;
esac
unset PYTHONOPTIMIZE
python3 -c 'import tarfile, tomllib; assert hasattr(tarfile, "data_filter")'
scratch=$(mktemp -d "${TMPDIR:-/tmp}/discrete-maths-stage.XXXXXXXX")
scratch=$(cd "$scratch" && pwd -P)
echo "Stage evidence: $scratch"
exec > "$scratch/run.log" 2>&1
trap 'rc=$?; echo "exit $rc" | tee "$scratch/status"; exit "$rc"' EXIT
set -x
cargo --version
rustc --version
mkdir -p "$scratch/w/dm" "$scratch/cargo-home" "$scratch/extracted"
git -C "$provider" archive "$provider_sha" | tar -x -C "$scratch/w/dm"
git -C "$adopter" archive "$adopter_sha" | tar -x -C "$scratch/w"
python3 - "$scratch/w" <<'PY'
from pathlib import Path
import sys
w=Path(sys.argv[1])
p=w/'Cargo.toml'
s=p.read_text()
assert s.count('"crates/mt-cli"') == 1
p.write_text(s.replace('"crates/mt-cli"', '"crates/mt-cli", "dm"'))
p=w/'crates/mt/Cargo.toml'
s=p.read_text()
assert s.count('music-comp-discrete-maths = "0.1.0"') == 1
p.write_text(s.replace('music-comp-discrete-maths = "0.1.0"', 'music-comp-discrete-maths = { version = "0.1.0", path = "../../dm" }'))
PY
original_home=${CARGO_HOME:-"$HOME/.cargo"}
# Warm runs copy a finished private seed (including unpacked crates).
# Never share cache locks between two writers in different Cargo homes.
if [ "$mode" != cold ]; then
    seed=${STAGE_CACHE_SEED:-"$original_home"}
    mkdir "$scratch/cargo-home/registry"
    for cache in index cache; do
        cp -R "$seed/registry/$cache" "$scratch/cargo-home/registry/"
    done
    if [ "$mode" = warm ]; then
        cp -R "$seed/registry/src" "$scratch/cargo-home/registry/"
    fi
fi
mkdir "$scratch/source"
git -C "$adopter" archive "$adopter_sha" | tar -x -C "$scratch/source"
cmp "$scratch/source/Cargo.lock" "$scratch/w/Cargo.lock"
python3 - "$scratch" <<'PY_MANIFEST'
from pathlib import Path
import sys
s=Path(sys.argv[1]); src=s/'source'; w=s/'w'
assert (src/'Cargo.toml').read_text().replace('"crates/mt-cli"', '"crates/mt-cli", "dm"') == (w/'Cargo.toml').read_text()
assert (src/'crates/mt/Cargo.toml').read_text().replace('music-comp-discrete-maths = "0.1.0"', 'music-comp-discrete-maths = { version = "0.1.0", path = "../../dm" }') == (w/'crates/mt/Cargo.toml').read_text()
PY_MANIFEST
export CARGO_HOME="$scratch/cargo-home"
export CARGO_TARGET_DIR="$scratch/stage-target"
if [ "$mode" = cold ]; then export CARGO_NET_OFFLINE=false; else export CARGO_NET_OFFLINE=true; fi
cd "$scratch/w"
make package-check
python3 - "$scratch" <<'PY'
from pathlib import Path
import sys,tarfile,hashlib,tomllib,json
s=Path(sys.argv[1])
target=s/'stage-target/package'
names=['music-comp-discrete-maths-0.1.0','music-comp-mt-0.7.3','music-comp-mt-cli-0.7.3']
roots=[s/'w/dm',s/'w/crates/mt',s/'w/crates/mt-cli']
checks={}
for name,root in zip(names,roots):
 archive=target/(name+'.crate')
 digest=hashlib.sha256(archive.read_bytes()).hexdigest()
 checks[name]=digest
 print('SHA256',name,digest)
 with tarfile.open(archive) as tar:
  members=tar.getmembers()
  print('MEMBERS',name, [m.name for m in members])
  tar.extractall(s/'extracted',filter='data')
 extracted=s/'extracted'/name
 for p in extracted.rglob('*'):
  if not p.is_file(): continue
  rel=p.relative_to(extracted)
  if str(rel) in ('Cargo.toml','.cargo_vcs_info.json','Cargo.lock'): continue
  source=root/('Cargo.toml' if str(rel)=='Cargo.toml.orig' else rel)
  if str(rel) in ('README.md','LICENSE') and not source.exists():
   source=s/'w'/rel
  assert source.is_file(), (name,str(rel),'missing source')
  # The two staging manifest changes are intentionally present in Cargo.toml.orig.
  assert source.read_bytes()==p.read_bytes(), (name,str(rel),'byte mismatch')
  print('MATCH',name,rel)
 manifest=tomllib.loads((extracted/'Cargo.toml').read_text())
 assert manifest['package']['name']+'-'+manifest['package']['version']==name
 assert manifest['package']['license']=='MIT'
 assert (extracted/'LICENSE').is_file()
 if name==names[0]: assert (extracted/'NOTICE.md').is_file()
 if name!=names[0]:
  dep=names[names.index(name)-1]
  depname,depver=dep.rsplit('-',1)
  spec=manifest['dependencies'][depname]
  assert spec['version'].lstrip('=')==depver and 'path' not in spec
 print('NORMALIZED',name,json.dumps(manifest,sort_keys=True))
# Verify all checksums in the original archives before any local patch.
for idx,dep in ((1,0),(2,0),(2,1)):
 with tarfile.open(target/(names[idx]+'.crate')) as archive:
  raw=archive.extractfile(names[idx]+'/Cargo.lock').read()
  rec,=[r for r in tomllib.loads(raw.decode())['package'] if r['name']==names[dep].rsplit('-',1)[0]]
  assert rec['checksum']==checks[names[dep]]
lock=tomllib.loads((target/'music-comp-mt-cli-0.7.3/Cargo.lock').read_text())
mt=[p for p in lock['package'] if p['name']=='music-comp-mt']
assert len(mt)==1 and mt[0].get('checksum')==checks['music-comp-mt-0.7.3'],mt
print('CLI lock matches mt archive',mt[0]['checksum'])
(s/'checksums.json').write_text(json.dumps(checks,indent=2))
PY
dm="$scratch/extracted/music-comp-discrete-maths-0.1.0"
mt="$scratch/extracted/music-comp-mt-0.7.3"
cli="$scratch/extracted/music-comp-mt-cli-0.7.3"
mkdir -p "$scratch/client/src"
cat > "$scratch/client/Cargo.toml" <<EOF_CLIENT
[package]
name = "extracted-composition-client"
version = "0.1.0"
edition = "2021"
[dependencies]
music-comp-discrete-maths = { path = "$dm" }
music-comp-mt = { path = "$mt" }
[patch.crates-io]
music-comp-discrete-maths = { path = "$dm" }
EOF_CLIENT
cat > "$scratch/client/src/main.rs" <<'EOF_RUST'
use music_comp_discrete_maths::{cyclic::{cyclic_gaps, forward_gap, points_from_gaps}, sequence::{exclusive_prefix_sums, PrefixError}};
use music_comp_mt::{interval::Interval, note::{NoteLetter, Pitch}, quintal::{Orbit, OthMode}, scale::{Direction, Mode, Scale, ScaleType}};
fn main() {
    assert_eq!(forward_gap(12, 4, 4), Ok(12));
    assert!(forward_gap(0, 0, 0).is_err());
    assert_eq!(cyclic_gaps(16, &[1,4,10,14]), Ok([3,6,4,3]));
    assert_eq!(points_from_gaps(16, 10, &[4,3,3,6]), Ok([10,14,1,4]));
    assert_eq!(exclusive_prefix_sums(&[2,2,1,2,2,2,1]), Ok(vec![0,2,4,5,7,9,11]));
    assert_eq!(exclusive_prefix_sums(&[3,0,6,4]), Ok(vec![0,3,3,9]));
    assert_eq!(exclusive_prefix_sums(&[]), Ok(vec![]));
    assert_eq!(exclusive_prefix_sums(&[u32::MAX,1]), Ok(vec![0,u32::MAX]));
    assert_eq!(exclusive_prefix_sums(&[u32::MAX,1,0]), Err(PrefixError::Overflow{index:2}));
    let scale=Scale::new(ScaleType::Diatonic, Pitch::new(NoteLetter::C,0),4,Some(Mode::Ionian),Direction::Descending).unwrap();
    let expected: Vec<_>=[0,2,4,5,7,9,11].into_iter().map(|x|Interval::from_semitone(x).unwrap()).collect();
    assert_eq!(scale.absolute_intervals(),expected);
    let mode=OthMode::new(Orbit::Q777,1).unwrap();
    assert_eq!(mode.steps(),[5,2,3,2]);
    assert_eq!(mode.pcs_from_c(),[0,5,7,10]);
    println!("extracted musical and rhythm client passed");
}
EOF_RUST
export CARGO_TARGET_DIR="$scratch/client-target"
cargo run --manifest-path "$scratch/client/Cargo.toml"
cargo metadata --manifest-path "$scratch/client/Cargo.toml" --format-version 1 > "$scratch/client-metadata.json"
cargo tree --manifest-path "$scratch/client/Cargo.toml" --edges normal > "$scratch/client-tree.txt"
cat > "$CARGO_HOME/config.toml" <<EOF_PATCH
[patch.crates-io]
music-comp-discrete-maths = { path = "$dm" }
music-comp-mt = { path = "$mt" }
EOF_PATCH
cargo metadata --manifest-path "$cli/Cargo.toml" --format-version 1 > "$scratch/cli-metadata.json"
cargo tree --manifest-path "$cli/Cargo.toml" --edges normal > "$scratch/cli-tree.txt"
python3 - "$scratch" "$dm" "$mt" <<'PY'
from pathlib import Path
import json,sys
s=Path(sys.argv[1]); dm=Path(sys.argv[2]); mt=Path(sys.argv[3])
for file in ('client-metadata.json','cli-metadata.json'):
 data=json.loads((s/file).read_text())
 for name,path in [('music-comp-discrete-maths',dm),('music-comp-mt',mt)]:
  found=[p for p in data['packages'] if p['name']==name]
  assert len(found)==1 and Path(found[0]['manifest_path']).resolve()==(path/'Cargo.toml').resolve(),(file,name,found)
  print('RESOLVED',file,name,found[0]['manifest_path'])
PY
cargo build --manifest-path "$cli/Cargo.toml" --bin mt
for n in 1 2 3 4; do
    case "$n" in
      1) set -- oth identify D3 A3 G4 C5 ;;
      2) set -- oth identify --midi 50,57,67,72 ;;
      3) set -- oth modes --orbit Q777 ;;
      4) set -- oth verify ;;
    esac
    "$CARGO_TARGET_DIR/debug/mt" "$@" > "$scratch/cli-$n.txt"
done

# Compare with the exact adopter source, using the archived provider.
# The extracted CLI is fully built. Reuse this run's private cache serially.
# Do not leave a source override in the Cargo home used by extracted clients.
mv "$CARGO_HOME/config.toml" "$scratch/extracted-cli.toml"
cat > "$scratch/source-only.toml" <<EOF_SOURCE_PATCH
[patch.crates-io]
music-comp-discrete-maths = { path = "$scratch/w/dm" }
EOF_SOURCE_PATCH
(
    export CARGO_HOME="$scratch/cargo-home" CARGO_TARGET_DIR="$scratch/source-target"
    cd "$scratch/source"
    cargo --config "$scratch/source-only.toml" build --locked -p music-comp-mt-cli
    for n in 1 2 3 4; do
        case "$n" in
          1) set -- oth identify D3 A3 G4 C5 ;;
          2) set -- oth identify --midi 50,57,67,72 ;;
          3) set -- oth modes --orbit Q777 ;;
          4) set -- oth verify ;;
        esac
        "$CARGO_TARGET_DIR/debug/mt" "$@" > "$scratch/source-cli-$n.txt"
        cmp "$scratch/source-cli-$n.txt" "$scratch/cli-$n.txt"
    done
)

# Reopen the original extracted client after the independent source check.
# A leaked source override causes a same-name package collision here.
cargo build --manifest-path "$scratch/client/Cargo.toml" --release --locked
cargo metadata --manifest-path "$scratch/client/Cargo.toml" --format-version 1 --locked > "$scratch/reopened.json"
cmp "$scratch/client-metadata.json" "$scratch/reopened.json"
