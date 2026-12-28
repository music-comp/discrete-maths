# D2 independent CDC verification

Reviewer: OpenAI GPT-6.1 Sol High (`sol02`). Local provider slice accepted for handoff; paired Arc02 composition and project acceptance remain separate.

Source `a9aa43126ba695fe7c2289e331c64f2a5840ec24`, tree `f706cf7a7ba8cec8add260b3ec794960b10f74a1`, parent `a5abb6477eceb0dcd3d783e467027eeee4c62a63`. The replay runner independently required a clean worktree and cloned the exact pin. Only the assigned module/export, logarithmic tests, README and release-test CI selection changed. Dependencies, version and lockfile did not change.

| Row | Verdict | Independent evidence |
|---|---|---|
| S1 | Accepted | `d-probe.rs`: 5,008 positive quantities including deterministic wide-range bit patterns; identity and adjacent-value sign/accuracy, 5,007 broad inverses, composition, scaling over binary exponents -900..900, and invalid domains. Smallest subnormal through maximum finite remain finite logarithmic distances. |
| S2 | Accepted | Signed reconstruction and exact-hit round trips over five bounded grids: 12-EDO, 31 divisions, non-octave periods 3, 1.5 and 2.7, with anchors 440, 0.125, 100, 1e-200 and 1e200. All normal finite binary-power registers -1022..1023 at 12 divisions; non-octave intermediate-overflow rescue; noncollapsed i32 endpoint indices. |
| S3 | Accepted | 40,975 enumeration queries across the five grids; expected neighbor chosen using a separate fixed full-width binary product accumulator. Correct 145→200, exact geometric ties between 1 and 4, adjacent floats, and scaled ties from the smallest subnormal through exponent 1021. Index, realized value and signed residual agree. |
| S4 | Accepted within documented limits | Invalid quantities/periods/counts, bounded extreme signed-index failures, explicit collapse errors, and exact extreme-anchor hits without a representable neighbor. Source review confirms the correction search has five iterations and no unbounded search. |
| S5 | Accepted | Both explicit compiler package replays passed formatting, warning-denied Clippy/docs, debug/release all-feature regression suites and doctests, packaging/verification, extracted provider build, 20 README doctests in a fresh client, dependency tree, and the independent public oracle. Generic provider has no musical policy or reverse dependency. |

The public value function documents floating approximation for non-binary powers. Nearest compares the realized represented neighbors exactly. A decision needing an unavailable neighbor reports a typed error; exact hits still detect coincident represented neighbors. This is the reviewed numerical boundary, not a promise of exact transcendental arithmetic or support beyond signed i32 indices.

## Reproduction

The reviewed Rust runner is `/private/tmp/overtones.8hLLskFt/build/debug/replay`; the independent client is `d-probe.rs` in this directory. These exact invocations both exited 0 with `OK provider a9aa43126ba695fe7c2289e331c64f2a5840ec24`:

```text
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/current RUSTUP_TOOLCHAIN=stable /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/sol/d-stable provider /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics /private/tmp/overtones.8hLLskFt/sol/d-probe.rs
env RUSTUP_HOME=/private/tmp/dmgroups.E4KfaAGP/rustup RUSTUP_TOOLCHAIN=1.91.0 /private/tmp/overtones.8hLLskFt/build/debug/replay /private/tmp/overtones.8hLLskFt/sol/d-msrv provider /Users/oubiwann/lab/music-comp/discrete-maths/.worktrees/feature-acoustics /private/tmp/overtones.8hLLskFt/sol/d-probe.rs
```

Effective stable: cargo 1.101.0 (6b5fa4792 2026-12-16), rustc 1.101.0 (4fe83d837 2026-12-22). Effective MSRV: cargo 1.91.0 (ea2d97820 2025-10-10), rustc 1.91.0 (f8297e351 2025-10-28). Replays used offline Cargo and separate target roots under the assigned scratch directory.

Stable archive SHA-256: `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`.

MSRV-produced archive SHA-256: `c8fb3dd0e9ad57fd3d649495de5f4f0246d0f33c1d4ed37439960bd57f70ffa6`. `compare-packages.rs` independently compared all extracted files recursively and found complete byte identity, including manifests, lockfile, sources, tests and docs; the archive container bytes differ.

Sol replay extraction: `/private/tmp/overtones.8hLLskFt/sol/d-stable/dist/music-comp-discrete-maths-0.1.0`. Coordinator selected the same-digest shared extraction `/private/tmp/overtones.8hLLskFt/d-stable/dist/music-comp-discrete-maths-0.1.0` for **both** M2 compiler runs. No source, planning or remote changes were made by this reviewer.

Findings requiring correction: none. Provider handoff approved; M2 and fresh composition review remain to do.
