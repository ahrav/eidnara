# Outside seat h416 (use, ergonomics; O5.3)

The seat's bet: the report for a public issue, `eidnara doctor --issue`, read by the person who runs it behind a
session whose history edit went wrong and by the maintainer who gets the file. Nothing here is part of a tree that
lands. No pull request stands behind this branch.

Build under test: `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, on x86_64 Linux, Bun 1.3.14, Node.js
24.24.0 first on the PATH, cargo 1.98.1. The plugins and the CLI of every record under `records/` are the builds of
that commit; the three prototype commits change source alone, and the records under `proto/` are of builds with them.

## How the records were made

```
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native
bun run build
cd packages/e2e-tests
H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_OUT=<dir>/records H416_NAME=m1 H416_TURNS=12 \
  H416_SESSIONS=plain,paused,crashed,stopped,long,forged \
  H416_DOCTORS=one,each,all,no-terminal,paste,paste-crlf,secret,no-log,unreadable-log,gh-enter,gh-yes,gh-edit \
  bun outside-h416/walk.ts
bun outside-h416/table.ts <dir>/records m1 m2 m3
```

`packages/e2e-tests/outside-h416/walk.ts` starts the fixture daemon, the mock provider and the repository's pinned Pi
1.10.0 in RPC mode with the built plugin, types the sessions that `H416_SESSIONS` names, and then runs
`eidnara doctor --issue --harness pi` at a pseudo terminal (`tty.ts`) in the same home for each name of
`H416_DOCTORS`. `walk-oc.ts` does the same with `opencode serve` 1.19.6. `table.ts` prints the tables. The `gh` on the
path of every run is a stand-in: one that is not logged in, or, in the cells `gh-*`, one that says it is and writes
what it is given to post into a file. Nothing was posted anywhere.

Sessions: `plain` (a rule and twelve turns), `paused` (the daemon's process held for one turn), `crashed` (ended for
two turns, started again), `stopped` (the person stops a turn that waits), `long` (49 passes, the fourth held),
`forged` (a tool's command appends two lines to the plugin's log), `undone` (a second Pi package puts Pi's own
messages back), `caught` (the daemon held 10 to 60 ms behind a turn's start), `twins` (two Pi processes on one
session file), `neighbor` (five mebibytes of another session's lines behind a session), `rotate` (the log reaches
the size at which the plugin sets it aside), `short1` (two turns). With `H416_SUMMARIZER_COMMAND=/bin/false` each run
of the summarizer fails.

## What stands where

- `records/<run>/record.json`: for each session, what each request of the mock provider held, the `fact` lines of
  the plugin's log, the daemon's `session.status` at the marks, and the list of the doctor's runs.
- `records/<run>/doctor-<cell>.eidnara-pi-issue-*.md` (`eidnara-issue-*.md` for OpenCode): the report as written.
- `records/<run>/doctor-<cell>.screen.txt`: what stood on the terminal, without colour sequences.
- `records/<run>/gh-calls.txt`, `gh-posted.*.md`: what the stand-in `gh` was called with and given.
- `records/table.md`, `table-caught.md`, `table-x.md`, `table-k-uf.md`: the tables of `table.ts`.
- `records/logs.tar.xz`: the plugin's logs (or their `fact` lines where a log is 16 MiB) and the daemon's logs.
- Runs: `m1`-`m3` the six kinds of session with every doctor cell; `u1`-`u3` the second package behind Eidnara's; `uf1`-`uf3` the same package ahead of it
  (`H416_SESSIONS=undone-first`); `n1`-`n3` the
  neighbor; `r1`-`r3` the log set aside; `c1`-`c3` the held passes; `x1`-`x3` two Pi processes on one session and
  the cells of the documents' sentences; `s1`-`s3` the failing summarizer; `k1`-`k3` the daemon ended for two turns with automatic capture on
  (`H416_CAPTURE=1`); `oc1`-`oc3` OpenCode; `ocp1`-`ocp3` OpenCode with a pasted description (`H416_PASTE=1`); `ocu1`-`ocu3` OpenCode
  with a plugin of the person's own in its configuration directory (`H416_OC_PLUGIN=1`; `second-plugin.jsonl` is
  that plugin's own record).
- `proto/p1`-`p3` (the two codes), `q1`-`q3` and `kp1`-`kp3` (the two codes and the kind of a failed call),
  `np1`-`np3` (the report says what it did not read), `checks.txt`, `checks-2.txt`, `checks-3.txt`: the reports
  with the prototypes and the ends of the checks' logs.
- `requests/`: the seat's requests to the lead as they stood at its end.

## Limits

One host, three runs of each cell. A fixture daemon behind an explicit connection file with a scripted summarizer,
and a mock provider: no model of a provider ran, no managed daemon was started or refused, and the doctor's storage
check could not ask the fixture for a summarizer's failures. Pi's log stood at its default place under the session's
temporary directory; OpenCode's at the place the repository's runner names by `EIDNARA_LOG_PATH`. The lost answers
of the cell `caught` were made by holding the daemon's process inside a pass.
