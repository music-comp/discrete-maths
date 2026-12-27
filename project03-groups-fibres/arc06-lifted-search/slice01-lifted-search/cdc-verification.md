# Slice01 independent CDC verification

**Verdict: accepted locally.** Sol High CDC `/root/sol_search`, 27 December
2026, independently reviewed source commit
`6dc7766076ff6163e7202d4c8d27982e9f541510`, tree
`cfc09089d8d7e631177919f9904aa775b812647d`, against accepted Arc05 base
`b89813004f74d7bc9545d4ac2ac99f9d99b31c78`. Luna authored the implementation;
this context authored its independent oracle and performed the checks below.
No blocking correctness or scope finding remains in this slice.

## Contract and source coverage

Loaded both AGENTS, Project03 plan and complete ledger, Arc05 arc/two-slice
retrospectives, the committed Arc06 arc/slice plans, ledgers and active prompt,
relevant surrounding Graph/Projection/Permutation/Connection APIs, original
Four Returns instruction score and transcript, collaboration-framework 3.2.0,
Rust guidance and the change-focused review method. Read the full five-file
source delta: `src/transport.rs`, `src/transport/search.rs`, `tests/search.rs`,
`README.md`, `.github/workflows/ci.yml`. CC's intake/readback describes the
intended global-ID, full-payload, ordered-discovery contract. Its report is
attestation; the code inspection and real executions below support acceptance.

Finite and registered search share one engine. Checked transport maps determine
the next global ID; the policy can reject a direction or generated payload.
The complete `(global ID,payload)` key is interned in a BTreeMap, so an Ord-only
non-Hash payload works. `petgraph::visit::Bfs` owns queue traversal with a growing
std HashSet visit map. The ephemeral adapter supplies neighbours in ascending
base-ID order, retains first-discovery parents and stops within neighbour
generation on goal or cap. Endpoint ID/payload checks precede zero budget and
equality. No eagerly materialised product graph, recursion, budget allocation,
new dependency, feature change, reverse dependency or musical core constant was
introduced. Error diagnostics preserve the TransportError source.

## Personally reproduced evidence

Confirmed clean `checked1` HEAD and tree before relying on it and again after
execution. Ran the current coordinator `matrix` Rust binary with source
`/private/tmp/dmsearch.nZYe3KIM/checked1`, outputs `sol/s1/stable` and
`sol/s1/msrv`, supplied mt snapshot and current `search.rs`. The respective
RUSTUP_HOME values were `/private/tmp/dmgroups.E4KfaAGP/current` and
`/private/tmp/dmgroups.E4KfaAGP/rustup`; Cargo identified 1.101.0 and 1.91.0.
Both matrix processes exited zero.

The runner performs fmt, locked Clippy all targets/features with warnings
denied, all-feature debug and full release tests, warning-free docs, package
listing and package verification, unpacks away from source, compares shipped
source/test/notice bytes and builds the unpacked package. Each profile had
83 ordinary tests plus 31 rustdoc checks, 114 total. External Cargo clients
against the unpacked package passed all 27 README rustdoc blocks and compiled
mt-rs 0.8.0 with one patched provider. The client tree preserves one-way
dependency direction. No hosted CI or publication was performed or inferred.

Read the actual matrix Rust source and full musical oracle, including its
catalogue population, transitions, signed-cycle prediction, bounds and search
checks. On each compiler the packaged public API reproduced 228 sets, 600
edges, 9,600 directed representative lifts per rule, 373 cycles at each of two
roots, subgroup orders four/one, both six-step midpoint arrivals, and all 49
registered score tuples. The new GF10 checks found 12- and 48-move ascending
registered returns and checked their displacement lower bounds, complete finite
IDs and tuples. An additional 12-move route avoids every intermediate chord of
the archived first lap, distinguishing general search from hard-coded replay.
Unreachable other-family targets, invalid finite-rank/register goals, endpoint
bounds, blocked directions and insufficient caps were exercised.

The separately authored `independent.rs` does not derive expected paths from
production `lift`, search, graph traversal or petgraph. It uses explicit labelled
adjacency and a std VecDeque/parent map. Its complete finite population is all
729 four-vertex simple graphs whose possible edges are absent, identity or swap,
all eight interleaved global starts/goals and caps 0 through 9: **466,560 exact
path/unreachability/cap comparisons**. Its registered population is **13,824
comparisons** across three transition regimes, four bases (including isolate),
registers 0 through 3, all endpoint pairs and caps 0 through 17. Additional
literal checks cover repeated finite ID with new register, full-key identity,
Ord-only payload compilation, invalid generated payloads, endpoint rejection,
first-goal stopping, usize::MAX caps, unequal disconnected fibres and empty
fibres/graph. Installed this Rust source as an independent binary in each
packaged client. Both executions exited zero and printed these exact totals.

## Ledger disposition and limits

| Row | Disposition | Evidence |
|---|---|---|
| S1 | pass | Checked source and explicit-labelled finite oracle, interleaved IDs and empty/unequal components |
| S2 | pass | Full-key register/direction oracle, bounded generation, non-Hash Ord payload and actual registered musical routes |
| S3 | pass | Exact deterministic paths, zero-length success, disconnects and all finite configurations |
| S4 | pass | Every cap in both exhaustive populations, typed source tests, endpoint precedence and first-goal/sibling witnesses |
| S5 | pass | Independently executed packaged mt-rs GF10 client: 12/48-step registered endpoints and lower bounds, invalid/unreachable/range/cap checks |
| S6 | pass for Slice01 | Both compiler matrices, package/unpacked build, README client, source/CI/dependency inspection |

The README search block runs as rustdoc but uses the visible `# Ok` convention
instead of a copyable complete main wrapper. Coordinator and Luna already
identified the presentation issue and assign its wrapper to Slice02; it does
not change the checked API contract. GF11–14 still require the integrated
performance delivery and final-candidate replay. GF15–16 and Duncan's explicit
project acceptance remain outside this slice. Exhaustive small populations and
the musical specimen are bounded correctness evidence, not a proof over every
possible caller policy or a comparative model-performance claim.
