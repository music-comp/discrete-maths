# CC Luna · Slice02 intake

Accepted source 6dc7766076ff6163e7202d4c8d27982e9f541510, clean dedicated candidate. Exclusive ownership of examples/four_returns/**, Cargo.toml, README.md and CI only. No remote, planning, core, dependency or version changes.

Read the issued Slice02 prompt, both AGENTS, Slice02 and Arc06 plans and ledgers, all three Arc05 retrospectives, original instruction score, required Project03 sections and GF10–14. Read the README from the dyad walkthrough to the end, the public definitions and examples for the group, scale, fibre, transport, cycle and search APIs, manifest and CI. Applied collaboration-framework 3.2 and rust-guidelines 2.0. Read original design as provenance only; archived non-Rust helpers are not active.

Rust intake probe queried all 228 catalogue rows, 228 distinct ascending sets, 456 seed projections, all 49 transcript tuples, and the 698-byte MIDI input. Width, uniqueness, class projections, ordering and range checks passed, zero failures. No unresolved input conflicts.

Contract readback
- Derive the opening via the actual T/I witness and generate both four-state successor families from the supplied seeds, preserving voice slots modulo a common octave.
- Construct the full common-tone and fixed-index connections. Carry the two base routes from the same opening, classify fundamental returns and compare frames using the signed displacement prediction.
- Search full registered states with a bounded ascending policy. Prove the 12-step lower bound, then separately replay the archived base lap four times and compare all physical tuples.
- Ship the example, exact inputs, musician-facing guide and CI/package additions. Independent package, mt-rs and MIDI semantic checks belong to the coordinator.

## Implementation handoff

Commit 9c5ac78a19640b1cc5a3d558245a2349b178c81c
Tree 4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c

Inventory
- examples/four_returns/catalogue.rs parses and validates the 228 rows, builds the T/I action and witness, generates two successor families and obtains the search endpoints from the section and torsor. Shared global IDs are eight per row, with four per family.
- examples/four_returns/main.rs constructs the complete graph and checked connection, compares the two midpoint routes, checks all fundamental returns against signed displacement, changes frames, searches full registered tuples and replays the recorded base lap four times.
- catalogue.txt, walk.txt and Four-returns.mid are byte-identical to the supplied inputs, checked with cmp. The transcript parser retains labels and spelling text. No spelling or MIDI generation is claimed.
- README.md adds the connected guide and original credit, links the MIDI and transcript, names the catalogue source and pin, and wraps the Slice01 snippet in a visible main.
- Cargo.toml extends only the package allowlist. CI adds the example run while retaining all gates. No dependency, feature, version, core or reverse-dependency changes.

Behavior evidence
- T/I order 24, opening orbit 12, stabilizer 2. The witness maps representative {0,2,5,7} to the opening. The section and C4 torsor supply the opening and scalar successor.
- 456 seed projections and 1,824 finite representatives. Graph connected with 600 edges. All 9,600 directed representative carries have a unique same-family match and reverse correctly.
- Midpoint forward [48,56,65,71], reverse [47,53,60,68]. One target scalar step connects them. The finite lift, walk and comparison agree.
- 227 tree edges and 373 fundamental walks. All signed sums are divisible by 12, with the predicted successor offsets modulo four. Common-tone group order 4, fixed-index order 1. Tree maps become identity after reframing and the rooted loop maps and subgroup agree.
- Registered search uses MIDI 0..=127, ascending distinct physical slots, common-octave agreement and a 1,000,000-state ceiling. Checks cover equal endpoints, blocked reachability, a one-state budget error and an out-of-range endpoint. The found route has 12 productive moves and attains the 2+2+5+3 lower bound; base distance is zero.
- Replayed the first lap's base destinations four times through physical carry and finite lift. All 49 tuples and labels match the transcript, bass C D G A C, final [60,67,74,81]. Each lap agrees with the scalar shift and finite return map.

Verification
- Both compiler homes current and rustup/1.91.0, with offline locked Cargo and target-stable/target-191 under the temporary root. All requested commands passed with exit 0: cargo fmt --all -- --check; cargo clippy --locked --offline --all-targets --all-features -- -D warnings; cargo test --locked --offline --all-features; cargo test --locked --offline --release --test search; cargo run --locked --offline --example four_returns; RUSTDOCFLAGS="-D warnings" cargo doc --locked --offline --no-deps --all-features.
- Initial compilation caught an invalid conversion and moved permutation. Both corrected. A 1.91 Clippy finding on a cloned one-element slice was corrected before the final gates. git diff --cached --check passed. Scoped commit is clean.
- Independent package inspection, unpacked clients, mt-rs comparisons and strict MIDI semantic verification remain with the coordinator and reviewer. Byte equality alone does not establish MIDI semantics.

Proposed Slice02 dispositions
- S1 proposed done. Full catalogue validation and T/I action with actual witness feed the selected opening.
- S2 proposed done. Separate successor families, section and torsor, complete graph and physical midpoint carry checked.
- S3 proposed done. All fundamental maps, signed offsets, fixed-index comparison and tree reframing checked.
- S4 proposed done. Registered shortest search and distinct four-lap replay checked against the supplied transcript.
- S5 proposed done for source documentation and provenance. Independent README execution and MIDI semantic checks remain open for review.
- S6 proposed done for source CI and allowlist. Independent unpacked package and client checks remain open for review.

Proposed GF dispositions
- GF10 and GF11 supported by the search and connected performance assertions, subject to independent musical and MIDI checks.
- GF12–14 supported by the source guide, unchanged dependencies and direct petgraph traversal. Package, external clients and full independent provenance review remain required.
- GF15–16 deferred to project acceptance.

Slice-to-arc bubble-up
The public APIs compose without core changes. The example keeps physical voice slots, finite IDs and full registered tuples distinct. The shortest route is an independent witness and the archived base route defines the composition. No release or project acceptance is proposed. Await independent review of the exact pin.

## Integration and scope · 27 December 2026

[Independent verification](cdc-verification.md) · [Review retrospective](cdc-retrospective.md) · [Reproduction, counts and clients](artifacts/README.md)

Accepted S1–S6. After independent acceptance the coordinator fast-forwarded the release from `6dc7766076ff6163e7202d4c8d27982e9f541510` to `9c5ac78a19640b1cc5a3d558245a2349b178c81c`, tree `4ea2b93ae2221a6b2ed2dc4a7741196bcdfe539c`. The T/I witness produces the index used by the family section and the relative four-cycle action. Its origin and successor supply the two state IDs for the registered search. The same state numbering supports the coarser projection over the 228 chords. The common-tone lift and ordered physical carry agree at every step. The transcript supplies the chosen base lap and expected ordered pitches. The spelling column is preserved, with no new spelling algorithm claimed.

The coordinator independently reran the source, archive, MIDI and public clients on both compilers. The performance printed identical output from both source trees and both packages. All 49 registered rows matched the transcript. The preserved Rust reader matched 13 attacks and releases per part. Two independent calculations agree on 30,988 shortest ascents to the successor and 280,523,624,524,772,987,585 to the common octave. The separate registered probe and the 480,384 small-graph comparisons also passed on both packages.

The archived [first-slice matrix](../slice01-lifted-search/artifacts/matrix.rs) supports the performance configuration. The second slice adds the independent registered client, a Rust counting client and a downstream workspace checker. Original inputs live in the crate and in their credited planning sources. No correctness finding remains for arc review. GF10–14 have local evidence for project acceptance. No project disposition is implied.
