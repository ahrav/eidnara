# Outside seat h330 (explore, system): the gate at the door

A measurement of an outside seat of campaign eid-1, on the default branch at `e35d9790b` (30 December 2026, host
x86_64). No gate and no lane runs anything here, and nothing here lands with a ticket.

The bet, as the lead dealt it: list each door by which content can enter Eidnara's stores, say what decides at each
whether the content may be stored and when that decision falls, then bring a made-up word to each door under a source
that does not permit it, at rest and with the daemon ended between the hand-in and the answer, and search every file
for the word.

## The rig (`rig/`)

- `lib.ts`: the words (`h330`, a door's two letters, the cell's tag, a number, `q`) and the search. A search reads every
  file below the cell's directory as raw bytes (so a write-ahead log and a freed page are read as they stand), inflates
  it where it inflates, reads every cell of every SQLite file, and looks for each word, for the SHA-256 of each text
  that was handed in (hex and raw) and for the word in UTF-16, hex and base64.
- `strace.ts`: the daemon runs under `strace -f -xx` on its write calls, with each buffer whole. The rig reads from
  that record every write call whose bytes held a word: its time, its call and its file. A door at which "0 write
  calls" stands handed no byte of its word to the kernel.
- `wire.ts`: the daemon's doors on the Context route, by the repository's own client (`HermeticHostStack` over the
  direct-host fixture, debug build). Arms: `on` (the control), `capoff`, `memoff`, `projoff` (the project's own file),
  `unread` (the user's file is one JSON string), `slow` (the user's file is a FIFO that nobody writes), `flip`,
  `flipmem`, `flipwork` (the user's file turns to no behind two accepted messages, or between the work's lease and its
  hand-back), `plan` and `planyes` (see the fault `racews`), `ingest` and `ingestoff` (as `on` and `memoff`, with the
  nine steps of three artifact uploads added: one that is paged and not finished ahead of the kill, one whose route
  closes behind its begin, one whole with a search between its page and its finish). Faults: `race:<ms>` ends the daemon with SIGKILL `<ms>`
  behind the send of each hand-in, searches, and starts it again; `pause:<ms>` holds it by SIGSTOP in the kill's
  place, searches, and lets it go on; `racews:<ms>` does the kill for the work's hand-back alone, `racejf:<ms>` for the finish of an artifact upload alone. Each cell also searches at rest, behind a SIGKILL, behind the restart and behind the orderly stop.
- `pi.ts`: one short scripted day in Pi 1.10.0 (`PiRpcClient`, the scripted provider): a typed line, the assistant's
  answer, a pasted block, an unlisted tool's result, a listed (transient) tool's result, a file that the agent reads,
  a named file's path, a project document, the memory tool, the note tool, a conditional note, a search's question,
  a profile line by `state_sync`, then a fold. Arms: `all` (source capture on), `default`, `capoff`, `memoff`,
  `projoff`, `quiet` (memory and folding off), `split`, `splitquiet`, `splitoff` (the plugin's file says yes and the
  daemon's own user file says no to memory, to memory and folding, or `"enabled": false`), `profile` (the profile
  line comes by a route of another project; behind the day the project's memory is deleted and a new session opened).
- `gw.ts`: `eidnara-host gateway` (debug build, under strace as well) over the same fixture: a seeding statement, a
  Bind of version 2, a Find over `host_records` with a candidate, a Find over `memory`, a `write`, a `capture`.
  Arms: `on`, `memoff`, `projoff`.
- `oc.ts`: the profile line by `state_sync` and two typed lines in a session of OpenCode 1.19.6 (`RustTestHarness`).
  Arms: `on`, `memoff`. `probe-notes.ts`: a note that `authority.seed` writes on a route of another project, and what
  the first session's own `eidnara_note` then lists.
- `table.ts`, `table-race.ts`, `table-plan.ts`, `table-pi.ts`: the tables over the reports. `agree.ts`: whether the
  two cells of an arm agree line by line. `table-ingest.ts`: the write calls of the artifact uploads against the
  sends of the page and of the finish. `same.ts`: whether the cells of another build hold each door's word in the
  same places as those of the final run. `deadspan.ts`: the functions that rustc reports as never used, with their
  lines (for `proto/`).
- `run-cell.sh`: one cell under `env -i`, with `HOME` and `TMPDIR` inside the cell's own directory, which is removed
  behind the cell.

One cell again, from the repository's root, after `cargo build --locked -p daemon --bin eidnara-host`,
`cargo build --locked -p daemon --example direct_host_fixture --features direct-host-fixture`,
`bun install --frozen-lockfile` and the builds of `packages/shm-native`, `packages/opencode-plugin` and
`packages/pi-plugin` (with `/opt/node/line-24/bin` first on the `PATH`):

```sh
S=$(mktemp -d "$TMPDIR/h330.XXXXXX")
outside/h330/rig/run-cell.sh "$S" "$S/out" wire wf0001 on none
outside/h330/rig/run-cell.sh "$S" "$S/out" wire rf0116 plan racews:20
outside/h330/rig/run-cell.sh "$S" "$S/out" pi pf0019 profile
outside/h330/rig/run-cell.sh "$S" "$S/out" gw gf0003 memoff
bun outside/h330/rig/table.ts "$S/out" on,gw-memoff
bun outside/h330/rig/table-plan.ts "$S/out"
bun outside/h330/rig/table-pi.ts "$S/out" profile
```

The tag (`wf0001`) is six characters of `[a-z0-9]` and goes into every word of the cell.

The cells of the final run ran on builds of `e35d9790b`. The branch's head carries the prototype that refuses the
member `user_profile` of `state_sync`, so a fixture built at the head refuses the doors `ss` and `up`: for the figures
of the final run build the fixture at `e35d9790b` (or with the commit of that prototype reverted) and name it to the
rig by `H330_FIXTURE`, as the comparison of the two builds did.

## What stands here

- `tables/`: `wire.md` (18 cells at rest), `race.md` (39 cells with kills and 20 with holds), `plan.md` (25 cells), `pi.md` (20 cells),
  `gateway.md` (6 cells), `opencode.md` (4 cells) and `probe-notes.md` (the probe's own output): the final run: 132 cells, 1,878 searches, 64,554 files and 4.17 GB read, and 4,362 write calls of
  the daemon that carried a word. `ingest.md`: twelve cells that ran behind the final run for the artifact ingest, eight of them with a kill behind an upload's finish.
- `records/reports.tar.gz`: each cell's report and its log; `records/profile-prototype-reports.tar.gz` and
  `records/closed-doors-reports.tar.gz`: those of the cells of the two comparisons; `records/ingest-reports.tar.gz`:
  those of the twelve cells of the artifact ingest.
- `proto/`: `close-the-unsent-doors.patch` (14 lines out of the daemon's dispatch), the `dead_code` warnings that
  `cargo check -p daemon --lib` gives behind it, and the functions among them with their lines; and for the prototype
  that refuses the member `user_profile` of `state_sync` (a commit of its own on this branch, 11 lines in
  `crates/daemon/src/lib.rs`) the six tests of the daemon's library lane (nextest, profile `ci`) that fail behind it, and the
  13 that plain `cargo test` fails in one process on `e35d9790b` and behind the prototype alike. `tables/profile-prototype.md` has the same eight cells before and behind that prototype, and
  `tables/closed-doors.md` seventeen cells on a fixture with the fourteen names closed against the final run, with
  the twenty tests of the daemon's library lane that turn behind the patch. Both are
  measurements, not changes to land: the daemon's tests are not adapted.
- `crates/memory-store/src/row_admits.rs` (outside this directory, a commit of its own): the prototype of the judge's
  column. It changes no behavior.
- `requests/`: the requests to the lead as filed.

## Limits

Debug builds; the direct-host fixture in the daemon's place (its query route keeps no index file, so no search index
was rebuilt, and no memory was extracted by a model: the hand-back of capture's work is written by the rig); Pi for the doors
of a session and OpenCode for the profile line alone; kills by SIGKILL and holds by SIGSTOP alone, no power cut; no clock was moved, so no age was run; two cells an arm, and
one a delay in the race.
