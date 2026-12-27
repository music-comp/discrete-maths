# Slice02 independent CDC verification

**Verdict: accepted locally.** Sol High CDC `/root/sol_search`, 27 December
2026, independently reviewed Luna's source commit
`9c5ac78a19640b1cc5a3d558245a2349b178c81c`, tree
`4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c`, against accepted Slice01
`6dc7766076ff6163e7202d4c8d27982e9f541510`. This context designed the Slice02
handoff but did not author its implementation. All eight changed files and
their integration contracts were reviewed. No blocking finding remains.

## Source and composed data flow

Read the active Slice02 plan/ledger/prompt, CC intake and final handoff, the
complete `catalogue.rs` and `main.rs`, complete README/manifest/CI changes and
the actual matrix and external musical/MIDI clients. Prior source/API contracts,
both AGENTS, project acceptance rows, Arc05 lessons and skills are identified
in the sibling Slice01 verification record. The input population is the full
228-row catalogue, both four-voice seeds per row, 49 transcript tuples and
698-byte preserved MIDI, not a sampled catalogue.

The connected pipeline is real:

- `Catalogue::opening` builds the order-24 T/I group, validates its actual
  action on all catalogue rows, computes an orbit representative and witness,
  and returns `action.induced(witness).apply(representative)`. That computed
  destination supplies the opening row to every later stage. It is not merely
  printed beside an independently hard-coded downstream ID.
- `Catalogue::parse` uses public PeriodicScale operations to build both
  successor families from the supplied seeds. Physical voice slots remain
  unchanged; only pitch-class projection is sorted. `torsor(row)` builds the
  separate 456-base family projection, selects a section, applies the C4
  action to that chosen origin and returns the actual global start/goal IDs.
  The coarser 228-base projection then checks the start projects to the computed
  opening. The four-state torsor is distinct from the union of both families.
- These derived IDs and their registered representatives feed the finite
  midpoint routes, requested registered successor, and performance replay.
  The graph includes all 228 rows and 600 legal edges; both directions of all
  eight representatives supply 9,600 same-family matches and checked inverse
  connection labels. A second connection preserves local index.
- All 373 fundamental walks are compared to the signed-turn prediction. Tree
  frames trivialise transport and leave root returns and holonomy unchanged.
  The two rules give order four and one. Search keeps the full tuple and
  finite ID, enforces the declared MIDI/ascending/distinct-voice domain and
  reaches the successor in 12 moves, attaining the semitone lower bound.
- `replay` repeats only the first lap's base destinations four times. It
  computes each registered tuple with carry and each finite state with the
  same Connection. The 49 archived tuples are comparison oracles, not playback
  instructions. It checks labels, bass C D G A C, each scalar lap and final
  `[60,67,74,81]`. Original physical performer slots survive the computation.

The only source-package changes are the example and its original inputs,
README, allowlist and one CI example command. No library core, API, dependency,
feature, release version, notice or external repository was changed. All
new custom code is Rust. Legal musical adjacency is a private client policy;
graph construction, connectivity, cycles, transport, group closure and search
reuse public operations. The Slice01 petgraph adapter remains unchanged.

## Personally reproduced exact-pin checks

Confirmed clean detached `checked2` HEAD and tree and reran checks in exclusively
reviewer-owned `sol/s2/stable` and `sol/s2/msrv` targets. Invoked coordinator's
current `matrix-final` Rust binary with the exact `checked2`, supplied mt
snapshot and `search.rs`. RUSTUP_HOME values were
`/private/tmp/dmgroups.E4KfaAGP/current` and
`/private/tmp/dmgroups.E4KfaAGP/rustup`, reporting Cargo 1.101.0 and 1.91.0.
Both processes exited zero; the source tree remained clean afterward.

Both compilers passed fmt, locked Clippy all targets/features with warnings
denied, all-feature debug and full release tests (83 ordinary plus 31 rustdoc
checks in each profile), warning-free docs, package listing and verified
packaging. The package contains `main.rs`, `catalogue.rs`, all three inputs,
all prior public modules/tests, README and original notices. It builds away
from the source tree. All 27 external README rustdoc blocks pass, including
the search block now supplied with a visible complete `main` wrapper.

Source and unpacked `cargo run --locked --offline --example four_returns`
outputs match exactly, 563 bytes each. The output independently reports group
24, orbit 12, stabiliser 2, the representative/witness, computed opening and
successor, graph/transition counts, both literal midpoint tuples, tree/cycle
counts, group orders, 12-move lower bound and the complete replay summary.
The example uses included text inputs and has no planning-checkout/cwd input
requirement. Original MIDI and transcript bytes match the supplied originals;
the catalogue bytes match the supplied extraction.

The external packaged mt-rs 0.8.0 client independently checks all catalogue
seeds, graph arcs and 9,600 lifts, two rooted signed-cycle predictions, frames,
midpoint routes, all 49 registered tuples and +12 final displacement. The
registered search checks retain exact finite IDs and full payloads for both
12-move successor and 48-move common-octave targets. It also finds a 12-move
route avoiding every intermediate chord of the preserved first lap, and tests
invalid goals, bounds, exhaustion and blocked/unreachable cases. Cargo tree
shows one patched discrete-maths provider, its petgraph dependency, and mt-rs
depending on that provider; no reverse dependency enters the crate.

Read the complete strict external Rust MIDI reader and personally ran it via
both final matrices against the package's preserved score/transcript. It checks
channel-specific attack times/pitches against changed transcript voices,
one active pitch per part, paired matching releases, final silence and track
length 68*480 ticks. Each run printed **13 attacks per part, all matched**, 52
total. Exact original byte comparison additionally preserves all unchanged
metadata, timing and releases; these checks make no listening-quality claim.

Installed the unchanged independently authored Slice01 Rust oracle as a binary
in each final-package client. Both runs exited zero with **466,560 finite** and
**13,824 augmented** comparisons passed. Its explicit labelled graph/std-queue
expectations do not depend on production search or petgraph. The complete
finite label population includes nontrivial loop sheet changes; additional
boundary tests retain empty/unequal fibres, full register keys and Ord-only
non-Hash payload compatibility.

## Ledger disposition and remaining gates

| Row | Disposition | Independent evidence |
|---|---|---|
| S1 | pass | Complete catalogue/external seed equality; checked T/I action and source-traced witness feeding actual opening |
| S2 | pass | Both families, separate family projection/section/torsor, complete connection, 9,600 external lifts and literal midpoint tuples |
| S3 | pass | All 373 signed-turn returns, two roots externally, frame/tree checks and both rule subgroup orders |
| S4 | pass | Derived start/goal IDs, 12/48-step registered public-client oracles, distinct four-lap 49-tuple replay |
| S5 | pass | Musician-facing definitions, assumptions, original credit/relative links, complete executable README, original bytes and external MIDI reader |
| S6 | pass | Both compiler/package matrices, archive allowlist, unpacked deterministic performance, CI/dependency/source review |

GF10–14 are rehearsed successfully against this candidate in the scope above.
This acceptance closes neither the project nor its explicit GF15–16 gates.
The coordinator retains formal arc integration/close, and the assigned fresh
reviewer retains the separate combined-result composition check. No remote CI,
push, release, publication, listening evaluation or Duncan project acceptance
is claimed. Correctness conclusions are bounded by the tested populations,
specific finite musical specimen and declared caller-policy contracts.
