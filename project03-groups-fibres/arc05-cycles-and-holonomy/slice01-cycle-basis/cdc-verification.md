# Slice01 independent CDC verification

Author: Sol High CDC `/root/sol_cycles`, 27 December 2026. Default two-contributor review; CC implemented, this context reviewed independently. Assignment: Arc05 `slice01-cycle-basis/cc-prompt.md` at planning `bc98b80`. Candidate: `9650d59878008cd2d9f10ef606453260025c14fe`, tree `cf41c7018cec47eadfc872619dce90ec4de8444f`, parent `9bcd2ff71f0ebdfd28ab15d5b5e5ef4926fe7065`.

**Verdict: pass for local Slice01 acceptance.** All six ledger rows are independently reproduced. No unresolved finding or scope amendment is required. This is not Arc05 composition, project acceptance or publication.

I inspected the complete five-file diff, issued prompt, slice plan and ledger, Project03 GF07–09, Arc04 retrospectives and `cc1.md`. The intake readback correctly separates rooted words from integral counts. Source uses petgraph Bfs on the borrowed CSR, retaining one visit map across components; custom code records discovery parents and solves signed tree flows. No new dependency, alternate adjacency, recursion or dense cycle matrix was introduced. Existing graph methods are unchanged.

| Row | Independently reproduced evidence |
|---|---|
| S1 | Separate queue-based reference agrees on exact roots, component membership, parent discovery order and chords for every simple graph through five vertices and every preferred root; empty, invalid-root, disconnected and isolated cases pass. |
| S2 | Exact rooted walks, shared stems, positive chord orientation and unit non-tree coefficients agree for 8,563 generators. GF07 checks all 373 generators under each of two distinct catalogue forests. |
| S3 | Empty, backtracked, repeated and reversed walks agree with explicit edge arithmetic; bad vertices, loops, nonedges, unclosed paths, wrong vector lengths and noncirculations reject. Boundary sign and i64 minimum are checked against i128 arithmetic. |
| S4 | Explicit cycle-column sums agree on 82,148 integral coefficient tuples and 4,374 extreme tuples. The K2,4 `[MAX,MAX,-MAX]` case accepts final cancellation; genuinely out-of-range output rejects. |
| S5 | Full inherited debug/release suites and the 30,000-vertex iterative test pass on both compilers. Inspection confirms O(V+E) stored basis data and on-demand walks. |
| S6 | Both compiler/package matrices pass, including rustfmt, warning-denied Clippy/docs, full all-feature debug/release suites, package verification, unpacked build, archive/source byte checks, 25 packaged README examples and catalogue GF07. |

Reproduction used `/private/tmp/dmcycles.ZZvUqXl0/checked1` and the Rust helpers `matrix1.rs`, `catalogue1.rs`, plus this review's `sol/s1/independent.rs` in the same scratch root. For each `RUSTUP_HOME` (`/private/tmp/dmgroups.E4KfaAGP/current`, stable 1.101.0; `/private/tmp/dmgroups.E4KfaAGP/rustup`, 1.91.0), I ran `matrix1 checked1 sol/s1/{stable,msrv} mt catalogue1.rs` with absolute paths, then installed the independent source as the generated client's `src/bin/independent.rs` and ran `cargo run --locked --offline --bin independent`. Both matrices and both independent clients exited zero. Retain these Rust sources with slice artifacts; no logs are needed to replay the checks.

Each oracle reports 6,506 graph/root cases, 8,563 cycles, 82,148 integral tuples and 4,374 extreme tuples. Catalogue roots 27 and 71 each yield 227 tree edges and 373 coordinates; signed-turn histograms are respectively `{-1:2,0:315,1:56}` and `{-1:6,0:327,1:40}`. Both reconstruct independently summed combinations and repeated/reversed archived walks. The graph identity remains borrowed. The next slice must still establish noncommuting transport and frame invariance; this slice claims only the integral-cycle capability.
