# CDC retrospective · Slice 03

CDC `/root/cdc`, 2026-12-22, provider 03df7dc with unchanged adopter dbd4879. Reviewed complete source/CI/README diff, CC intake/return, independent native and extracted-client checks. The raw-prefix capability and stable/MSRV CI source were delivered without mathematical refinement; hosted jobs remain unrun.

Explicitly separating the final unused input from emitted prefixes prevented a common over-validation error: [MAX,1] succeeds while [MAX,1,0] fails at output 2. The wider independent oracle and fixed boundary cases constrain different aspects. Source review and exact byte/package comparisons complement those finite tests rather than treating round trips as independent proof.

Slice 01's README recommendation was followed through: proper rustdoc remains intact, README hidden lines were removed, and all four README fences ran as real external programs against each extracted archive. Historical source tracing credited Tim van Cann, again demonstrating why a licence holder or last-touch author cannot substitute for origin evidence.

CDC initially attempted extra MSRV CI-equivalent fmt/Clippy with an installation lacking those components; the manager's prepared scratch toolchain supplied them without a source change. Optional PyYAML was absent; installed Ruby handled the small workflow structure. Keep tool availability distinct from source failure and record successful retries honestly. No new tooling/install deliverable was needed.

Before final adoption the manager identified that positive OTH gaps summing to 12 can use the existing fixed-array cycle inverse directly. That avoids allocating the dynamic raw-prefix Vec for a fixed closed-cycle contract. Adopted in the unissued Slice 04 plan; test all 56 rotations and exact starts there. Scale's genuine variable recipe retains the new general prefix operation. This is a source-grounded design improvement within the approved capability, not evidence of a universal performance win. No framework change proposed.
