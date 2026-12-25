#!/usr/bin/env bash
# Current stable cross-check using paths reported by Cargo.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd -P)
d=$(cd "$1" && pwd -P)
m=$(cd "$2" && pwd -P)
root=$(mktemp -d "${TMPDIR:-/tmp}/current.XXXXXXXX")
cd "$root"
echo "Current evidence $root"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=4
export CARGO_HOME="$root/cargo" CARGO_TARGET_DIR="$root/target"
mkdir dm mt cargo
git -C "$d" archive 1bfa7ed4e06366917add1433532d7e6c285614d9 | tar -xf - -C dm
git -C "$m" archive 20208ff39f0d3c8e5981d9ac38ea552891f9ca47 | tar -xf - -C mt
if [[ -n "${REPLAY_CACHE:-}" ]]; then
    mkdir cargo/registry
    cp -R "$REPLAY_CACHE/registry/index" "$REPLAY_CACHE/registry/cache" cargo/registry/
    export CARGO_NET_OFFLINE=true
fi
rustc -V
(
    cd dm
    cargo fmt --all -- --check
    cargo clippy --locked --all-targets --all-features -- -D warnings
    cargo test --locked --all-features
    cargo test --locked --release --tests
    RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
    cargo package --locked
)
printf '[patch.crates-io]\nmusic-comp-discrete-maths = { path = "dm" }\n' > cargo/config.toml
(
    cd mt
    make lint
    make docs
    export RUSTFLAGS="-D warnings"
    cargo build --locked --workspace --message-format=json > ../deps.json
    cargo test --locked --workspace --all-features
    cargo test --locked -p music-comp-mt
    cargo test --locked -p music-comp-mt --no-default-features
    for features in midi serde midi,serde; do
        cargo test --locked -p music-comp-mt --no-default-features --features "$features"
    done
)
python3 - "$here" <<'PY'
from pathlib import Path
import json, subprocess, sys
artifacts = [json.loads(row) for row in Path('deps.json').read_text().splitlines()]
outputs = [Path(f) for a in artifacts if a["reason"] == "compiler-artifact" for f in a["filenames"]]
args = ["rustc", "-O", "--edition", "2021", "-Dwarnings"]
for path in sorted({x.parent for x in outputs if x.suffix in (".rlib", ".dylib", ".so", ".dll")}):
    args.extend(["-L", f"dependency={path}"])
for name in ("music_comp_discrete_maths","music_comp_mt"):
    library, = [x for x in outputs if x.name.startswith("lib"+name+"-") and x.suffix == ".rlib"] or [x for x in outputs if x.name=="lib"+name+".rlib"]
    args.extend(["--extern", f"{name}={library}"])
for name in ("actions","oracle","compare"):
    subprocess.run(args+[str(Path(sys.argv[1])/(name+".rs")), "-o", name],check=True)
    with open(name+".out","w") as f:
        subprocess.run(["./"+name], stdout=f,check=True)
PY
cat actions.out oracle.out
shasum -a 256 compare.out
python3 "$here/mirror.py" actions.out
echo "Current stable passed"
