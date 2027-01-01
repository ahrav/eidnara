# Outside seat h492 (use, ergonomics; O2.4): the records

The bet: what the conformance suite, run through the README's `ThroughProgram` road, tells a host's developer whose own
host mishandles a grant that was taken back. Host x86_64 Linux, the default branch at 80417dae2d, 1 January 2027.
The findings and the result stand in `requests/`; this page names each file beside them.

- `h492-filter.ts`: the program. A host in a gateway's place, in TypeScript under Bun 1.3.14. It starts the command
  behind its own arguments as its gateway, hands each request line on and pairs the answer by its request id.
  `H492_PLANT` names one planted fault of the host's duty, `H492_KEEPS` (0, 1, 2) the reading of the contract's row for
  an `end` that answered `denied`, and `H492_CACHE_DIR` the directory of what the host's gateways share and of
  `fired.jsonl`, which holds each request that a plant answered in the gateway's place.
- `outside_h492.rs`: the rig. It stands as `crates/daemon/tests/outside_h492.rs` to be built, beside
  `portable_build.rs`, whose way of starting a real build it takes; it is no part of the prototype's commits. It runs
  `run_dir` over a directory of case files, at the interface or through `ThroughProgram`, on a real build or on the
  scripted provider, prints one line for each failed file and writes the report as JSON.
- `scripts/run.sh`: one run. `run.sh <label> <build|scripted> <1|2|directory> <plant|-|env> <0|1|2>`; `H492_LEAVES=1`
  makes the host end with its gateway, and `H492_RIG` names another build of the rig. `scripts/run-example.sh`: the
  same with the example `client_filter`.
  `scripts/matrix-scripted.sh`: every plant on the scripted provider. `scripts/names.sh`, `scripts/table.sh` and
  `scripts/tables.sh`: the tables from the reports. `scripts/side-count.sh`: what the plant `side-store` still held at
  each `ended`. `scripts/checks.sh` and `scripts/checks2.sh`: the repository's checks run on the first prototype's
  commits; `scripts/checks3.sh` and `scripts/checks4.sh`: those run on the second's and the third's.
- `tables/runs.tsv`: every run, one line: its label, the digest of its case set, and the files passed, failed and
  not served. A label reads `<reading>-<plant>-<provider>`: `p0`, `k1`, `k2` and `s-k0`, `s-k1`, `s-k2` are the three
  readings on the real build and on the scripted provider, `direct` and `env` the controls, `proto` the prototype's
  file alone, `t` a run with the count of the plant's answers, `t1` version 1's set, and `n24` a run with Node's line
  24 first on the PATH, `f2` a run with the form as the second prototype changes it (the rig built again at that
  commit; `leaves` there is a host that ends with its gateway, `head` the branch's own 84 files), and `example` the
  repository's example program `client_filter` in the program's place, and `rel` the pinned build of release 1 as the
  README's block takes it, `sh` the shell program of the second prototype's test in the program's place, and `f3` a run
  with the third prototype's words.
- `tables/failed.tsv`: every failed file of every run, with its step and the reason as the suite printed it.
- `tables/side-store-build.tsv` and `tables/side-store-scripted.tsv`: for each `ended` that the plant `side-store` was
  answered, the Read contents and the result pairs it still held of what it had ended.
- `fired/proto-leak-build2.fired.jsonl`: the one line in which the planted host answered a Read under its ended
  binding's handle with the record's text, on the real build.
- `logs/`: the status of each check on the prototype's commits.
- `requests/`: the seat's requests as they stood when this directory was last written.

The reports of the runs (150 files of JSON, 5 MB) and the data roots are not kept here; `tables/` holds what they say.

The first build of every test binary of the workspace (`cargo nextest run --workspace` with a filter) took 144 GiB of
the seat's disk within five minutes and was stopped at 57 GiB free; `scripts/checks2.sh` names the two test binaries
of the daemon crate instead.
