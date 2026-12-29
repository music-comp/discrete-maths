# Arc04 · Exact interval arithmetic

29 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [CDC verification](cdc-verification.md) · [Fresh review](artifacts/composition-review.md) · [Retrospective](cdc-retrospective.md)

**Accepted locally.** The sole [slice](slice01-exact-intervals/closing-report.md) delivered both checked operations and the two mt-rs demonstrations. The reviewed commits are discrete-maths `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b` and mt-rs `ebcfa3d37d8c8bf7e148528771101d67af4806c1`. No source work was deferred.

## Two routes to E

Follow [the printed study](artifacts/two-routes.txt) from partial 16, C3. Three pure fifths reach partial 54. Three pure fourths from there reach partial 128, exactly three octaves above the starting C. Alternatively, one more fifth from partial 54 reaches partial 81. Compare that with the fifth harmonic of C3 at partial 80. Both project to E5. Their directed quotient is 81/80, or 21.506290 cents. Reversing the comparison gives 80/81. Period reduction remains a separate choice.

For Duncan’s two local checkouts, the following short invocation matched the packaged result. The [package check](artifacts/replay.md) verifies the exact archived inputs separately.

```sh
cd "$HOME/lab/music-comp/mt-rs"
cargo run --locked -p music-comp-mt --example two_routes_to_e --config "patch.crates-io.music-comp-discrete-maths.path='$HOME/lab/music-comp/discrete-maths/.worktrees/release-0.2.x'"
```

## Acceptance walk

| Criteria | Reproduction and disposition |
|---|---|
| A1 · DA11 | [Independent arithmetic](slice01-exact-intervals/artifacts/provider-review.md) checked 3,946,875 outcomes against widened arithmetic, including overflow, cancellation, the 40th and 41st fifths, and explicit period reduction. Passed. |
| A2 · DA12 | [Consumer review](slice01-exact-intervals/artifacts/consumer-review.md) verified the unchanged five-line fifths output and the registered dual and comma. [Twelve roots](artifacts/transpositions.rs) gave 24 voicing round trips and 12 comma comparisons. Passed. |
| A3 · DA13 | [Local package replay](artifacts/replay.md) verified one extracted provider, two toolchains, both profiles, example and CLI output, feature configurations and mt-rs coverage. [Independent composition review](artifacts/composition-review.md) checked the cross-repository result. Passed locally. |

## What carries forward

The [arc history](arc-plan.md#version-history) records the adoption decisions. The pre-arc fifths transcript was an existing contract. Keeping a separate example let us explain the new comparison without changing that transcript. The earlier UAT package predates the new methods, so a clean staging recipe now pins the new provider. Keep the two explicit example tests in the release checks.

Project04 stays open. The accepted D1–D3 checkpoint, Project10 and Project11 remain intact. DM-11 and MT-07, registry verification and hosted release CI remain release work. No pushes, tags, publication, main updates or subsequent arcs were authorised by this close.
