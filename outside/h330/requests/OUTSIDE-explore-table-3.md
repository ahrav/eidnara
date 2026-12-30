OUTSIDE explore: table 3 of 3, how it was measured, the counts, the limits and the commands

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

**What ran.** Default branch at `e35d9790b`, host x86_64 (96 cores), debug builds of `eidnara-host` and of the direct-host fixture, Bun 1.3.14, Node of line 24, Pi 1.10.0 from the repository's lock with the scripted provider. Each cell has a directory of its own under the seat's scratch directory, with `HOME`, `TMPDIR`, the data root (at most 68 bytes of path) and the daemon's configuration directory inside it, and is removed behind the cell. The final run, with the rig at rest:

| rig | arms | cells | what a cell does |
| --- | --- | --- | --- |
| `wire.ts` at rest | `on`, `capoff`, `memoff`, `projoff`, `unread`, `slow`, `flip`, `flipmem`, `flipwork` | 18 (2 an arm) | 19 to 23 hand-ins on the Context route by the repository's own client, a search at rest, behind SIGKILL, behind the restart, behind the orderly stop |
| `wire.ts` with `race:<ms>` | `on` (40 to 150 ms), `capoff`, `memoff`, `projoff`, `unread`, `flip`, `flipmem` (0, 8, 25, 60, 100 ms) | 39 | the daemon ended by SIGKILL that long behind the send of each hand-in, a search, a restart |
| `wire.ts` with `pause:<ms>` | `on`, `capoff`, `memoff`, `projoff`, `unread` (0, 3, 8, 25 ms) | 20 | the daemon held by SIGSTOP that long behind the send of each hand-in, a search while it is held, then let go on |
| `wire.ts` with `racews:<ms>` | `on` (5 to 100 ms), `plan`, `planyes` (15 to 30 ms) | 25 | the same for the hand-back of capture's work alone; then a no, a drop, a delete or a yes |
| `pi.ts` | `all`, `default`, `capoff`, `memoff`, `projoff`, `quiet`, `split`, `splitquiet`, `splitoff`, `profile` | 20 (2 an arm) | 14 doors of one Pi session and a fold; searches behind the doors, at rest, behind SIGKILL, restart and stop |
| `gw.ts` | `on`, `memoff`, `projoff` | 6 (2 an arm) | a seeding statement and one bound gateway of version 2: five requests |
| `oc.ts` | `on`, `memoff` | 4 (2 an arm) | the profile line by `state_sync`, then two typed lines in a session of OpenCode 1.19.6 (`RustTestHarness`, not under strace) |

