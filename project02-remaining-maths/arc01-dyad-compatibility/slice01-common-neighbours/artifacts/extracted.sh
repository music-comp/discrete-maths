#!/usr/bin/env bash
# Run immediately after the unchanged Project01 stage-packages.sh completes.
set -euo pipefail
stage=$1
here=$(cd "$(dirname "$0")" && pwd -P)
grep -qx 'exit 0' "$stage/status"
export CARGO_HOME="$stage/cargo-home" CARGO_TARGET_DIR="$stage/client-target"
export CARGO_NET_OFFLINE=true
mkdir -p "$stage/client/src/bin"
cp "$here/client.rs" "$stage/client/src/bin/compatibility.rs"
cargo run --manifest-path "$stage/client/Cargo.toml" --locked --bin compatibility
cargo metadata --manifest-path "$stage/client/Cargo.toml" --format-version 1 --locked > "$stage/compatibility.json"
python3 - "$stage" <<'PY'
from pathlib import Path
import sys, json
root = Path(sys.argv[1]).resolve()
data = json.loads((root / "compatibility.json").read_text())
for name in ["music-comp-discrete-maths", "music-comp-mt"]:
    entry, = (p for p in data["packages"] if p["name"] == name)
    expect = root / "extracted" / (name + "-" + entry["version"]) / "Cargo.toml"
    assert Path(entry["manifest_path"]).resolve() == expect
    print("Verified extracted", name, entry["version"])
PY
