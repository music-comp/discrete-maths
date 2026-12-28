# Project05 · CDC acceptance review

28 December 2026 · OpenAI Codex Sol, assigned CDC (`sol5accept`). The coordinator edited this return for readability. Luna wrote the composition client. I directed its adverse cases, reviewed the full source and independently ran it. I wrote the separate TL14 probe. I worked in my own scratch directory. The fresh reviewer verifies the project as a whole. TL17 belongs to Duncan.

## Candidate and method

I read the acceptance assignment at planning `24ff72e`, Project05 plan and TL01–17 ledger, both repository AGENTS, the three arc closing reports and retrospectives, D3 disposition, relevant actual callers, and CC's full source and provisional return. Live read-only checks confirmed release `5b3152b6b2e8106d32ba92b1be94a692fd15cd41`, tree `796a6f4c5c4c437537346570e693586a15bb00eb` and sibling D3 `7b48ba9fde71018741b0deab995296160a6f10f1`, tree `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82`.

I ran the clients offline with separate manifests, lockfiles and target directories on Rust 1.101.0 and 1.91.0 against the corresponding unpacked packages. The durable [suite](suite.rs) stages the checks for replay.

| Package / compiler | CC debug | CC release | TL14 debug | TL14 release |
|---|---|---|---|---|
| stable / 1.101.0 | pass | pass | pass | pass |
| msrv / 1.91.0 | pass | pass | pass | pass |

All eight runs passed after CC’s final witness-to-goal change. The final client SHA-256 was `7ada0434829b17e5a8da12cdeb1d67f829746a3741bc815e9bb710a79ccca8cc`.

## Composition result

No remaining finding in this bounded client. The two-rank triangle checks literal interleaved state traces, source-indexed inverse offsets, projection and zero/two/four-lap finite identities with distinct integer shifts. The action is generated from the computed one-lap permutation. Its checked complete transporter result is applied through `induced`, mapped through the destination fibre, and checked against the registered trace goal passed to search. A separate three-rank example checks the noncommuting comparison `[1,2,0]`, applies it to the actual B arrival and recovers A. Representative and rank-frame changes reconstruct the original step. Returned search edges replay through the checked step and the complete goal requires six moves. The finite goal takes zero.

Review feedback strengthened the initial draft's generic error assertions and added four laps and overflow through the actual search. Final assertions distinguish valid empty transporters from invalid points, mismatched path endpoints, blocked directions, excluded intermediate states, invalid endpoint payload, discovery exhaustion, permitted arithmetic overflow, and minimum-offset inverse failure. A blocked overflowing direction returns `None`. Allowing it returns `SearchError::IntegerLift(Overflow)`, so arithmetic failure is not promoted to proved unreachability. One invalid trace-start assertion remains generic because the specific validation-order matrices belong to the broader provider tests.

## TL14 · justified no-op

The actual release callers are `src/traversal/transposition.rs:126` (`PeriodicScale::rank`) and `:193` (`map_validated`). They require exact integer membership, align arbitrary registered origins, decompose and reconstruct in `i128`, narrow to an `i64` destination, and return a **relative** ambient-period carry. Membership, incompatible period/cardinality and integer overflow are distinct failure boundaries.

The actual D3 callers are `src/logarithmic.rs:462` (`PeriodicGrid::decompose`), `:467` (`realised`) and `:522` (`nearest`). They decompose a flattened index around fixed ratio-one degree zero, use a public `i32` index and wider virtual neighbours, realize positive finite `f64` levels, and report an **absolute** period relative to the fixed anchor. Invalid ratios/periods, unrepresentable levels, coincident neighbours and out-of-domain winning indices are different errors from exact membership or integer destination overflow.

[The D3 probe](d3-check.rs) checks the five signed seams at size four, reconstruction, changed origins, invalid membership, empty collections, i64 endpoints and overflow. At i32 endpoints ordinary octave levels are unrepresentable while levels with a period just above unity remain finite. Invalid grid sizes, periods and quantities receive distinct errors. Both callers already reuse standard `div_euclid`/`rem_euclid`. A shared checked helper would not supply a duplicated complete law or error contract. Keep the current operations. TL14 can record this reconciled no-op at the two pins above.

The portable probe imports adjacent `logarithmic.rs`, copied byte-for-byte from D3. Both copy and source SHA-256 are `06c7b216972938346f13c2d17643985efae28295afffcc21825ae5376f03352b`. This is an explicit two-pin comparison. It does not claim that acoustics is part of the release candidate.

## Evidence limits and handoff

The synthetic client supplements the full three matrices, score replay, archive provenance and downstream control assigned to the coordinator and fresh reviewer. I do not claim to have rerun those larger checks here or to have independently accepted my own TL14 fixture. The fresh reviewer must rerun that fixture, the final CC client and all three matrices against the assembled records. Retain TL17 for Duncan and later combined-acoustics validation for the future integration owner. No publication, migration, branch integration or version change follows from this review.
