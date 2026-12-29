OUTSIDE use: the table of the way out: three ways by place, with the counts

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h253 (use, ergonomics), x86_64, build of `origin/main` at `41b0d4e7b56d7a339232f9f8d60012d9511bbec8` installed by the README's Install block (tarballs, `npm install` in a directory of its own), Pi 1.12.0 over `pi --mode rpc`, OpenCode 1.19.6 over `opencode serve`, Node.js 24.24.0, a scripted model. Six persons, one a cell: p1, p2, p3 with Pi, o1, o2, o3 with OpenCode, each with a HOME, data root, install and repository of its own; p4 and o4 for follow-ups. The week: 20 typed rules (all 20 stored), 2 notes of the agent, a long session of 33 typed messages that Eidnara folded, a last rule whose reading for memory was held back. "Text" counts the 21 typed sentences found whole, by bytes, in every file of the HOME and the temporary directory except the install directory and npm's cache.

- **Way 1**: the plugin out of the harness, nothing else (`pi remove`; the two entries in `opencode.json` and `tui.jsonc`).
- **Way 2**: README "Taking Eidnara out", steps 1 to 4.
- **Way 3**: way 2 and "Removing what Eidnara stored", then the settings directory and npm's cache, which the README names beside the list.

### Place by way

| place | way 1 | way 2 | way 3 |
|---|---|---|---|
| Harness configuration | Pi: 0 lines name the product. OpenCode: 0; `compaction.auto` and `prune` stay `false` | Pi: 0. OpenCode: 0; both keys deleted by step 3 | as way 2 |
| Harness session files | Pi: 42 sentences, 12 mentions of Eidnara's summaries in the next request. OpenCode: 193 sentences | Pi: 42. OpenCode: 285 | Pi: 42. OpenCode: 284 |
| Data root | Pi 1,577 files, 938 MB, 399 sentences in 44 files. OpenCode 77 files, 1,010 MB, 413 in 44 | Pi 1,569 files, 930 MB, 161 in 42. OpenCode 68 files, 1,002 MB, 163 in 42 | gone, 0 files |
| Install directory | 8,825 files, 855 MB | gone | gone |
| npm's cache | 569 MB (Pi), 580 MB (OpenCode) | the same | 0.2 MB |
| Settings `~/.config/eidnara` | stay | stay | gone |
| Temporary directory `eidnara-*` | 1 log, 134 to 188 kB, 0 sentences | the same | gone |
| Processes and sockets | the daemon runs on, 1 process, 1 socket | 0 and 0 | 0 and 0 |
| Files under the project | 0 of the product's | 0 | 0 |

The process row comes from `rig/probe.ts` on p4 and o4 (ways 1 and 2) and from start times for p1 and o1. The probe inside `takeout.ts` looked for a name that the daemon does not carry and wrote 0 everywhere: do not read `processes` in `out/takeout-*.json`. For way 3 there is `daemon status` (`stopped (not_running)`) and no socket.

### Behind each way: the sessions

| | Pi, ways 1, 2, 3 (the same in each) | OpenCode, ways 1, 2, 3 |
|---|---|---|
| The long old session opens | yes, no error, no notice | yes, no error, no notice |
| Its next request | 304,489 bytes, 13 messages, Eidnara's summaries in it, answered | 980,044 to 980,078 bytes, 71 messages, no summary, refused by the model |
| The harness's own compaction by hand | made; the next request 105,076 bytes | refused, 3 of 3 |
| OpenCode's compaction by itself | | way 1: none (`auto` is `false`); ways 2 and 3: tried and refused |
| The short old session (p3, o3) | goes on | goes on, and compacts |
| A new session | clean, 6,013 bytes, no word of Eidnara | clean, 32,070 bytes, no word of Eidnara |
| A daemon started again by something that stayed | no | no |

### Eidnara put back

