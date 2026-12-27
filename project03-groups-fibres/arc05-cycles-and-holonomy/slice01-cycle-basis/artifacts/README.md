# Signed cycles in the OTH graph

[Arc05](../../arc-plan.md) · [Catalogue client](catalogue1.rs) · [Independent oracle](independent.rs) · [Test runner](matrix1.rs)

A spanning tree connects every vertex without a loop. Each extra edge gives one fundamental circuit. Graph theory calls that **edge** a chord. A musical chord in this example is a **vertex**.

For 228 connected pitch sets and 600 edges, the tree uses 227 edges. Each of the other 373 gets its own walk. Start at the tree root, go to the lower-index endpoint, cross the extra edge towards the higher index, then return to the root. Shared sections of the paths out and back cancel in the signed counts and remain present in the ordered walk.

The edge vector of each walk has +1 at its own extra edge and zero at the other 372. This gives independence over the integers. For any circulation, subtract the linear combination given by its non-tree coefficients. The difference has zero boundary and lives on a tree. Every leaf must have zero flow on its incident edge. Removing leaves in succession proves the difference vanishes. The implementation uses the same idea to reconstruct the edge vector without storing a dense matrix.

## Two trees from one graph

The client uses the first 13 registered rows from [Four Returns](../../../../artifacts/four-returns/README.md) and the actual mt-rs catalogue order. It recomputes each generator's total signed semitone displacement from the pitch classes lost and gained. The table divides the result by 12. The orientation convention is increasing catalogue ID on each extra edge.

| Root | −1 turn | 0 turns | +1 turn | Total |
|---|---:|---:|---:|---:|
| Opening, vertex 27 | 2 | 315 | 56 | 373 |
| Midpoint, vertex 71 | 6 | 327 | 40 | 373 |

So even the number of nonzero generators depends on the tree. In either basis the score's first lap has just two nonzero coordinates. Going round four times and then retracing one lap triples the original signed vector. These figures describe basis coordinates, not frequencies of chords in music.

The oracle independently compares the petgraph-based implementation with explicit small reference graphs and direct sums of signed edge columns. The catalogue client checks each unit vector, a signed mixture of all generators, repeated walks, both trees and disconnected cases.

## Replay

Run these direct commands from this directory. Use absolute paths for a clean SOURCE at `9650d59878008cd2d9f10ef606453260025c14fe`, a clean MT export of mt-rs `99dfc2d3467dce4cdadc79dd3065912e9bc434d5` (0.8.0), an existing scratch TMP directory and a fresh OUT directory per toolchain. Run once with Rust 1.91.0 and once with 1.101.0. Cargo needs cached dependencies, Clippy and rustfmt. The runner reads [walk.txt](walk.txt) next to the catalogue source. This file matches the [archived walk](../../../../artifacts/four-returns/walk.txt) byte for byte.

```text
rustc --edition 2024 matrix1.rs -o TMP/matrix1
TMP/matrix1 SOURCE OUT MT catalogue1.rs
mkdir -p OUT/client/src/bin
cp independent.rs OUT/client/src/bin/
cargo run --manifest-path OUT/client/Cargo.toml --locked --offline --bin independent
```

The matrix checks formatting, locked lint and tests, release tests, docs, package contents, unpacked build, external README examples and the actual catalogue. Only the comparison client needs mt-rs.
