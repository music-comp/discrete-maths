# Slice01 · Complete transporter query

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S1 | Return all acting elements in group order | Compare exact borrowed identities with literal scans including repeated induced images, generator ordering, an identity-only group and first witness parity. | correctness-grade | DM-07 | open | | |
| S2 | Validate before iteration | Exercise source and target errors in order, zero points, isolated points, disconnected orbits, empty result and existing witness errors. | correctness-grade | TL06 | open | | |
| S3 | Cosets agree in the correct product order | Check all nine S₄ pairing queries, 24 elements, kernel four, image six, eight results each, diagonal and both cosets for every witness. Exhibit a wrong-side failure. | correctness-grade | TL05 | open | | |
| S4 | Complete T/I queries match arithmetic | Compare the full list for each of 51,984 pairs, multiplicities, 14 orbits, opening reversal and preservation of prior tests. | correctness-grade | TL07 | open | | |
| S5 | API and examples are usable | Document order, validation, multiplicity, costs and borrowing. Execute dyad pairing and unreachable examples through the public package, preserve existing APIs and dependencies. | serious | TL15 | open | | |
| S6 | Supported checks pass | Run both toolchains, formatting, warning-denied lint and docs, debug and release, archive and consumer tests. | serious | TL15 | open | | |
