# Outside seat h385 (explore, system), 30 to 31 December 2026

Research files of an outside seat of the campaign eid-1, for the source's statement O2.7. They are no part of the
product and of no ticket; they stand on the seat's own branch alone.

The bet: N organizations with byte-equal names, each with a data root, a daemon and a gateway of its own (the
arrangement that the contract's section Deployment and the README give for two organizations), against N workspaces of
one data root: the N x N cross reads, what the rule costs each organization, and what two organizations' processes
name outside their own directories.

- `lib.sh`: the host command, a gateway on a named pipe, a process's memory row.
- `orgs.sh <pin|tip|proto> <N> <dir>`: a root and a daemon each; `records/<build>-n<N>/`.
- `oneroot.sh <pin|tip|proto> <N> <dir>`: one root, workspaces `org<i>-ws`; `records/<build>-one-n<N>/`.
- `table.sh <dir>...`: one line a run; `records/table-all.tsv`.
- `census.sh`, `census-report.sh`: the system-call census of two organizations; `records/census-tip/`.
- `perf.sh <tip|proto> <R> <dir>`: one daemon under R records, for two builds; `records/perf-*/summary.txt`.
- `perf-par.sh <tip|proto> <R> <G> <F> <dir>`: one daemon under G gateways at once; `records/par-*/summary.txt`, with the
  eighteen runs side by side in `records/par-tip.txt` and `records/par-proto.txt` (name, ms, a Find's median, PSS in kB,
  ticks, minor faults, ticks in the system). The spread of one build against itself is 37 % there.
- `many.sh <tip|proto> <N> <seq|par> <dir>`: 64 to 256 organizations at once, for a bound on N; `records/many-*/`.
- `iso-tip/`: the repository's isolation target at the tip's own sources, ten times on each daemon and under load.
- `disk.sh <build> <N> <dir>`: what N first starts write; `records/disk-all-runs.txt` (the runs that stood beside a
  compile hold that compile's files in their `df` figure).
- `make-payload.ts`: stages a production-mode payload of a plain release build's launcher.
- `thp-off.rs`, `h385_scanner_heap.rs`: two measuring tools (the kernel's flag around a command; the secret scanner's
  live heap bytes, built as an example of the `secret-scanner` crate and taken out of the tree again).
- `checks/`: the local checks of the two prototype commits, the round trip's failure on the tip's source, and the summary
  of the whole workspace's tests with both commits in the tree (13762 passed, 188 skipped).
- `requests/`: the seat's requests as filed, with the lead's answers as they stood at the seat's end.

The builds: `tip` is f33db02f65 (`cargo +1.98 build --release --locked -p daemon --bin eidnara-host`, stripped),
`proto` the same with the commit "Set the huge-page flag ahead of main for a daemon's own process too", `pin` release
1's pinned build. Host x86_64, 96 cores, XFS.
