# Independent provider reproduction

Use the [Arc01 package runner](../../arc01-multiples-and-ratios/slice01-multiples-and-ratios/artifacts/README.md) and the full D3 commit in the [close](../closing-report.md). Use clean detached sources and a separate Cargo home with cached dependencies and no config file. Repeat on stable 1.101.0 and 1.91.0 with explicit toolchains and separate fresh outputs. Use absolute paths.

```text
replay DM_OUT provider DM_CHECKOUT d-probe.rs
```

The [public client](d-probe.rs) includes the prior interval and ratio tests, an integer oracle for rational reduction, an exhaustive search across finite explicit tables and a product comparison that uses significands and binary exponents. It covers exact ties, signed and virtual endpoints, malformed or collapsed tables and changes in register. The review extended the client with endpoint witnesses and reran the generated client in both profiles. This final file includes those additions.

The same stable output under `dist/music-comp-discrete-maths-0.1.0` is the provider for both consumer compilers. The rest of the joint reproduction lives in mt-rs planning under `project10-harmonics/arc03-comparison-and-pure-fifths/artifacts/README.md`. The [slice materials](../slice01-explicit-periodic-grids/artifacts/README.md) include different oracles and the comparison with integer transport.

## Earlier provider handoffs

The [historical audit](historical.rs) reads the preserved D1/M1 and D2/M2 VCS metadata, the actual package hashes and the resolved paths in both compilers’ source and installation metadata. Copy it into `src/bin/historical.rs` of the generated stable `independent-json` client described in the mt-rs Arc03 replay instructions above. Run from that client.

```text
cargo run --locked --offline --bin historical -- ARC01_GATE_ROOT ARC02_REPLAY_ROOT ARC01_STABLE_ARCHIVE_DIR
```

Use the original absolute paths recorded at review time. The first root contains `d-stable`, `m-stable` and `m-msrv`. The second contains `d-stable`, `c-stable` and `c-msrv`. Supply the Arc01 directory containing the three preserved stable crate archives separately. The Arc02 archives remain in the respective `target/package` directories. This comparison requires the original historical material. It checks the records against their inputs and leaves earlier test totals attached to their original executions. The fresh paired D3/M3 review needs only the current sources.

The coordinator additionally repackaged the two Arc01 consumers from the retained detached M1 source with the original disposable lockfile and provider override. With stable selected, the following command writes to an empty scratch target.

```text
cargo package --offline --allow-dirty --no-verify --target-dir SCRATCH_TARGET -p music-comp-mt -p music-comp-mt-cli
```

Both archives matched the preserved bytes. During installation the staging process selected the adjacent extracted library. Its CLI lockfile therefore omitted the registry source and checksum for the library. All other extracted files matched.
