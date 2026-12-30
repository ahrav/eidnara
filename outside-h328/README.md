# Outside seat h328 (explore, system): the index thrown away under a running daemon

An evidence directory of an outside seat of the campaign eid-1, 30 December 2026, 08:45 to 12:45 UTC, host x86_64.
Nothing under it is for landing. The findings and the tables are requests to the campaign's lead; their texts are
copied into `requests/` (start with `OUTSIDE-explore-result.md`). The branch's commits on the product's tree are a
rig of one ignored role and four prototypes; none is a pull request.

The bet: a store whose history took things out in every way the rig can drive, and the search projection rebuilt by
the product while readers and writers work (the operator's rebuild, a restart followed by a commit, parts of the
index removed or damaged under the running daemon, the process ended inside a rebuild), with every reader's answers
compared before, across and behind, against a model written from the documents (`model.md`), and the wait of a
search measured by store size.

- `crates/daemon/tests/workspace_lifecycle/outside_h328_rebuild.rs`: the role `h328_run`. It does nothing without
  `H328_CASE`, asserts nothing that the product has to hold, and writes what it saw to the case's directory:
  `<out>.json` (each probe and what each step said), `<out>.<step>.samples.tsv` (one line an answer of a reader at
  work: thread, reader, what was asked for, the millisecond, the microseconds it took, the answer, whether it
  served), `<out>.events.tsv` (the lifecycle's record at each change, each point a slice passes, each step).
  The daemon is the handler of the tree's tests in the test's process, with the admission records of
  `crates/daemon/examples/search_admission_records/records.rs`.
- `tools/run.sh <case> <fill> <steps> [NAME=value ...]`: one case. `H328_HOME` names a scratch directory,
  `H328_BIN` the built test binary. Steps, joined by commas: `probe=<name>`, `files`, `rebuild[=seconds]`,
  `load=<ms>[x<readers>]`, `load-rebuild[=writer+writer]` (writers: `expire`, `delete`, `erase`, `commit`, `sweep`,
  `collect`), `load-commit=<ms>`, `load-remove=<what>@<ms>`, `remove=<what>` (`dir:`, `file:`, `seed:`, `family:`),
  `damage=<flip|swap|add|family-flip>`, `inside=<writer>`, `days=<n>`, `restart`, `abort-in-rebuild=<ms>`, `q`,
  `status`, `disable`, `recover`, `embedded`, `settle[=seconds]`, `wait=<ms>`, `wake`, `erase-again`. With
  `H328_REOPEN=1` the case's data root is started again in place of a seed; with `H328_CLAIMS=1` the daemon runs
  its own claim slices. A data root keeps its meaning only at its path: a copy is another project.
- `tools/phases.sh` (a loaded step's answers before, across and behind the rebuild), `per-second.sh`, `windows.sh`
  (the stretches in which a reader's answers matched a word), `compare.sh` (two probes side by side), `leaks.sh` and
  `readers.sh` (what the readers at work got; how many searches for a text taken out were served), `case-line.sh`,
  `case-row.sh`, `table2-rows.sh`, `kill-line.sh` (a removal, a damage or an ended process in a few lines),
  `poll-jobs.sh` (the embedding jobs of the newest family once a second, read-only), `series/` (the series as they
  were run; the paths in them are those of the seat's host).
- `evidence/cases.tar.gz`: for each of 71 cases its `seed.json`, each `<out>.json`, `.events.tsv` and `.stderr`.
  `evidence/samples.tar.gz`: every `.samples.tsv`. `evidence/table-2-rows.md`, `suites-on-the-prototypes.txt`,
  `tail1000-embedding-jobs.txt`, `claims-level-outbox-consumers.txt` (the Kernel's consumers through one rebuild), `prototypes.patch` (both
  prototypes against the rig's commit).
- `requests/`: the bet, the two parts of the table, the five findings, the result, and the lead's answers that had
  come when the seat ended.

```
cargo test --locked --release -p daemon --all-features --test workspace_lifecycle --no-run
export H328_HOME=$(mktemp -d) H328_BIN=$(ls target/release/deps/workspace_lifecycle-* | grep -v '\.d$' | head -1)
outside-h328/tools/run.sh s3000 3000 'probe=before,load=3000,load-rebuild,load=4000,load-rebuild,restart,load-commit=600000,load=4000,probe=after'
outside-h328/tools/phases.sh $H328_HOME/c/s3000 run 2
outside-h328/tools/run.sh s3000 0 'load=6000x1,load=6000x4' H328_REOPEN=1 H328_OUT=single
```

Cases: `s3000`, `s10000`, `s30000` the sizes (their `single`, `single-proto`, `win-tip`, `win-protob2` and `claims`
runs are over the same roots); `tail1000` 105 s behind one rebuild; `a300`, `a1000` writers inside a rebuild; `e1` to
`e4` days that pass; `rm1` to `rm13` a part removed; `dmg-tip5-*` and `dmg-proto3-*` the seed damaged on the tip and
on the first prototype; `rmp1` to `rmp13` the removals on the first two prototypes; `e3p`, `e4p`, `a1000p` the expiry prototype; `st1` to `st9`
the status prototype; `w1` to `w6` the operator's disable and recovery; `k150`, `k900`, `k1600` the process ended
inside a rebuild. The binaries: `tip5` to `tip7` the rig on the tip, `proto3` with the first prototype, `proto-b2`
with the first two, `proto-c` with the Kernel's sweep as well, `proto-d` with all four. Every text is made up.

The prototypes, each the measured half of a finding and none for landing: `b874b73fa` (a pin hashes the seed once),
`e8529bd45` (a reader pins the selected family while a slice holds the manager), `4390d847e` (a source hold does not
keep a capture past its deadline), `30d4914f7` (the status asks what a pin asks). Three tests of the tree state the
rules they change and fail on them; the findings name them.
