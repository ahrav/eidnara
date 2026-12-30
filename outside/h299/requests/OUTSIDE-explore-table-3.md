OUTSIDE explore: the name that came later, the table, part 3 of 3 (the four counts, what is not established, the commands)

## What I need

Nothing. This is an outside seat's finding for the lead: the third part of the result table of the bet.

## What I have

Build `origin/main` at `a611e993f`, round 3 (00:46 to 01:02 UTC on 30 December): 39 runs of 20 stories in Pi and OpenCode, 150 steps, each behind a restart of the daemon and the harness but for the eight steps in which the harness stays open on purpose. Written in them: 67 rules typed for capture, 12 rules typed to wait, 7 rules typed as the last thing before the harness closed, 21 notes of the agent, 21 lines of plain history, 6 marks, 4 drops, 2 deletes of a session. Read: 150 times every reader (block, list, search, direct read, status, export), 308 cells of a row that stood on disk at a read.

### The four counts the bet asked for

| Count | Seen | What stands behind it |
|---|---|---|
| Rows that changed hands (an owner on disk other than the name the writing session ran under) | **0** | Every statement, note and waiting message kept the owner of the session that wrote it, through every change of the file, restart, copy of the root, drop and delete. A waiting message read later became a memory of the name it had waited under (stories 1, 4, 14). |
| beside it: rules whose owner is not the name in the file at the moment they were typed | 6 in 6 runs | The running harness had not read the file: stories 7 (Pi, OpenCode), 15 (Pi, OpenCode), 16 and 17 (OpenCode). Finding `OUTSIDE-explore-no-reader-names-the-name`. |
| Rows that nobody is served any more | 15 statements in 14 runs; 41 waiting rows in 18 queues of 14 runs; 8 rules never stored | The 15 are statements of a name that the file no longer holds at the story's end: the README's rule, and no surface names or counts them. The 41 wait under such a name; among the rules typed to wait, 8 of 8 (stories 1 to 4) and 2 of 2 typed last in OpenCode (stories 14, 19) stayed unread while the name differed: finding `OUTSIDE-explore-waits-under-the-old-name`. The 8 were typed in a session opened again under another name: finding `OUTSIDE-explore-refused-for-the-folder`. Two more rules were typed while Eidnara was off for a name it could not read (story 6), which Pi said. |
| Rows that a second name is served | **0 of 308** by the block, the list, the search or a direct read | Beside it, as the reference gives it: 18 cells in 6 runs where a row of another name stood in the request inside the session's own history (typed there, or answered there by a list or a search, stories 9, 15, 18); and 3 runs where the running harness still was the old name and was served its rows (stories 15, 17). |
| Places where two readers of one session answer under two names | **0** | No reader says a name, and all of them follow the name the process read. Pi's new session inside a running process moves every reader to the file's name at once (stories 16, 17). |
| beside it: places where two readers of one session give two answers | 8 runs, 16 status answers | A refused session: the notice, and in Pi the footer, say that its messages are not queued; `/eidnara-status` says `Capture is on: Eidnara takes in what you say in this session for memory.` Round 2: 4 of 4 more. |

Against the 40 lines of the reference: 34 are met as written. Five depart in what the person is told, not in a row: lines 4, 8 and 11 (a message that waits under the former name is not told under the new one) and lines 22 and 24 (the refusal names the folder, and the status contradicts it; line 31 meets the same refusal). One was judged in Pi alone (line 18: whether a terminal of OpenCode is told that Eidnara is off for an unreadable name).

### The prototype, measured (request `OUTSIDE-explore-name-prototype`)

The seat's branch holds one change (commit `e429f40a8`, 10 files, 121 lines added, 23 taken out): the daemon says with `project_mismatch` whether the name is the cause, both plugins word it, `/eidnara-status` says of a refused session that it is refused and names the name the process runs under. Measured on the same four stories in both harnesses (8 runs a build, 01:07 to 01:10 UTC for the prototype), tip against prototype: notices that name the name as the cause 0 of 8 against 8 of 8 (the folder: 8 of 8 against 0); Pi's footer `refused, session of another name` 0 of 4 against 4 of 4; answers of `/eidnara-status` behind the refused rule that say the session is not captured 0 of 8 against 8 of 8 (ahead of the first message of the reopened session neither build knows it yet: 0 of 8 both); answers of `/eidnara-status` that name the name in force 0 of 52 against 52 of 52; rules stored in the refused session 0 of 8 in both, as the README's rule has it.

### What is not established

- The model is scripted: it answers in milliseconds, takes every sentence that begins "We always" for a rule and never proposes a replacement. What a real model's judgment adds (a statement of one name taken for a repeat of another's, a correction across names) was not run; seats h182 and h228 took names side by side.
- One host (x86_64), one build, Pi 1.12.0 and OpenCode 1.19.6. Stories 1 to 13 ran twice a harness (rounds 2 and 3), stories 14 to 20 once. Twenty-nine or more daemons started in the same second in rounds 2 and 3; one run (`s04-oc`) lost its first capture to that load and was run again alone.
- OpenCode was driven over its server's API and Pi over its RPC mode: no screen was read. The wording a terminal shows for the refused session in OpenCode, and whether a terminal is told of an unreadable name, were not seen.
- No clock was moved: the 7 and the 30 days of a waiting message and of a refused session were read in the README and in Section 7.9, not waited for.
- The ranked search was unavailable in every run (`no_manifest`); the search read was the plugin's scan. The gateway's Find and Read under a `principal`, the memory reviewer, a subagent, a fork and source capture were not part of these stories.
- "One person on two machines" was one person on two data roots of one host under one path (story 13).
- A session's delete states no count in either harness; the counts of story 12 are the seat's, of rows in the two SQLite files that name the session.

### The commands

On the branch `eid-outside/eid-1/outside-h299-fields`, directory `outside/h299/` (the paths inside the rig are those of the seat's scratch directory):

```
rig/build.sh                      the README's Install block at the tip, five tarballs
rig/setup-home.sh <home>          pi install, eidnara doctor --harness pi --force, eidnara setup for both harnesses
bun rig/story.ts <story> <pi|opencode|both> <port>     one story; writes out/<story>-<harness>.json
rig/launch.sh s01:pi s01:opencode ...                   stories side by side, a peer and a port each
bun rig/show.ts <run> [full]      one run, step by step: what was told, each reader, the stores
bun rig/table.ts out              one line a made-up word: owner on disk, and the readers that held it at each step
bun rig/check.ts out [proto]      the counts above
H299_INSTALL=i-proto H299_TAG=-p rig/launch.sh s07:pi ...   the same stories on the prototype's install
```

Records: `out/` (round 3 and the prototype's runs, with `table-round3.txt`), `out-batch2/` (round 2), `out-batch1/` (round 1, not counted), `reference.md` (the reference as written at 00:20 UTC), `peer-logs-*.tar.gz` (every request the scripted model was sent). The same files stand under `~/research/outside/h299/` on the seat's host.
