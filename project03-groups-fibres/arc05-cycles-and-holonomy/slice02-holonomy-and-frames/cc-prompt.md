# CC · Arc05 Slice02 · Holonomy and frames

## Outcome and scope

Extend the checked `transport::Connection` so a client can relabel local fibre
coordinates, make every spanning-tree edge act identically, and generate the
complete bounded subgroup of based-loop permutations. Keep the ordered walks:
integral signed edge counts cannot determine noncommuting transport.

Use only `/private/tmp/dmcycles.ZZvUqXl0/candidate`, on `release/0.2.x`, starting
at the independently accepted Slice01 commit `9650d59878008cd2d9f10ef606453260025c14fe`.
You own that index. No remotes, publication, canonical planning edits, delegation,
new dependencies, musical catalogue generation, constrained search, or next-arc
work. Permitted implementation paths are `src/transport.rs`, optional
`src/transport/holonomy.rs`, `tests/holonomy.rs`, `README.md` and
`.github/workflows/ci.yml`. Preserve all earlier public APIs and examples.

## Required reading and intake

Required-full: this issued prompt; both repository/planning `AGENTS.md` files;
the sibling `slice-plan.md` and `ledger.md`; and
`arc05-cycles-and-holonomy/arc-plan.md` and its ledger at the planning commit introducing this prompt. These set active scope and acceptance.

Required-section: Project03 `project-plan.md`, “Fibres and transport” and
“Gauge and cycles”, plus project-ledger GF07–09 and GF13–15; Arc04's
`cdc-retrospective.md` and its Slice01 retrospective (complete small files).
The latter require independent noncommuting witnesses, explicit endpoint/rank
conventions, Cargo clients and packaging from a committed pin.

Required source inspection: read `src/transport.rs`, `src/graph/cycles.rs`,
`src/group.rs` through `PermutationGroup`, `Projection::{fibre,base_count}`,
`tests/transport.rs`, `tests/cycles.rs`, README transport/cycle examples, and CI
at the accepted source pin. Confirm `Permutation::compose` applies rightmost
first, `PermutationGroup::new(degree, generators, limit)` counts identity against
the limit, and `Connection::based_walk` already returns endpoint and map.

Apply the installed collaboration-framework prompt and Rust guidelines.
Guides are under
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills/`.
In your `/private/tmp/dmcycles.ZZvUqXl0/cc2.md` handoff, retain concise
intake extents and contract readback before dependent edits. Recover truncated
required reads. Raise any conflict rather than inventing public behavior.

## Binding public contract

Add these methods on `Connection<'a>`, retaining its graph and projection borrows:

```rust
pub fn reframe(&self, frames: &[Permutation]) -> Result<Self, TransportError>;
pub fn tree_frames(&self, basis: &CycleBasis<'_>) -> Result<Vec<Permutation>, TransportError>;
pub fn loop_map(&self, start: usize, destinations: &[usize]) -> Result<Permutation, TransportError>;
pub fn holonomy(&self, basis: &CycleBasis<'_>, root: usize, limit: usize)
    -> Result<PermutationGroup, TransportError>;
```

1. A frame `g_x` maps old ranks to new ranks at vertex x. `reframe` requires
   exactly one permutation per vertex, of that vertex's fibre degree, including
   isolates and empty fibres. Validate frame count first, then degrees in ascending
   vertex order. Return a new checked connection with `P'_xy = g_y P_xy g_x^-1`.
   The new connection must keep the original graph and projection references. Unequal
   degrees between disconnected components are valid. No input is mutated.
2. `tree_frames` accepts only a basis borrowing the exact same Graph object:
   use `std::ptr::eq`, rejecting even a structurally equal cloned graph. This
   check comes first. Put the identity at each `basis.roots()` entry, then use
   the parent-before-child forest order to set `g_y = g_x P_xy^-1`. The resulting
   reframed tree edge is identity in both directions. Return frames in vertex
   order. The empty graph returns an empty vector with its own basis.
3. `loop_map` follows the existing destinations-exclude-start convention.
   Validate the full walk using `based_walk`, then require its final vertex to
   equal `start`. A valid empty walk is identity on the starting fibre,
   including degree zero. Retain the existing ordered-step errors before
   reporting a nonclosed walk.
4. `holonomy` first requires exact graph identity, then a valid `root` vertex,
   then membership in `basis.roots()`. A vertex in a root's component is not
   sufficient. Take the fundamental walks of only that root's component, in
   global chord order; for each call `loop_map(walk[0], &walk[1..])`. Pass those
   generators, the root fibre degree and the caller's explicit `limit` to
   `PermutationGroup::new`. Preserve that API's complete-closure-or-error
   behavior and deterministic enumeration. No hidden cap or partial group.
   A forest component or isolate gives order one at any degree, including
   zero. Limit zero rejects because identity consumes one slot.

Extend the existing non-exhaustive `TransportError` with typed diagnostics for
wrong frame count, per-vertex frame degree, graph mismatch, nonclosed walk and
non-root selection. Preserve `Display`, `Error::source`, and existing
`GroupError` propagation. If checked CycleBasis operations require conversion,
wrap `CycleError` with a source-preserving variant. Names and private helper
layout are local discretion; the failure distinctions and validation order
above are binding. Record chosen names and exact tests in the handoff.

