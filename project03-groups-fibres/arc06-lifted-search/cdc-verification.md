# Arc06 independent composition verification

**Verdict: accepted locally; A1–A5 pass.** Fresh Sol High reviewer
`/root/sol_search_gate`, 27 December 2026. Reviewed the complete assembled delta
from Arc05 `b89813004f74d7bc9545d4ac2ac99f9d99b31c78` through Slice01
`6dc7766076ff6163e7202d4c8d27982e9f541510` to Slice02
`9c5ac78a19640b1cc5a3d558245a2349b178c81c`, tree
`4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c`. I authored neither implementation
nor either slice design/acceptance. No blocking correctness, composition,
distribution or scope finding remains.

## Scope and integration

Read both AGENTS, Project03 and Arc06 plans/ledgers, both child assignments and
accepted records, Arc05 retrospectives, public surrounding APIs, the complete
search and performance source deltas, README/CI/manifest changes and full
catalogue/transcript populations through independent Rust clients. Applied
collaboration-framework 3.2.0, rust-guidelines 2.0.0 and the change-review/arc-close
methods. Source and canonical release HEAD/tree were checked directly; both the
detached review checkout and release worktree remained clean. Release is two
local commits ahead of its remote; no remote action was performed.

Slice01 planning close is `a2a1cfb13d6ee56fcf203dbc3a83f25c3b4c4435`; Slice02
assignment is `39ff3a1` and accepted close is
`f4644f56833fccd394598f2ae1fcf240855e0dd8`. The latter is the verified isolated
planning HEAD. Both child ledgers retain all six rows marked done with attributed
verification and delivery links. The assigned two slices account for the arc's
whole capability; no promised component silently disappeared.

The data flow composes: the checked T/I action's witness supplies the opening
row; the selected family section and C4 action supply start/goal IDs; those IDs
feed the complete catalogue connection, midpoint comparison, cycles, frame,
search and replay. The four-state family torsor remains separate from the
eight-state pitch-set fibre. Physical voice slots and common-octave equivalence
are retained. Search computes a witness; performance independently repeats the
archived first lap's base destinations and uses stored tuples only as oracles.

## Personally reproduced final-pin evidence

Executed the inspected Rust `matrix-final` against clean `checked2`, using all
absolute source/output/mt/client paths, with outputs exclusively in `arc/stable`
and `arc/msrv`. RUSTUP_HOME values were `/private/tmp/dmgroups.E4KfaAGP/current`
and `/private/tmp/dmgroups.E4KfaAGP/rustup`; Cargo reported 1.101.0 and 1.91.0.
Both processes exited zero. Logs: `stable-matrix.log`, `msrv-matrix.log`.

Both passed fmt, locked all-target/all-feature Clippy with warnings denied,
all-feature debug and full release tests (83 ordinary plus 31 rustdoc checks
per profile), warning-free docs, package listing/verification, unpacked build
away from source and all 27 external README blocks. Source and unpacked
performance outputs match exactly (563 bytes). The archive contains both example
Rust modules, catalogue, transcript and original MIDI, with unchanged notices
and no new dependency or feature. CI retains both compilers/release branch,
search release tests and package checks, and runs the performance example.

The external packaged mt-rs 0.8.0 client checks 228 sets, 600 edges, 9,600 directed
lifts per rule, two rooted signed-cycle/frame comparisons, both literal midpoint
arrivals and all 49 registered tuples. It reaches the exact 12- and 48-move
targets, and separately finds a 12-move route avoiding the recorded first lap's
intermediate chords. Invalid, unreachable, range, directional and cap cases
pass. Cargo tree retains one patched provider and the one-way mt-rs dependency.

The matrix compares all three packaged inputs byte-for-byte to supplied originals
and runs the inspected external Rust MIDI reader. Both runs check channel/pitch
attack times against changed transcript voices, one active pitch per part,
matching releases, final silence and 68*480-tick track length. Each reports
13 attacks per part, all matched. Exact original bytes additionally preserve
the original release timing and metadata. No acoustic/listening claim follows.

The original pre-pin `arc-probe.rs` (blob
`6e732ac047bdc013dce219756da4ae133d84575b`) was first run only against this final
package, unchanged, on both compilers. Logs: `stable-arc-probe.log` and
`msrv-arc-probe.log`. Its nonconsecutive-ID two-sheet triangle needs six
clockwise registered moves over two laps, versus zero finite moves; exact and
one-short caps, validation precedence, bounded exhaustion, full-pair identity,
deterministic diamond and immediate first-goal stop all pass.

The probe independently builds 1,824 representatives and all directed maps from
the supplied catalogue with direct pitch arithmetic. Its monotone coordinate DP
uses neither graph BFS nor connection labels/ranks to count shortest ascents:

| Target | Moves | Shortest ascents | DP states |
|---|---:|---:|---:|
| `[50,57,67,72]` | 12 | 30,988 | 108 |
| `[60,67,74,81]` | 48 | 280,523,624,524,772,987,585 | 792 |

Both public API paths attain the independent displacement lower bound with one
+1 voice per step, exact endpoint, projection and rank. Both base distances are
zero; the octave endpoint also has the starting finite ID. Checked `u128`
addition prevents silent count overflow. The separate `count.rs` mt-rs-only
exhaustive 12-move enumeration and directed-base DP independently agree on both
counts; its logs are `stable-count.log` and `msrv-count.log`.

Reran the unchanged Slice01 independent `independent.rs` as an external binary
against each final unpacked package: **466,560 finite and 13,824 augmented exact
comparisons pass** per compiler. Logs: `stable-independent.log` and
`msrv-independent.log`. Freely varied edge labels include nontrivial loop sheet
changes, complementing the implementation tests' parity-gradient labels.

## Arc ledger disposition

| Row | Verdict | Composition evidence |
|---|---|---|
| A1 | pass | Both independently accepted children, complete combined delta, all child ledger rows and connected pipeline checked at integrated pin |
| A2 | pass | Same finite/augmented engine, typed failures and full keys; tiny registered-return probe and both exhaustive oracle populations pass; petgraph BFS owns traversal over the implicit adapter |
| A3 | pass | Actual catalogue reaches `[50,57,67,72]` in 12 semitone ascents; independent lower bound and 30,988-path DP, exact endpoint/rank/projection and zero base distance |
| A4 | pass | Witness-derived opening feeds both families/routes/frame/holonomy/search; same connection replays 49 tuples, bass C D G A C, final `[60,67,74,81]`; original MIDI has 13 matched attacks/releases per voice |
| A5 | pass | Both full compiler/package matrices, archive inspection, external README/performance/mt-rs/MIDI clients, preserved credit/relative link, unchanged dependency direction and provenance |

The minimal registered triangle demonstrates why base-only or finite-only BFS
cannot meet the augmented contract. The implementation reuses petgraph BFS;
custom code supplies ordered key interning, actual transport neighbours, policy,
resource checks and parent recovery without an eager product graph or recursive
search. No dependency gap, contract ambiguity or corrective implementation is
required. Preserve the independently labelled loop witness when future search
tests change, as recommended by the Slice02 retrospective.

This is the fresh local Arc06 composition gate and a successful GF10–14 rehearsal,
not project closure. GF15–16, full project replay and Duncan's explicit acceptance
remain separate. Hosted CI, push, release/versioning and publication were neither
performed nor inferred. Conclusions are bounded by the declared API policies,
exhaustive small populations and this musical specimen. Canonical record
integration and the arc retrospective remain the coordinator's work.
