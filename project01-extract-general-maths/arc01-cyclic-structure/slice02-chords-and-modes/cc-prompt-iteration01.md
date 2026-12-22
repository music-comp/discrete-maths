# CC refinement 01 · Project 01 / Arc 01 / Slice 02

**Issued 2026-12-21.** Execute this refinement and return evidence to CDC `/root/cdc` and manager `/root`. Current path `arc01-cyclic-structure/slice02-chords-and-modes/cc-prompt-iteration01.md`; predecessor `cc-prompt.md` at planning `7c32931daf198113e9329425c5b1196e1d27a78f`. One refinement pass; the five-pass limit is unchanged.

## Finding and remaining work

The original author-supplied wrapper-only Make recipe failed real nested Cargo operations in Clippy and llvm-cov. CC self-corrected docs in `21b2225b5250debf839f0d293792feabf0bd38d4`, parent initial adopter `717b519ec91432aca4aa2d040aec01cc50d76f0d`; source behavior and lock are identical between those commits. The current doc still exports CARGO_HOME into the reader's parent shell, so the subsequent instruction to run an unpatched package gate can inherit the patch. This fails the promised disposable route and can mislabel release evidence. The wrapper is redundant once nested processes inherit the isolated config.

Remaining rows: S09 (successful native nested gates under a correct route), S11 (usable candidate-only instructions), and their S10/S12 reporting/identity consequences. Preserve all implementation and already passing parity/finite/feature tests; no algorithm repair or public change is required.

## Binding correction and recommended recipe

Edit **only `docs/discrete-maths-development.md`** and locally commit only that path. Replace the combined setup/Make route with one complete, executable subshell block:

1. Open `(` before setting variables or exporting environment and close `)` after patched checks. Capture the original Cargo home from the existing CARGO_HOME or `$HOME/.cargo`. Use a unique scratch Cargo home and target; do not overwrite the original home or config.
2. Write `[patch.crates-io]` for exact provider `cf645966426b5dd5fd81d038263c5b50729db2e5` into scratch `cargo-home/config.toml`. Share only existing registry/git download caches using documented symlinks; no credentials or original config copy. Export CARGO_HOME **inside the subshell only**. Do not require a Cargo wrapper when the inherited home suffices.
3. Inside the block verify clean provider identity, record adopter HEAD, run metadata and normal tree and the documented patched test/native commands. Explain that dependency metadata must resolve the intended provider. Preserve exact 1.91.0 selection and the development-lock/release-lock distinction.
4. Outside the block give the actual unpatched `make package-check` command, explaining that it inherits the original shell environment because the temporary export ended. Do not claim an existing user-global override is erased. Preserve actual missing-provider/index failures as separate observations.

Literal shell variable names and formatting are local discretion. No new public/library/source API or persistent local configuration. No unrelated lock/version/feature change. If a real command still cannot inherit the config, preserve the error and return to CDC before inventing a wider route.

## Reading, verification and return

**Required-full:** this prompt, current sibling plan/ledger and `docs/discrete-maths-development.md` at 21b2225. **Required-section:** initial prompt's authority, Return/commit/stop and original development contract; current plan Development route and verification plus source/ownership sections; project Scope and authority and Adoption/proof/delivery. Read the actual first failing lint/coverage logs and successful CC scratch-home command setup. Existing installed framework/Rust reading remains governing; reload any no longer reliable content before dependent work. Record these extents/query coverage and a concise readback in the temporary report before edits, covering nested inheritance, subshell restoration and package-evidence labels.

Execute the documented shell route from an ordinary shell with actual provider/adopter paths substituted. Demonstrate parent CARGO_HOME and PATH equal their pre-block values afterwards; demonstrate nested `make lint`, `make docs` and `make coverage-check` succeed with the scratch home, with the 90% line floor intact. Record exact commands, exits, target paths and before/after environment state (no secrets). The other full stable/MSRV feature matrix is still required and may be completed from the original pass because source/lock are unchanged; label evidence identities precisely. Run clean **unpatched** native `make package-check` with normal registry access via appropriate sandbox escalation after a DNS denial; preserve DNS and registry-resolution observations separately. No publication.

Self-review and return the exact final adopter commit, this iteration identity, S09/S10/S11/S12 evidence, original failed attempts and other row attestations, intake, source/lock preservation and artifact inventory via `/private/tmp`. Do not edit planning. CDC independently checks the doc and reruns the real route; no self-acceptance or next-slice advancement. A source repair by CDC would require another verifier; CDC does not implement this correction.

## Authority

Duncan's Arc 01 Autonomous Mode, OpenAI Codex CDC GPT-6.1 Sol High and CC GPT-6 Luna High with no substitutions, exact isolated worktrees and no remote mutations remain unchanged. Provider is read-only; CC owns the adopter source/index and the single explicitly allowed doc commit. Main/dyad work remains protected. No pushes, merges, tags, publication, workflow dispatch or additional agents. No separate investigation or scope/acceptance reduction is authorised.
