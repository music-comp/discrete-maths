#!/usr/bin/env bash
# Run from a clean mt-rs export with a private Cargo home containing the provider patch.
set -euo pipefail
work=$(mktemp -d)
echo "$work"
export RUSTFLAGS="-C instrument-coverage --cfg=coverage --cfg=trybuild_no_target"
llvm=$(find "$(rustc --print sysroot)" -name llvm-cov -type f | head -1)
for inc in 0 1; do
  for debug in 0 2; do
    export CARGO_INCREMENTAL="$inc" CARGO_PROFILE_TEST_DEBUG="$debug"
    export CARGO_TARGET_DIR="$work/$inc-$debug"
    cargo test --workspace --all-features --locked --no-run > "$work/$inc-$debug.log" 2>&1
    files=("$CARGO_TARGET_DIR"/debug/deps/tests-*)
    args=()
    for f in "${files[@]}"; do
      if test -f "$f" && test -x "$f" && [[ "$f" != *.d ]]; then args+=(-object "$f"); fi
    done
    test "${#args[@]}" = 2
    echo "incremental=$inc debug=$debug"
    # Examine every provider object before linking. This is a macOS probe.
    (
      cd "$(mktemp -d "$work/objects.XXXXXXXX")"
      libs=("$CARGO_TARGET_DIR"/debug/deps/libmusic_comp_discrete_maths-*.rlib)
      test "${#libs[@]}" = 1
      ar -x "${libs[0]}"
      members=()
      for obj in *.o; do members+=(-object "$obj"); done
      echo "Archive members $((${#members[@]} / 2))"
      "$llvm" export --empty-profile "${members[@]}" | python3 -c '
import json,sys
data=json.load(sys.stdin)["data"][0]
graph,=[f for f in data["files"] if f["filename"].endswith("/src/graph.rs")]
print("archive",graph["summary"]["lines"]["count"],[p[1] for p in graph["segments"] if p[0]==147])'
    )
    echo "Linked integration test"
    "$llvm" export --empty-profile "${args[@]}" | python3 -c '
import json,sys
data=json.load(sys.stdin)["data"][0]
graph,=[f for f in data["files"] if f["filename"].endswith("/src/graph.rs")]
print(graph["summary"]["lines"]["count"],[p[1] for p in graph["segments"] if p[0]==147])'
  done
done
