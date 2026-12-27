# CC assignment · Shortest paths in lifted states

Read the arc and slice plans, ledgers, original GF10–14, both AGENTS, the prior arc retrospective, graph, fibre, transport, README and CI. Use collaboration-framework and rust-guidelines. Write intake and a paraphrase of the contract in `/private/tmp/dmsearch.nZYe3KIM/cc1.md` before edits. Communicate questions through the coordinator and Sol.

Own only the index and source in `/private/tmp/dmsearch.nZYe3KIM/candidate` on release/0.2.x at `b89813004f74d7bc9545d4ac2ac99f9d99b31c78`. Edit src/transport.rs, a focused src/transport/search.rs, tests/search.rs, README.md and .github/workflows/ci.yml. No new dependency, feature, planning writes, pushes, unrelated formatting, mt-rs or music in the core. Rust only including scratch work. Preserve all existing APIs.

## Public contract

Implement Connection::shortest_lift(start: usize, goal: usize, limit: usize) returning Result<Option<Vec<usize>>, SearchError> over global projected states. Implement Connection::shortest_lift_by<T: Clone + Ord>(start: (usize,T), goal: (usize,T), limit: usize, valid: impl Fn(usize,&T)->bool, advance: impl Fn(usize,&T,usize)->Option<T>) returning the same shape with inclusive (usize,T) paths. Export a typed SearchError from transport with actionable Display/Error, retaining underlying errors. Keep finite and augmented search on the same engine.

Validate start then goal IDs and payloads before testing the limit, then equality. Count distinct valid discovered states including endpoints. Zero cannot discover a start. The goal counts and stops search immediately before surplus siblings. Report exhaustion as a typed error before inserting a state beyond the cap. Only complete exploration proves Ok(None). A budget is a ceiling, never an allocation request. Avoid recursion. Process base neighbours in ascending ID order with first discovery tie breaking. Use actual edge transport to derive the next global state. advance(source_id, &payload, target_id) can block a direction with None. Skip invalid generated payloads. Require deterministic policies. Keep the complete pair as key even when different IDs have the same payload. Describe costs and budget scope.

Use petgraph BFS for traversal, e.g. intern ordered keys to usize, a growing std HashSet visit map and a small ephemeral neighbour adapter or equivalent. Reuse existing Connection operations. Keep the graph implicit and avoid enumerating all paths. Explain any unavoidable custom algebra and a minimal witness before deviating.

## Checks and handoff

Add positive and negative tests for all S1–S4 including a repeated global ID with a different payload, unreachable finite target, register limits, deterministic diamond, zero/exact/one-short and usize::MAX limits. Include a runnable README example and rustdoc with checked results, update inaccurate module statements, add --test search to the release CI command. No performance example yet. Coordinator supplies the independent real musical fixture and committed package runs.

Run on both homes `/private/tmp/dmgroups.E4KfaAGP/current` (stable) and `/private/tmp/dmgroups.E4KfaAGP/rustup` (1.91.0) with CARGO_TARGET_DIR exclusively inside `/private/tmp/dmsearch.nZYe3KIM` per compiler. Use offline Cargo. Run `cargo fmt --all -- --check`, `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo test --locked --all-features`, `cargo test --locked --release --test search` and `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features`. Check the scoped staged diff and commit the implementation locally. Immediately send commit and tree IDs, then finish cc1.md with inventory, actual evidence, proposed S1–6 dispositions and bubble-up. Do not self-accept. Await a new handoff for Slice02.
