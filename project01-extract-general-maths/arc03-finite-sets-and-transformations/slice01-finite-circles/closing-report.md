# Finite circles, actions and searches · Local acceptance

[Assignment](cc-prompt.md) · [Ledger](ledger.md) · [Independent review](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

Sophie accepted S01–S05 after CDC's independent decision. Provider `b6241fabca5f9e50694f16feadda222c49e129ab`, mt-rs `abd53eab409beec4a2286da0177a7af9ea616a05`. Each assignment shared across two plans has a single delivery and one joint decision. The records below preserve CC's proposed status at handoff. Temporary file and log names in the contributor records refer to private scratch. The committed source and tests are the delivered change.

## Manager verification

Sophie repeated the provider's seven checks on stable 1.95.0 and exact 1.91.0 from the committed tree. Formatting, Clippy and docs with warnings denied, locked debug and release suites, package list and verified package all passed. Each toolchain built all nine README clients externally from its own extraction. The clock checks covered 89,440 ordered pairs and 30 extreme cases. SHA-256 of the standalone archives, in toolchain order, was `22586e87c71f70730b04e1e5eddec24f472e010b1d00cbf1470c341b4acef3aa` and `1ec3ef49bddff0c7a835b288192da6e198ea5e735b12a8b9ff4bc7d2120fa769`. Compare shipped input bytes rather than expecting different Cargo versions to emit identical archives.

The [independent client](artifacts/finite-client.rs) checks all 4,096 pitch masks and 224 classes, 245,025 ordered quartet exchanges, 21,844 template/target comparisons on periods 1 through 7, a 16-pulse pattern and sparse extremes. To repeat, build each package with the commands below in CC's report, use a new edition-2024 Cargo binary with only music-comp-discrete-maths as a path dependency on the extracted directory, put the client at src/main.rs and run cargo run. Tests assume neither mt-rs nor equal musical labels.

A translation preserves the complete list of offset vectors over candidate starts. A tie on the vector changes only the start, so zeroing after selection yields the same shape. Only the original and its reflection need normalising for prime form. A repeated rotation similarly implies a return to the original word by cancellation. This justifies the stop rule for first distinct rotations. Orbit output can still grow with the period. The consumer remains responsible for spelling, ordering of voices and one-semitone legality.



## Contributor evidence

### CC intake · Project01 Arc03 Slice01

CC GPT-6 Luna High, under Sophie's Autonomous Mode assignment. Scope is the
provider patch only. The original prompt and additive iteration01 were read
from the planning worktree, together with both Arc03 plans and ledgers, project
delivery sections and Arc02 closes. The mt planning AGENTS, source instructions
and relevant Make, CLAUDE, workflow and Cargo files were checked. Collaboration
framework, Rust guidelines, testing and work-verification skills and relevant
routes informed the implementation and evidence. No planning or source
checkout writes, index changes, commits or remote actions.

Provider release/0.1.x 26ec9b1324bb46d7b75e04ee8e090bcf60278e9c and
adopter release/0.8.x abd53eab409beec4a2286da0177a7af9ea616a05 were
clean at intake. Source exports are under this private directory. The
unmodified 0.7.3 reference is 2439924a2d72de38eea56ecb2ddf2ac9eab7b3ef.
Source read includes set_class, quintal group, orbit, modes, base_space and
types, chord and scale, their tests, provider cyclic and sequence, README,
NOTICE and licenses. The historical 20c9f2a chord and scale sources supply
direct earlier arithmetic witnesses. Set-class normal ordering, group and
template operations are later mt-rs witnesses. The current source history
identifies Duncan McGreggor for the pinned set_class, group, modes,
base_space, types and chord revisions. Original MIT notices remain intact.

Contract readback sent to Sophie before edits. Provide one sparse positive-
period set representation and signed T/I actions, deterministic normal order,
zero-based prime, folded unordered counts, sorted distinct orbit, lazy
translated containment and rooted steps, distinct rotations. The supplement
adds lazy fixed-size combinations and allocation-free exchange on validated
sorted slices, with period checks on the set method. Graph legality, labels,
spelling, wire formats and all musical policy remain with mt-rs.

### CC proposed close · Project01 Arc03 Slice01

Delivery is proposed for independent review. Combined patch (`provider.patch` in scratch)
applies to 26ec9b1. No source checkout or index was changed.

| Row | Proposed disposition | Evidence |
|---|---|---|
| S01 | Done | Six scoped paths, no dependency or version changes. NOTICE retains both MIT notices and attributes current and historical witnesses. Source and package list include the new module and tests. |
| S02 | Done | Independent 4,096-set oracle covers normal order, prime over all 98,304 actions, folded counts and sorted distinct orbits. Sparse extremes, empty, singleton, ties, antipodes, odd/even periods and i64 limits pass. |
| S03 | Done | Rotation, rooted repeats, mismatched periods, symmetric roots and empty targets pass. Independent bitmask order checks for bounds 0–8 and sizes 0–5; 495 quartets at bound 12. Exchange checks reversed, equal, multiple, length, malformed and differing periods. |
| S04 | Done | Separate external client against a clean applied source archive and packaged extracted crate compared 4,096 sets and 98,304 actions with actual unmodified mt-rs 0.7.3, plus 495 quartets and a rhythm case. Both passed. See client-source.log and client-package.log. |
| S05 | Done | Stable and 1.91.0 fmt, denied Clippy and docs, locked debug and release tests, package list and package verification passed. See stable-gates-final.log and msrv-gates.log. Patch application and whitespace checks passed. Independent acceptance remains with CDC. |

Exact gate commands used, with private CARGO_HOME and CARGO_TARGET_DIR and
CARGO_NET_OFFLINE=true. MSRV PATH selected the existing isolated 1.91.0
toolchain binaries. The logs include shell traces.

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo test --locked --release --test cyclic --test sequence --test finite
RUSTDOCFLAGS='-D warnings' cargo doc --locked --no-deps --all-features
cargo package --locked --list
cargo package --locked
cargo run --manifest-path "$S/client/Cargo.toml"
cargo run --locked --manifest-path "$S/client/Cargo.toml"
```

The client manifest first points to apply-check and then to the stable
package extraction. It uses the immutable 0.7.3 mt-rs export. The client and
all build outputs reside under this private directory. Stable and MSRV
logs each show 1 unit, 20 integration and 10 documentation tests in the
debug run, and 20 release integration tests.

Early attempts found a test comparing Results instead of sets, a Clippy
clone warning and an extra documentation fence. Each was fixed and the
full gates rerun. An initial failing gate log is retained as
stable-gates.log. The original draft README wording was clarified to say
the orbit of the empty set. Search and orbit enumeration may scale with
period; no period-sized allocation is required for individual actions,
normal order or prime. Generic exchange assumes a common ambient domain
and rejects noncanonical slices. No graph, notation or musical legality
policy has moved into the provider.