132 cells; 1,878 searches; 64,554 files and 4.17 GB read; 4,362 write calls of the daemon carried a word. Beside them `probe-notes.ts`, one cell run twice, which reads the notes table and the facade's answer and searches nothing. Beside the final run stand the sixteen cells of one comparison (`outside/h330/tables/profile-prototype.md`): four Pi cells, two of OpenCode and two on the wire on the build of `e35d9790b`, and the same eight on the prototype that refuses the profile member. A second comparison has seventeen cells (`outside/h330/tables/closed-doors.md`): one cell of each arm of Pi, OpenCode, the gateway and two of the wire, on a fixture with the fourteen unsent names closed, against the cells of the final run. Twelve more cells ran behind the final run for row 15 (`outside/h330/tables/ingest.md`): the arms `ingest` and `ingestoff` of `wire.ts`, two cells each, which add the nine steps of three artifact uploads to a wire cell and two searches, between a page and its `finish` and behind it; and eight cells of the arm `ingest` with `racejf:<ms>` (3 to 24 ms), which end the daemon that long behind the send of an upload's `finish`. The two cells of each arm at rest agree line by line in every answer and in every place at every search (`rig/agree.ts`; the one difference is the opaque `through` of a drop's count).

**The two instruments.** (1) The search: every file below the cell's directory as raw bytes and through every SQLite cell, for each word, for the SHA-256 of each text and for the word in UTF-16, hex and base64. (2) The record of write calls: the daemon (and, in `gw.ts`, the gateway) runs under `strace -f -xx -s 300000` on `write`, `pwrite64`, `writev`, `pwritev`, `pwritev2` and the renames, unlinks and syncs, and the rig reads every call whose bytes held a word. The second answers what the first cannot: whether a refused hand-in was written and taken back between two searches. It was not, at any door.

**Controls.** The arm `on` on the wire and the arm `all` in Pi: every word that should be stored is found where the documents say, in the write calls and at each search (table 2). The listed tool's result is found in Pi's own session file in all 20 Pi cells and in no file of Eidnara's. In the arms `flip` and `flipmem` the words that were handed in before the no are found, and the word typed behind it is not.

**What a pass leaves unestablished.**
- Builds: debug profile, the fixture daemon in the place of an installed `eidnara-host` with its payload. The fixture's query route keeps no index file, so door 17 (a rebuild of the search index) is read and not run.
- No model extracted a memory: the rig writes the hand-back of capture's work itself, as one memory that quotes the typed sentence. The plugins' own handling of work (Pi's and OpenCode's model calls, OpenCode's private project directory) is not in the run; seat h322 found that directory left behind.
- Harness: Pi for the doors of a session; OpenCode for the profile line alone (4 cells). OpenCode's road for a typed message (its own store, the offer at a session's opening) was not run.
- Faults: SIGKILL and SIGSTOP of the daemon alone, at times counted from the rig's send, on a host that ran up to about 60 cells at once; the edges of the windows (55 to 100 ms for a hand-in in a daemon just started, 15 to 40 ms for a frozen plan) are of this host under strace. No power cut, no full disk, no slow disk; the arm `slow` holds the user's file with a FIFO and nothing else.
- Time: no clock was moved, so the 30 days and the seven of the queue are from the documents.
- Doors read and not run: the `authority.drain*` steps, the other members of `state_sync`, a conditional note with an evaluator registered, a data root copied to another path, the gateway's tool mode.
- The gateway's `write` and `capture` are denied by this build; the branches in work that serve them are tickets and were not read.

**The commands.** From the root of a checkout of `eid-outside/eid-1/outside-h330-system`, after the builds that `outside/h330/README.md` names:

```sh
S=$(mktemp -d "$TMPDIR/h330.XXXXXX")
outside/h330/rig/run-cell.sh "$S" "$S/out" wire wf0001 on none          # a wire cell at rest
outside/h330/rig/run-cell.sh "$S" "$S/out" wire rf0012 capoff race:25   # kills behind each hand-in
outside/h330/rig/run-cell.sh "$S" "$S/out" wire pz0007 capoff pause:8   # holds behind each hand-in
outside/h330/rig/run-cell.sh "$S" "$S/out" wire rf0116 plan racews:20   # the frozen plan
outside/h330/rig/run-cell.sh "$S" "$S/out" pi pf0019 profile            # the profile line
outside/h330/rig/run-cell.sh "$S" "$S/out" gw gf0003 memoff             # the gateway
outside/h330/rig/run-cell.sh "$S" "$S/out" oc of0001 on                 # the profile line in OpenCode
outside/h330/rig/run-cell.sh "$S" "$S/out" probe-notes pn0001           # a seeded note in a session's list
outside/h330/rig/run-cell.sh "$S" "$S/out" wire ig0001 ingest none     # the artifact ingest
outside/h330/rig/run-cell.sh "$S" "$S/out" wire ij0002 ingest racejf:5 # a kill behind an upload's finish
bun outside/h330/rig/table.ts "$S/out" on,capoff,gw-memoff
bun outside/h330/rig/table-race.ts "$S/out"
bun outside/h330/rig/table-plan.ts "$S/out"
bun outside/h330/rig/table-pi.ts "$S/out" profile
bun outside/h330/rig/table-ingest.ts "$S/out"
```

The cells of the final run ran on builds of `e35d9790b`; the branch's head carries the prototype that refuses the member `user_profile` of `state_sync`, so for the doors `ss` and `up` as the tables have them the fixture is built at `e35d9790b` and named to the rig by `H330_FIXTURE`. A wire cell takes about 25 s, a Pi cell about 20 s, a gateway cell about 10 s. The full tables are `outside/h330/tables/wire.md`, `race.md`, `plan.md`, `pi.md` and `gateway.md`; the reports are packed in `outside/h330/records/reports.tar.gz` and stand whole under `~/research/outside/h330/` on the seat's host.

**Decisions.** I took the lead's bet as dealt. The checkout stood at `ec3143933`; I moved it to the tip of my minute (`e35d9790b`) and cut the branch there. I took the fixture daemon and the e2e classes in the place of an install, as the seats h284, h298 and h322 did, and seat h322's search as the base of mine. I added strace's record of write calls to the search because the bet asks what stood on disk before a decision, and a search between two instants cannot say that. I ran one rig at the wire and one in Pi rather than both harnesses, so that each door could be reached with a source that does not permit it in several ways (nine arms on the wire, ten in Pi). I ran no panel and opened no pull request.

**Three slips of mine, each caught before a figure was filed.** The stack rewrites the user's file at each start of the daemon, so my first runs of the arms `unread`, `flip`, `flipmem` and `flipwork` had the yes back in the file behind every restart; the rig now tells the stack of each change, and every figure above is from runs behind that repair. In my first run of the arm `splitoff` the daemon's own file carried no list of transient tools, and the listed tool's result stood in `tags.source_bytes`: the list that counts is the one in the daemon's own file, and the arm now carries it. My first cells of the artifact ingest gave their words a door's code with a digit in it, which the pattern of the search and of the write calls' record does not match, so their "nothing" was blind (strace's own file showed the artifact's write); every code of the rig is two letters, the four cells of row 15 are from the run behind that repair, and their control is the finished upload, whose word is found.
