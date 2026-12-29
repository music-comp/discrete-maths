# Package and reader review · 29 December 2026

Reviewed `28aeffdc579b7c5827b76eccc703310646261587`, tree `b80ae7dfd13114185df9f442051c71ba59672231`. Scope is the single library on release/0.2.x. The [hosted 2/2 pass](https://github.com/music-comp/discrete-maths/actions/runs/52577029471) covers `39fe0a5`, the public source pin in both reader projects. The new documentation and Cargo include changes are local.

On Apple Silicon the [Project04 replay procedure](../../../project04-acoustics/arc04-exact-interval-arithmetic/artifacts/replay.md) ran in provider mode without the optional probe. Clean detached clones passed format, warning-denied Clippy, all-feature debug and release suites, warning-denied rustdoc, locked package list and verification, build of the extracted package and external README doctest.

| Rust | SHA-256 of music-comp-discrete-maths-0.2.0.crate |
|---|---|
| 1.91.0 | `576fbed5eff339bb9b45ad15b04696baaeec1aaa6cf1b24f0afc12718e6a73c3` |
| 1.95.0 | `12c05a0ea52efedc0ef8131c82421e2371f9f7ca3d17028823c7f5176ebfad5b` |

Recursive comparison found identical extracted files. The package contains both guides, README, licence, attribution and the complete Four Returns program and assets. The paired [reader check](https://github.com/music-comp/mt-rs/blob/planning/project08-discrete-maths-migration/arc08-release-documentation/artifacts/reader.rs) used the extracted library and its Markdown on each compiler. All 14 programs compiled and ran, including twelve advanced programs. The cycle's stdout matched the guide. The downward variation started at A3 and ended at C3. No mt-rs dependency was used by this client.

The CI, crates.io, docs.rs, MIT and labelled coverage snapshot badge images all returned SVGs. Both avatar URLs returned PNGs. The 89.76% figure is the documented [39fe0a5 measurement](../../../project04-acoustics/arc04-exact-interval-arithmetic/artifacts/replay.md). Recheck the two new document URLs and package rendering after delivery. Until then, the published crate is still the previous version.