## Recommended implementation route

Keep small methods in `transport.rs` unless a child module makes it clearer.
Reuse the private `based_walk` to avoid a second step validator. For `reframe`,
after validation, iterate existing maps in their stored order and construct
`g_y.compose(P_xy)?.compose(&g_x.inverse())?`; call `Connection::new` to reuse
coverage and inverse checks. Inverting each frame once is a useful local
optimization; no separate graph or global fibre storage is needed.

For `tree_frames`, initialize one identity per vertex at its own fibre degree;
then one linear pass of forest edges replaces each child value. No traversal
or path search is needed after Slice01. For `holonomy`, iterate chord indices,
filter by the chord endpoint's checked basis root, materialize one based walk
at a time, and delegate subgroup closure to Arc01. Do not use signed counts to
compose permutations: zero-count commutators can act nontrivially.

Document complexity honestly, separating tree-frame work, fundamental walk
lengths/permutation degree, and the pre-existing generated-group bound.
Use public rustdoc with `# Errors` and executable examples. Apply rust-guidelines API-02 and API-39 to borrowed inputs and validation. Retain typed recoverable errors and the original graph identity.

## Discriminating behavior checks

Put public integration tests in `tests/holonomy.rs`, with literal pointwise
expected images independent of production `compose` calls where feasible.

- On two triangles sharing root 0, edges `(0,1),(0,2),(1,2)` and
  `(0,3),(0,4),(3,4)`, make tree edges identity, `P_12=(12)` and
  `P_34=(23)` on three sheets, with explicit inverse reverse maps.
  Loops A=`0,1,2,0` and B=`0,3,4,0` yield those transpositions.
  A then B has images `[2,0,1]`, B then A `[1,2,0]`; the group has order six.
  Bound five rejects, bound six succeeds, and zero rejects.
- The ordered based word A B A^-1 B^-1 is
  `0,1,2,0,3,4,0,2,1,0,4,3,0`. Its CycleBasis signed edge vector is all zero,
  while its loop images are `[1,2,0]`. This rejects abelianization of transport.
- Apply different noncommuting frames at adjacent vertices. Assert exact
  `g_y P_xy g_x^-1` images and based-loop `g_root H g_root^-1` images, not
  only group order or cycle type. Reframe using inverse frames to recover all
  original directed edge maps. The original connection remains usable.
- Use at least two preferred roots. Trivialize each forest; assert both
  directions of every tree edge are identity, fundamental loop maps are
  conjugated correctly, and same-base subgroup membership agrees between
  trees. Include an explicit cycle-type equality under conjugation. For moving the base root from r to s along path q, verify
  `H_s = P(q) H_r P(q)^-1`, using that explicit path to compare sets.
- Cover disconnected components with differing fibre degrees, nontrivial
  transport on a tree, isolates, an empty graph, and a connected pair of empty
  fibres. Include order-one zero-degree holonomy with limits 1 and 0.
- Reject extra/missing frame entries, incorrect frame degree at an isolate,
  a basis on a Graph clone, non-root and out-of-range selections, invalid
  vertices/steps and unclosed walks. Cover precedence with inputs violating
  both checks when the contract specifies order.

Append a runnable musician-facing README subsection after transport/cycles.
Use computed `CycleBasis`, `tree_frames`, `reframe`, `loop_map` and `holonomy`
objects to show how relabelling preserves a return's cycle structure. Explain
one-line first-use meanings of frame, spanning tree and holonomy. Keep labels
as supplied voicing ranks; avoid assigning an inherent musical meaning to rank.
Preserve the earlier examples and add `--test holonomy` to the explicit release
test list. The coordinator separately reruns GF07–09 over all 228 vertices,
600 edges and 373 cycles for both selected musical families and edge rules.

## Validation and handoff

All custom code, probes and automation are Rust. Use standard Git/Cargo/rustup
commands directly. Commands need `require_escalated` with a justification in
this environment because the symlinked CODEX_HOME prevents sandbox startup;
retain that environment fact without treating it as an additional scope grant.

Use the same two already provisioned compiler homes:
`RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current` and
`RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup`, with targets exclusively
under `/private/tmp/dmcycles.ZZvUqXl0`. On both Rust stable and 1.91.0 run:

```text
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --release --test holonomy
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
```

Inspect staged diff and commit only the explicit permitted files that changed.
Report clean commit and tree IDs immediately. Packaging and README external
clients run from that committed pin through the coordinator's `matrix2.rs`
and `catalogue2.rs` Cargo helpers; no ad hoc rustdoc linking or dirty-package
acceptance. Independent verification includes Sol's separate pointwise-cover
reachability oracle, which does not depend on cycle-generator enumeration.

Write `/private/tmp/dmcycles.ZZvUqXl0/cc2.md` with intake/readback, changed-file
inventory, actual commands/exits, proposed per-ledger-row dispositions and
slice-to-arc bubble-up, including any remaining uncertainty. No canonical
records, remote actions, self-acceptance or Arc06 work. Await independent review.
