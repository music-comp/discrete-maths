# Arc08 · Release documentation for discrete-maths

[Project](../project-plan.md) · [DM-11](../backlog.md#dm-11-readme-and-introductory-how-to) · [Ledger](ledger.md) · [Reader path](slice01-reader-path/slice-plan.md)

Duncan authorised the paired documentation pass on 29 December 2026. This maintenance arc implements the backlog on `release/0.2.x` from `39fe0a52709ad13a6f3a1f96c2e0f0de05cf4e1b`. It leaves previous project verdicts intact. The other half is mt-rs MT-07, Project08. The four baseline branches were pushed and verified. Duncan authorised local work while the hosted Mac job waits after both local architectures and all other jobs passed.

## Responsibilities and boundaries

Sophie coordinates Autonomous Mode through local acceptance of this arc. OpenAI GPT-6.1 Sol High designs and reviews the slice. OpenAI GPT-6 Luna High implements each repository in its own context. A fresh Sol reviews composition. Preserve the first handoff and record corrections in numbered iterations, up to five before re-scoping. Escalate changes in musical behaviour or release policy. Keep Git staging scoped. No subsequent push, tag, publication, version change or default branch update.

Give the README, tutorial, examples and API contracts distinct jobs as specified in AGENTS.md. Test all reader instructions on Rust 1.91.0 and stable. Include package previews, links, working external applications and example results. Use only Rust for custom checks. Distinguish local evidence from hosted pages and registry checks. The provider remains unpublished.

## Version history

- 1.0 · 29 December 2026 — Opened a single paired documentation slice.

- 1.1 · 29 December 2026 — Duncan switched the release checks to Linux only. Both GitHub runs passed. [Reader review](closing-report.md) completed locally at `28aeffd`. Public checks remain separate.
