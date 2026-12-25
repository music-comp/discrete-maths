#!/usr/bin/env bash
# Use Rust stable or 1.91.0 with Clippy, rustfmt and optional LLVM tools installed.
# Run in a clean directory. Set REPLAY_CACHE to a complete Cargo home for offline use.
set -euo pipefail
if [[ $# != 4 ]]; then
    echo 'Usage: bash replay.sh DM_REPO MT_REPO DM_PLANNING MT_PLANNING' >&2
    exit 2
fi
here=$(cd "$(dirname "$0")" && pwd -P)
dm=$(cd "$1" && pwd -P)
mt=$(cd "$2" && pwd -P)
dp=$(cd "$3" && pwd -P)
mp=$(cd "$4" && pwd -P)
dsha=a46a747a0a2c6034a7114f6289bcb81bff37591f
msha=885b0715ac20e323bef38575f7308e9ab3d0d433
record=$(mktemp -d "${TMPDIR:-/tmp}/paired-dyads.XXXXXXXX")
echo "Evidence under $record"
cd "$record"
check() {
    bash "$here/gates.sh" "$dm" "$1" "$mt" "$2" "$dp" "$mp" "$3"
}
(
if [[ -n "${REPLAY_CACHE:-}" ]]; then
    export STAGE_CACHE_MODE=offline STAGE_CACHE_SEED="$REPLAY_CACHE"
fi
bash "$dp/project01-extract-general-maths/arc07-full-fixes-pass/slice01-audit-and-repair/artifacts/stage-packages.sh" \
    "$dm" "$dsha" "$mt" "$msha" | tee stage.log
stage=$(sed -n 's/^Stage evidence: //p' stage.log)
bash "$here/extracted.sh" "$stage"
) &
package_pid=$!
check 2f32bf25ec4bca03190626ffd6351d9b56ad703f e0481968d9b093d381e169a0305c89e002a05259 baseline | tee baseline.log
baseline=$(sed -n '1s/^Verification directory //p' baseline.log)
test -s "$baseline/orders.out"
check "$dsha" "$msha" provider | tee provider.log
check "$dsha" "$msha" "$baseline" | tee adopter.log
wait "$package_pid"
