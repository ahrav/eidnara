# Outside seat h322 (explore, system): the bytes that stayed

A measurement of an outside seat of campaign eid-1, on the default branch at `f06f3cc99` (30 December 2026, host
x86_64). No gate and no lane runs anything here, and nothing here lands with a ticket.

The bet: each result of a listed transient tool (`retention.transient_tools`) carries markers that occur nowhere else,
in three forms; a scripted day runs in Pi and in OpenCode; one process is ended with SIGKILL at a chosen instant and
started again; then every byte that any of them wrote is searched.

## The rig (`rig/`)

- `lib.ts`: the marked values and the search. A result's text holds a long word (`lp`), a word split over a line break
  (`ls` and `lt`), a JSON line with a value (`lj`) and a string beside escapes (`le`), and four words that later acts
  repeat (`la` the turn's answer, `lq` a later answer, `lm` an explicit memory write, `lk` a search). Pi's tool also
  returns `details` (`ld`). The search reads every file below the cell's directory as raw bytes (so a write-ahead log
  and a freed page are read as they stand), inflates it where it inflates, reads every cell of every SQLite file, and
  looks for each word, for the SHA-256 of each result's text (hex and raw), for UTF-16, hex and base64 of sentinel
  words, and for the two halves of the split word with a line break, `\n`, `\\n`, a space or nothing between them.
- `day-pi.ts`, `day-oc.ts`: one day in one harness over the repository's own e2e classes (`HermeticHostStack` with the
  direct-host fixture in release profile, `PiRpcClient` with the pinned Pi, `RustTestHarness` with OpenCode 1.19.6, the
  scripted provider). The acts: eight results of the listed tool `probe`, three of an unlisted tool, a failing listed
  `bash`, a fold, an answer that quotes, an explicit memory write, a search, a restart of daemon and harness, a fork,
  two more results, an edit of the list (off for one typed turn, on again), the harness's own compaction, a last fold.
  Arms: `L` listed and Eidnara folds; `H` listed and the harness folds (`compaction.enabled` false); `U` nothing listed
  (the control of the search). `H322_WINDOW=200000` widens the model's window.
- Kills, as the fourth argument: `D:pw:<n>` (also `wr`, `sync`, `ren`) ends the daemon at the entry of the n-th
  `pwrite64` (`write`, `fdatasync` or `fsync`, a rename) of one of its threads, by strace's injection, and the record
  names the call and its file; a second `D:` after a comma is for the daemon that is started again. `T:toolend:<k>`,
  `T:req:<k>`, `T:ms:<k>:<delay>` end the daemon at the k-th end of a tool, the k-th request that reaches the provider,
  or `<delay>` ms behind the k-th typed line. `P:` ends the harness's process (the plugin runs in it) at the same
  instants. `B:` ends both at once. Behind every kill the cell's directory is searched, the process is started again,
  and the day goes on.
- More kills: `F:<act>` holds the daemon's next model call of its own open (the fixture's control), waits until a
  call is held, searches, and ends the daemon with SIGKILL: a kill inside a fold where a summarizer's firing is live.
  `G:<act>` does the same with SIGTERM and `C:<act>` with the fixture's orderly shutdown (Pi's day). In OpenCode's
  day `H322_PSIGNAL` names another signal than SIGKILL for the `P` kills of the server.
- `H322_ACTS=...,fold,await-fold` (Pi's day) adds one long turn every two seconds behind the fold, until the request
  no longer carries a listed result or `H322_AWAIT` seconds have gone by: the wait for the next fold behind a kill.
- `H322_REAL=1` (Pi's day) starts the daemon with the repository's `--harness-runtime` file, so the History
  Summarizer's call runs as a model-execution child of the daemon through the pinned Pi closure, against the loopback
  Bedrock peer of `packages/e2e-tests/src/bedrock-peer/`; `H322_PI_INSTALL` names the directory (mode 0700) that
  keeps the closure's install between cells. There `R:<act>` has the peer keep the summarizer's request back and
  ends the daemon with the child in flight, and `M:<act>` ends the child itself.
- `H322_STEPBACK=1` adds a rewrite of the session's history behind the search: in Pi a step back in the tree to the
  typed line of the probes 5 to 8 and another line from there, in OpenCode an undo to that line and another line.
- `table.ts`: the tables over the reports.
- `run-batch.sh`: runs a list of cells, each under `env -i` with `HOME`, `TMPDIR` and the XDG directories inside the
  cell's own directory, and removes the directory behind the day.
- `H322_GATEWAY=<path of eidnara-host>` (Pi's day) adds the act `gateway` behind the search: the portable contract's
  gateway is started on the daemon's data root, binds the session's project, and asks Find for four words of the day
  and Read for the first result. `W:write@<n>` ends it with SIGKILL at the n-th write call of one of its threads,
  `W:main@<n>` at the n-th write call of its main thread, which writes the answers, and `W:<line>@<ms>` that long
  behind the rig's write of a line (`bind`, `find-listed`, `find-memory`, `find-unlisted`, `find-answer`, `read`) or
  behind the Read's answer (`idle`). Each kill is followed by a search and by a new gateway that does the whole round.
  `H322_GATEWAY_TRACE` names the calls that strace records (default `write`). `H322_GATEWAY_RECORDS=1` adds one Find
  of the source `host_records` to each round, with the whole text of two listed results as the host's candidates.

One cell again, from the repository's root, after `cargo build --release -p daemon --example direct_host_fixture
--features direct-host-fixture --locked`, `bun install --frozen-lockfile` and the builds of `packages/shm-native`,
`packages/opencode-plugin` and `packages/pi-plugin`:

```sh
mkdir -p "$TMPDIR/h322/c1/home"
env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:$HOME/.local/bin HOME="$TMPDIR/h322/c1/home" \
    RUSTUP_HOME=$HOME/.rustup CARGO_HOME=$HOME/.cargo TMPDIR="$TMPDIR/h322/c1" \
    bun outside/h322/rig/day-pi.ts abc123 "$TMPDIR/h322/out" L D:pw:800,D:sync:1
bun outside/h322/rig/table.ts "$TMPDIR/h322/out"
```

The tag (`abc123`) is six characters of `[a-z0-9]` and goes into every word of the cell.

## What stands here

- `tables/`: the tables of the final run and of the earlier runs.
- `records/`: each cell's report (packed), the lists of cells, the last lines of each strace record, and the whole
  record of the daemon's writing calls in one day without a kill (`strace-clean-day-daemon.txt.xz`, buffers not printed).
  `gateway-*` and `tables/gateway.md` are the set with the gateway (147 cells), `gateway-records-*` and
  `tables/gateway-records.md` the set with a host's records (78 cells); `tables/all.md` is the four sets before them.
- `requests/`: the requests to the lead as filed.
