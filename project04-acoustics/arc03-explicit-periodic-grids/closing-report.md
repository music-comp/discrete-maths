# Arc03 close · Explicit periodic grids and the harmonics checkpoint

28 December 2026 · [Plan](arc-plan.md) · [Ledger](ledger.md) · [Independent verification](cdc-verification.md) · [Retrospective](cdc-retrospective.md)

A caller can now give a repeating table of ratios rather than a fixed step size. With 100 Hz, an octave and the ratios [1, 3/2], the adjacent levels include 75, 100, 150 and 200 Hz. At 76 Hz, the nearest level is degree 1 in period −1. At 180 Hz it is degree 0 in period +1. The physical input remains available to the caller.

## Composition and checkpoint decisions

**A1 and DA06** · [Slice01](slice01-explicit-periodic-grids/closing-report.md) closed at planning `b30049b`. The [independent slice review](slice01-explicit-periodic-grids/cdc-verification.md) covered the five slice rows. The [numerical study](slice01-explicit-periodic-grids/artifacts/README.md) records 18,420 coordinator searches and 3,381 midpoint decisions per compiler, including negative register and immediate neighbours. It documents the corrected near-unity exponentiation error and the DM-09 decision. PeriodicScale returns relative carry, while PeriodicGrid uses absolute register. Keep their shared Euclidean operations in the standard library. The owner of Project05 TL14 retains the cross-branch comparison.

**A2 and DA01–05** · The [fresh public client](artifacts/d-probe.rs) reconstructs the original integer identities for 1 through 4096, varied rational periods, powers and neighbours. It tests invalid domains and bounded generation, signed interval composition, equal divisions and exhaustive nearest decisions. The production and independent clients agree on the lower of two represented levels at an exact geometric tie. This rule applies to the rounded levels. Transcendental computations retain floating-point limits. A collapsed ordering or a needed level outside the supported range can return a checked error.

**A3 and DA07** · Through the packaged consumer the original 110 Hz fixture reaches 1760 Hz at partial 16, raw 256 Hz compares to C4 at about −37.631656 cents and the unequal grid gives the two boundary results above. The pure-fifths example reaches A4 at 441.493141 Hz by lowering partial 27 by three octaves. The exact single-octave reduction 27/16 remains available independently.

**DA08** · Each provider replay passed 211 test executions in 31 suites, including 21 external README cases. Formatting, warning-denied Clippy and rustdoc, locked debug and release, external packages and the independent clients passed on both compilers. Stable line coverage measured 93.74% overall. The provider has no reverse dependency on mt-rs. This isolated feature branch does not contain the parallel Project03 transport work. Integration with that line requires a new replay.

**DA09** · The [first close](../arc01-multiples-and-ratios/closing-report.md) identifies D1 `a5914c3` and M1 `e4bae9d` with stable provider digest `36dfbd3bd0a7f82b231a1fea75e13fc8bf94bd16894304e231f1d5c50d72c8ea`. Its corrected toolchain check was carried forward. The [second close](../arc02-logarithmic-intervals-and-grids/closing-report.md) identifies D2 `a9aa431` and M2 `04e9fb7` with stable provider digest `0a151829f8f7e379aab3e77e82a54deb02dba4f2416867633e88c457dd7a9408`. Each close records the associated trees and resolved paths. The Arc01 review directory retained the original unpacked trees and metadata. The initial review looked in the old build directories. The three original compressed archives were preserved separately under `archives/stable`. All three match the recorded hashes. The retained coordinator D1 archive matched the recorded hash and its unpacked files matched the review copy. Repackaging the detached M1 stable source with the original disposable lockfile reproduced both consumer archives byte for byte. The only difference from the unpacked CLI was the expected removal of two Cargo.lock registry lines when selecting the staged library. No historical checkout or record needed a change. The third pair follows below.

**A4 and DA10** · The coordinator accepts the initial harmonics checkpoint after the paired review and the mt-rs Project10 `arc03-comparison-and-pure-fifths/closing-report.md` at planning `91c6318b2b1575a08608dacb6c86325a0d9dbbdf`. That close covers MA01–12 at arc scope. The full project gate MA13 and Duncan’s project decision are separate. Project04 remains open for further acoustics work.

## Revisions and archive identities

| Candidate | Commit | Tree |
|---|---|---|
| D3 · `feature/acoustics` | `7b48ba9fde71018741b0deab995296160a6f10f1` | `b3ac1cdd15d6807ac83e3f13660fab5f6977fa82` |
| M3 · `feature/harmonics` | `6f99e5e01ee041ab087848878579f2e09ae17cd0` | `db471c38cff9c280f919f2366dcbd54899899601` |

| Local package | SHA-256 · stable 1.101.0 | SHA-256 · 1.91.0 |
|---|---|---|
| music-comp-discrete-maths 0.1.0 | `d0114a9d82d4d1e234cfd86bbcefaea8fe248dc3524a2f121b7b6e4885cc8bff` | `a1cc293215f3363eedc996f7e943a5ddfe74a4a2ec6f4763afa3f605c3d91a69` |
| music-comp-mt 0.8.0 | `85fc38d07798124eef1001b73510a3ddb939fadea293fbb3f22c4d173273aaa1` | `769e6806fc986535f6b2214076b3f81acb79278fddae46e2e11e0027eac7e898` |
| music-comp-mt-cli 0.8.0 | `b1bed21ad3b912058b1d105a1cd990d899b6309b987b50f1047e3f12e95ac033` | `f5cc28f42b0e898f5af4a16e577d4bb6f7c016a18a9fcf0853d887998a98fe1d` |

The two compiler builds selected the same stable D3 extraction. The isolated Cargo home had cached dependencies and no personal configuration. The temporary override and regenerated lockfile stayed outside the committed sources. The mt-rs package runner used `--allow-dirty --no-verify` with the disposable lockfile, then rebuilt and exercised the extracted packages through external clients and an installed CLI. The extracted trees matched across compilers. Archive digests identify these particular builds.

## Hosted baseline and delivery boundary

GitHub received fast-forwards for both planning branches (`3e88179` and `ee53c50`) and both prior feature increments. Planning has no CI workflow. Concurrent Project05 work advanced discrete-maths planning through `67705ac` and included the D3 slice record `b30049b`. [Provider CI](https://github.com/music-comp/discrete-maths/actions/runs/52345737703) passed at `a9aa431`. After the M2 close at `04e9fb7`, `64e2b31` scoped a test import to Unix for Windows portability and `bded0bb` moved the feature workflow to macOS 15. The approved capacity exception allowed local work after all other jobs and both local Mac architectures passed. [Consumer CI](https://github.com/music-comp/mt-rs/actions/runs/52349391252) then passed every hosted job on `bded0bb`, including Mac.

Arc03 is locally verified. On the next authorised feature push, make D3 reachable first because the consumer's CI override pins that commit. The published 0.1.0 provider lacks the new APIs. Release still requires registry resolution and the normal release checks. Neither release line changed here.
