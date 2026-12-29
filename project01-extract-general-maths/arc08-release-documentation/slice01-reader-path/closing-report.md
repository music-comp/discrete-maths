# CC proposed evidence

Source revision `fe53babb944fc2d333316bdb97e08a49f0fb0543` on `release/0.2.x`.
The source worktree was clean after the local commit. No push or release was performed.

- [README](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/README.md) presents a fifth and its signed register carry.
- [Getting started](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/getting-started.md) follows a four-step cycle and invites a downward-crossing prediction.
- [Advanced studies](https://github.com/music-comp/discrete-maths/blob/release/0.2.x/docs/advanced-studies.md) retains selected runnable lessons on actions, fibres, transport and integer lifts.
- [Example decisions](artifacts/example-decisions.md) accounts for each original fence and its destination. Four Returns remains linked with its checkout command.
- Both documents are explicitly included in the package. The dependency uses the existing source revision `39fe0a5` pending publication.

## Checks

- External path client, private target, `cargo +1.91.0 test --offline --doc` and stable `cargo test --offline --doc` each passed 14 README and guide/study doctests.
- `cargo package --offline --allow-dirty --list` included both documents and all Four Returns assets. The command ran before the local commit.
- `cargo run --offline --example four_returns` passed, including 9,600 directed voicing checks and the four-lap return to `[60, 67, 74, 81]`.
- `RUSTDOCFLAGS='-D warnings' cargo doc --offline --no-deps` passed.
- `git diff --cached --check` passed before commit.

The parent reviewer owns the full matrix, package replay and final teaching pass. These checks use a local path dependency for the external doctests. Git dependency and package replay verification remain with that reviewer.