| | ways 1 and 2 | way 3 |
|---|---|---|
| Steps | setup keeps the user file: "holds your answers already and stays as it is" | setup asks everything anew |
| Memories listed | 21 of 21, the rule that had waited among them (4 of 4 persons) | none |
| Pi's long session | goes on; four of the five tools missing for good | the same |
| OpenCode's long session | goes on from its old summaries (254,204 and 352,702 bytes) | refused; a toast says to send "go on"; answered at the third "go on", 745,589 bytes |

### Counts a way

| | way 1 | way 2 | way 3 |
|---|---|---|---|
| Files of the product that stay (data root, install, settings, log; without npm's cache) | Pi 10,404, OpenCode 8,904 | Pi 1,571, OpenCode 70 | 0 in the places the README names |
| Processes of the product that stay | 1 | 0 | 0 |
| Bytes of typed text in the product's files | Pi 35,073, OpenCode 36,265 | Pi 14,156, OpenCode 14,330 | 0 |
| Lines of the harness's configuration that name the product | 0 | 0 | 0 |
| Sessions that do not open | 0 | 0 | 0 |
| Sessions that open and whose next request fails (of the long old one and a new one) | Pi 0 of 2, OpenCode 1 of 2 | the same | the same |
| Steps the person had to guess | 1 | 2 | 3 |

The guessed steps. OpenCode alone: how to go on with the long session once `/compact` is refused (all ways). Ways 2 and 3: the `export PATH=…/node_modules/.bin` line that Install has the person put into the shell's profile; no step of the way out names it. Way 3: the command that clears npm's cache (I took `npm cache clean --force`). A person with Pi has one fewer in each column.

### What stays behind way 3 in places no document names

No text of the person's: 0 sentences outside the harness's own transcripts and database. Of the product's code: in `$TMPDIR/jiti` two files, 2.6 MB, Pi's compiled copy of the plugin; in `~/.bun/install/cache` two of 61 files, OpenCode's compiled copy. And `tui.jsonc`, which setup had created, stays as `{}`.

### The README's sentences on the way out, against the runs

Held, each run at least once: `pi list`'s second line and, with the directory gone, its first line alone; `eidnara daemon status` with exit 1 and `run_daemon_start` behind a stop; `payload/bin/eidnara-host stop` and `status` from the daemon's own copy; "Eidnara changed no setting of Pi's own compaction"; "while `auto` is `false` OpenCode compacts no session by itself"; "A later install finds what Eidnara stored and uses it again"; "Pi needs none of this: its session file holds the summaries"; the sentence on OpenCode's database.

Contradicted or short:

1. "run `/compact` first, while Eidnara is still on" and "turn Eidnara on again, run `/compact` there": refused, 3 of 3. `OUTSIDE-use-opencode-compact-first-is-refused.md` with its correction `OUTSIDE-use-opencode-fork-gets-out.md`.
2. "There is no way back": a rule of the last 48 hours comes back from the old session. `OUTSIDE-use-rules-return-from-the-transcript.md`.
3. "Turn it on by changing the file": a Pi session opened meanwhile has lost four tools. `OUTSIDE-use-pi-session-loses-memory-tools.md`.
4. OpenCode's database "can keep" the prompts: true, with no step. `OUTSIDE-use-opencode-db-prompts-have-a-cure.md`.
5. Nothing says at way 1 that the daemon runs on. `OUTSIDE-use-daemon-runs-on-under-the-name-3.md`.

Two smaller things seen on the way, not filed by themselves. With `"enabled": false`, `eidnara doctor --harness pi` ends in "PASS 9 / WARN 0 / FAIL 0" and says that Eidnara is off only inside the line on pasted blocks, where the doctor for OpenCode has a sentence of its own (`doctor-opencode.ts` line 708); the README describes both as they are. And `/eidnara-memory-mark list` on an empty store with memory on says "The daemon may read memory as off for this project".

**Limits.** One run a cell. The harnesses were driven over RPC and HTTP, not in their terminals. The long session was built to be 13 percent over the model's window without its summaries; a shorter one would have gone on in OpenCode. The scripted model names every rule. File counts of the data root hold about 1,500 files of Pi's runner copy. The text count finds a sentence only where it stands whole and unencoded, so compressed or split text is not in it.
