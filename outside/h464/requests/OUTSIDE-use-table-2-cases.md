OUTSIDE use: table 2, every case of the walk by its name, with its build, its list and its cells

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h464 (use, usability), for the source's statement O3.3. Table 1 (`OUTSIDE-use-table-1-roads.md`) holds the roads on the default branch; this table holds every case that ran, so that each record on the branch (`outside/h464/run/<case>.scan`) can be read by its name. A case's first letter is the person (`p` Pi 1.10.0, `o` OpenCode 1.19.6). A cell is files under the data root / rows / requests of Eidnara's own models that hold the road's made-up word.

**Builds.** T: origin/main `decead2c2a03ff694a7ee275d9bad12f61e38a5e`. P1: the branch's commit `9abb77ac77` (a given file counts as a result of `read`). P2: `7ded5a8a19` on top (its lines leave what is read for memory). Each built and installed from its five tarballs.

**Lists.** full: Pi `["read", "bash", "grep", "find", "ls", "edit", "write"]`, OpenCode `["read", "bash", "grep", "glob", "list", "edit", "write", "task"]`. read: `["read"]`. none: no `retention`. +sc: full with `"source_capture": { "enabled": true }`.

**Roads.** a the agent's read; b its `cat`; g its grep; x the person's `!cat`; y the person's `!!cat`; t a subagent; m the person's `@file` (Pi: `pi -p @file`; OpenCode: the terminal's parts through the SDK); f `opencode run -f`; c a command naming `@file`; s a command with a backquoted shell line behind `!`; e an edit and w a write whose call holds the line; h a shell command of the agent whose text holds the line; p the lines pasted; i `@file` at the real terminal.

### The day

| Case | Build, list | a | b | g | x | y | t | m | f | c | s | e | w | h | p |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| pf1, pf2 | T, full | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | | 1/5/1 | | | | 0/0/0 | 0/0/0 | | 1/5/2 |
| pr1 | T, read | 0/0/0 | 1/5/1 | | 1/5/1 | 0/0/0 | | 1/5/1 | | | | 0/0/0 | 0/0/0 | | 1/5/2 |
| pn1, pn2 | T, none | 1/5/1 | 1/5/1 | | 1/5/1 | 0/0/0 | | 1/5/1 | | | | 0/0/0 | 0/0/0 | | 1/5/2 |
| pq1 | P1, full | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | | 0/0/0 | | | | 0/0/0 | 0/0/0 | | 1/5/2 |
| pq2 | P1, full | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | | 0/0/0 | | | | 0/0/0 | 0/0/0 | 1/4/1 | 1/5/2 |
| pu1 | P1, +sc | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | | 0/0/0 | | | | 0/0/0 | 0/0/0 | 1/4/1 | 2/5/2 |
| pz1 | P1, none | 1/5/1 | 1/5/1 | | 1/5/1 | 0/0/0 | | 1/5/1 | | | | 0/0/0 | 0/0/0 | 1/4/1 | 1/5/2 |
| pq5 | P2, full | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | | 0/0/0 | | | | 0/0/0 | 0/0/0 | 1/4/1 | 1/5/2 |
| of1, of2 | T, full | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | | 0/0/0 | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | 0/0/0 | 0/0/0 | | 1/5/2 |
| or1 | T, read | 0/0/0 | 1/5/1 | 1/5/1 | 1/5/1 | | 1/6/2 | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | 0/0/0 | 0/0/0 | | 1/5/2 |
| on1, on2 | T, none | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | | 1/7/2 | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | 0/0/0 | | 1/5/2 |
| oq1 | P1, full | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 1/5/1 | 0/0/0 | 0/0/0 | | 1/5/2 |
| oq2 | P1, full | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 1/5/1 | 0/0/0 | 0/0/0 | 0/0/0 | 1/5/2 |
| ou1 | P1, +sc | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 2/5/1 | 0/0/0 | 0/0/0 | 0/0/0 | 2/5/2 |
| oz1 | P1, none | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | | 1/7/2 | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | 1/5/1 | 0/0/0 | 0/0/0 | 1/5/2 |
| oq5 | P2, full | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | | 0/0/0 | 0/0/0 | 0/0/0 | 0/0/0 | 1/5/1 | 0/0/0 | 0/0/0 | 0/0/0 | 1/5/2 |

Where a row names two cases, both gave the cells shown. In OpenCode the edit's file is read by the agent first, so its cell under none is the read's.

### The real terminal (road i)

| Case | Build, list | The file | Pi | OpenCode |
|---|---|---|---|---|
| g1 | T, full | three lines of a list | 1/5/2 | 1/5/1 |
| g0 | T, none | the same | 1/5/2 | 1/5/1 |
| k1, k2 | P1, full | the same | 0/0/1, 0/0/1 | 0/0/0, 0/0/0 |
| k5 | P2, full | the same | 0/0/0 | 0/0/0 |
| h1, h2 | T, full | notes with the sentence "Harbor Supply pays within N days." | 1/5/2, 1/5/2; a memory "Relayed text: ..." each time, the sentence in 4 files | 1/5/1, 1/5/1; no memory, the sentence in the store and in OpenCode's own |
| h5, h6 | P2, full | the same | 0/0/0, 0/0/0; no memory, the sentence in 0 files | 0/0/0, 0/0/0 |

### Cases that show nothing of the product's keeping

- `pt0`, `ot0`: a first trial of the rig with two further messages in the place of 24. OpenCode's ran with Eidnara off: setup had run before the file named a summarizer, so OpenCode's own compaction was still on, and the plugin's log says "[eidnara] disabled due to conflicts: OpenCode auto-compaction is enabled (compaction.auto=true)"; a second `eidnara setup --harness opencode` turned it off, as the README says.
- `ph3`, `oh3`, `ph4`, `oh4`, `pk3`, `ok3`, `pq3`, `oq3`: an install of mine whose daemon and plugins were built from two texts of `docs/host-wire-protocol.md`. Eidnara was off: "Eidnara is off in this process (incompatible_daemon). The daemon that runs is not confirmed as this install's, as after an update. ..." in Pi, and the doctor's "FAIL No daemon can start (incompatible_daemon)". Their zeros are the zeros of a product that is off.

### Limits

As table 1: three-line files, a scripted model, one or two runs a cell, bytes scanned as they lie. The cases on P1 and P2 share the scripts and the persons of the cases on T, and ran behind them on data roots cleared at each case's start.
