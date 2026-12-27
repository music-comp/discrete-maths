# Arc03 · What lives above a chord?

**Closed locally on 27 December 2026.** [Independent verification](cdc-verification.md) · [Ledger](ledger.md) · [Retrospective](cdc-retrospective.md) · [Slice disposition](slice01-projections-and-torsors/closing-report.md)

[Where Is One?](slice01-projections-and-torsors/artifacts/README.md) gives the musical answer. Move the origin and the numbers change while all four lines repeat. Switch the family at matched bass and the change becomes audible in the two upper lines. [Play the quartet](slice01-projections-and-torsors/artifacts/where-is-one.mid).

## Composition

- **A1** · The [reviewed slice](slice01-projections-and-torsors/cdc-verification.md) passed S1–S6 after one test-only correction. The fast-forward from e1fee0f retains both implementation commits. The integrated source is `1e9b57e9ffb20c70e7bbccee7f160e657bbe03ff` with tree `c340a164c4c2726898935636e1c626fc4ef9ad5a`. The new public `fibre` module builds on FiniteAction. Projection retains the numbered states, Section selects one over each base point and Torsor validates unique motion on a chosen fibre.
- **A2** · From [mt-rs 0.8.0](https://github.com/music-comp/mt-rs/tree/99dfc2d3467dce4cdadc79dd3065912e9bc434d5), the [catalogue client](slice01-projections-and-torsors/artifacts/catalogue.rs) recovered 228 sets with eight states each and 456 family fibres with four each. It checked common versus individual octave changes and the sign of quartal predecessor indexing. The two midpoint lifts in *Four Returns* differ by +1 successor step and by +3 on the reverse trip in the quotient.
- **A3** · The package reconstructed 7,296 within-family motions and 29,184 choices of origin, including the original state as origin. Independent S₃ tests detect reversing composition. The eight states split into two orbits under scalar moves alone. The [separate experiment](slice01-projections-and-torsors/artifacts/pair.rs) checks 912 matched-bass pairs and all 14,592 ordered motions after explicitly adjoining a commuting family switch. The [listening guide](slice01-projections-and-torsors/artifacts/README.md#a-second-action-on-all-eight-states) explains the distinction between C₄ × C₂ and the earlier D₄ relabellings.
- **A4** · On each of Rust 1.91.0 and stable 1.101.0 the [package runner](slice01-projections-and-torsors/artifacts/matrix.rs) passed 92 tests in each profile and 23 external README examples, with clean formatting, Clippy, docs, packaging and client checks. Stable passed 1,131 mt-rs tests with the unpacked candidate substituted in a disposable workspace. Neither repository needs a new dependency for this feature.

## Bubble-up to Project03

GF04 has local evidence. Keep it open for the final project candidate and repeat the checks there. The matched-bass action is an optional example of how additional structure changes a fibre. It does not select a transport between different chords or settle a question of musical perception. No pending correctness fixes. The [earlier CI run](https://github.com/music-comp/discrete-maths/actions/runs/52140812200) covers e1fee0f. Arc03 remains local and the version remains 0.1.0. Autonomous work ends here.

## Independent gate

A fresh GPT-6.1 Sol High context [accepted A1–A4](cdc-verification.md) at source `1e9b57e` and child cutoff `4758bb4`. The six further evidence files mentioned in that review comprise four native-command logs and two Rust helpers, as listed in the [slice evidence inventory](slice01-projections-and-torsors/cdc-verification.md). They accompany this close. The independent reviewer replayed the matched-bass extension on both packages. The coordinator separately verified the downstream substitution and decoded the MIDI on both toolchains.
