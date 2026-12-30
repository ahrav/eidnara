# Every cut (outside seat h294)

A harness for findings and no part of a ticket. It stops the daemon with SIGKILL behind each file-changing system
call of an operation of the local evidence contract, starts a daemon over what the kill left, and asks one fixed set
of questions. The requests `OUTSIDE-explore-table-1` and `-2` hold the method, the tables and their limits.

- `cutter.c`: runs a command under seccomp and ptrace, counts the calls that change a file under a root from the
  instant a file `arm` stands, and kills the process group behind the N-th (`--cut N`, `--cut-match SUBSTR --nth K`),
  or keeps the calling thread stopped there while the rest runs (`--hold N`, `--hold-match`; with `--cut M` beside it
  the kill comes behind point M of the other threads, and with `--resume` the held thread is let
  go on in place of a kill). `gcc -O2 -o cutter cutter.c`. Linux, x86_64.
- The roles are ignored tests of `crates/daemon/tests/workspace_lifecycle/outside_h294_cuts.rs` that do nothing
  without `H294_CASE`: `h294_run` (seed, `arm`, the operations of `H294_OPS`), `h294_check` (the questions behind the
  start, a rebuild, the operations sent again, and a hundred and forty days of passes; writes `check.json`) and
  `h294_probe` (the operator's requests and an erase over what a run left; writes `probe.txt`).
- `drive.sh <name> <operations> <grant: 0|1> [cutter's arguments]` runs one case, `probe.sh` one probe; `H294_HOME`
  names the directory with `cutter`, the test binary as `wl2` (or `H294_BIN`) and the cases.
- `analyze.ts` (`bun run analyze.ts <cases> <out prefix>`) holds each cut's answers against the finished runs.

```
cargo test --locked -p daemon --all-features --test workspace_lifecycle --no-run
cp target/debug/deps/workspace_lifecycle-* "$H294_HOME/wl2"
./drive.sh b1-1 none 1; ./drive.sh a1-rebuild-1 rebuild 1          # the finished runs
./drive.sh s1-rebuild-9001 rebuild 1 --cut-match /eidnara/lifecycle/generations/ --nth 12
./probe.sh manifest rebuild 1 --cut-match /eidnara/lifecycle/generations/ --nth 12
```

Operations: `expiry`, `erase`, `erase-done`, `session-delete`, `project-erase`, `rebuild`, `disable-recover`, `cite`, `cite-plain`, `grant`, `revoke`,
`month` (thirty-one days pass), `none`; two joined by a comma make a pair, the second begun at the first's hold.

`tables/` holds one line a cut (`*.tsv`; the pairs gzipped), the counts (`*.repair.tsv`, `*.summary.tsv`), the calls
behind which an answer was no finished run's (`*.calls.tsv`) and the answers of each such cut (`*.detail.md`);
`probes/` the probes' words. Built and run at `7be3a4e38`; `target-proto` and `proto-single` with the prototype commit.

`launcher.sh <eidnara-host> <scratch directory>` runs the shipped binary's launcher over a planted staging temp and a
digest's directory without its manifest: `start` and `restart` without a payload, then `start --payload-dir`;
`probes/launcher.txt` holds its words at `7be3a4e38`.
