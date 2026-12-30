OUTSIDE use: behind a change of her own file, the status of the session that stayed open says one thing and the daemon does another

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h331 (use, usability), host x86_64, a build of the default branch at `e35d9790bf180de42d7945097c2d78759d98acc8` installed by the README's Install block, Pi 1.12.0 and OpenCode 1.19.6 behind a scripted model, each cell on a data root, a configuration home and a repository of its own. A person who "sets the four as she likes" also sets them anew while a session is open. I turned one switch at a time in the user file with a session open (eight turns a harness, each run twice: `bun flip16.ts`, records `out/<pi|oc>-f<from>-t<to>-r<1|2>.json`; three probes with a long session, twice: `bun probe16.ts`, `out/*-pflipfold-*.json`; one probe of capture turned on, twice: `bun capon16.ts`, `out/*-pcapon-*.json`), and read `/eidnara-status` in the session that stayed open. The daemon follows the file as it is now; the open session's status speaks of the file as the plugin loaded it. In four of the eight turns the status then says the opposite of what runs, or nothing. The two runs agree in every line cited.

**1. The summarizer's key taken out (`history_summarizer.disable: true` removed; capture on). The status says that nothing is taken and that the messages wait; they were read 5 s after the change.** Pi, `out/pi-f1101-t1111-r1.json`: the file is changed at 11:19:15; the scripted model gets three extraction requests at 11:19:19 to 11:19:20 (`memory_capture`, the first with R1 "ostrava" that had waited, the second with R2 "zq17" typed behind the change); `/eidnara-status` at 11:19:37 in the same session:

```
**Compaction:** disabled (history_summarizer.disable is true). Pi's own compaction, if it is on, owns the context window.
...
- Memories: 2

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. history_summarizer.disable is true: no history is folded, no memory is taken from new messages, and none is reviewed. The harness's own compaction may be off as well. What you say still waits and is read once you take the key out; a message can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case. To keep none of it, set memory.auto_capture to false.
```

and `/eidnara-memory-mark list` at 11:19:41: "2 memories of …", `block: User stated: Always name temporary files with the prefix zq17.`, `block: User stated: We always deploy from the branch named ostrava.` OpenCode, `out/oc-f1101-t1111-r1.json`: changed at 11:19:09, two extraction requests at 11:19:14, the status at 11:19:27 holds the same **Memory** sentence beside its own line `- On disk: Eidnara folds (summarizer chain: …)`, and the list at 11:19:27 holds the two rules. So the person who did what the status tells her ("read once you take the key out") is told by the same status, until she starts the harness anew, that it has not happened.

**2. Capture turned on (`memory.auto_capture: false` removed). The status says that capture "takes nothing from what you say in this session now"; what she says then becomes two rules of the block when the session is opened again.** `out/pi-pcapon-0111-1111.json`: changed at 11:29:12; R2 typed 5 s and R3 75 s behind the change; no extraction request in that session; `/eidnara-status` there: `**Memory:** Automatic capture is off: it takes nothing from what you say in this session now.`; a new session (11:30:53) gets the notice "Eidnara takes what you say into memory again. … Capture passes over what you said while it was off." and lists no memory; the first session opened again (11:31:16) starts one extraction request that holds "zq17,kestrelbox", and the list then holds `block: User stated: Never push to the vendor directory named kestrelbox.` and `block: User stated: Always name temporary files with the prefix zq17.` OpenCode (`out/oc-pcapon-0111-1111.json`) the same: 0 requests in the open session, the same status sentence, 2 rules listed once the session is opened again. This is what the README says of Pi ("read for memory only if you open that session again within 48 hours"); the status's sentence says the contrary of it for the minutes behind the change.

**3. Summaries turned off (`compaction.enabled: false`, or `history_summarizer.disable: true`, written while the session is open). Summaries stop at once, as the README's row says; Pi's status has no word of it, and the edit tool goes on taking marks.** `out/pi-pflipfold-1111-1110.json`: a tool's output of 30,762 bytes is marked (`eidnara_reduce`, "Queued: drop §7§"), the file is changed behind the second long turn, fourteen long turns of 40 KB follow. Requests grow from 133,919 to 670,108 bytes with 0 summarizer requests (the control with capture turned off in place of it, `out/pi-pflipfold-1111-0111.json`, gets its first summary at long turn 7 and 7 summarizer requests); the marked output stands in all of them. `/eidnara-status` behind fourteen long turns, whole but for the paths:

```
### Module Cache
- Usage: 157,250 / 150,000 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Context: 157.3k / 150k usable (104.8%) — window 200k − 50k output reserve [shared_upfront]
### Tail Hygiene
- Reclaimable / eligible: 0.0% · 0 / 18 tok
**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
```

No **Compaction** line (0 of 2 statuses behind the change name `compaction.enabled`; the same with `history_summarizer.disable`, `out/pi-pflipfold-1111-1101.json`, where the memory line says "58 messages wait to be read for memory" and names no cause), the footer reads `eidnara: 177.8K (119%) · on`, and a second mark is answered "All requested tags were already queued or processed. No new action is needed." with a reminder in the tool's answer: "You have ~28k tokens of tool output you have not reduced. When you are done with earlier outputs, dropping them with eidnara_reduce keeps context lean." Nothing is dropped up to 119 percent. With 21 long turns (`out/pi-pwindow-1111-1110.json`) the provider refuses one request as too long at long turn 20, and Pi compacts by itself (2 requests) and sends the turn again (100,926 bytes, with no summary of Eidnara's and without the rule typed at the session's start). OpenCode's status does say it in the same state (`out/oc-pflipfold-1111-1110.json`): `- Daemon: fold authority eidnara, summarizer stalled (compaction off at the last pass); … last history_summarizer: no fire: compaction_off`, `- On disk: OpenCode's native compaction folds (compaction.enabled is false)`, `- Plugin startup: Eidnara folds (…)`; at the window (`out/oc-pwindow-1111-1110.json`, long turn 19) its toast names `/compact`. The README says of `"enabled": false` in an open session that "the status names `enabled` as the cause"; for these two keys Pi's status names nothing.

The four other turns agree with their status: capture turned off stops the reading in the open session at once and the status says so; the block turned off or on holds from the harness's next start; `compaction.enabled` turned on brings the fold and `eidnara_reduce` back at the harness's next start, and the status of the open session says "disabled" until then, as it does for the fold behind the summarizer's key taken out (OpenCode shows the file's value beside it as "On disk").

**Where it stands.** The memory sentence is `memoryExtractionNotice` in `packages/opencode-plugin/src/shared/memory-capture.ts` (L521 to L533), which reads `config.history_summarizer` of the load; `currentExtractionNotice` below it reads the files anew for capture's own no and not for the summarizer's key. The sentence "takes nothing from what you say in this session now" is built from the same load. Pi's compaction line is `packages/pi-plugin/src/commands/eidnara-status.ts` L168, printed from `deps.compactionOff` of the load alone; the daemon's own word for the state, "summarizer stalled ({why} at the last pass)" (`crates/daemon/src/lib.rs` L8731), reaches OpenCode's status (`packages/opencode-plugin/src/shared/fold-authority-status.ts`) and not Pi's.

**What I would change.** (a) The memory line of the status reads the file as it is now where it names a cause: with the key out it says that the messages are read, or that this session's plugin still holds the key and the daemon reads all the same. (b) Where capture is on in the file and off in the load, it says that what is said now is read once the session is opened again, in place of "takes nothing". (c) Pi's status prints the daemon's `stalled` word and the file's value beside the load's, as OpenCode's Fold Authority section does, and `eidnara_reduce` answers that no drop is carried out while the fold is off, in place of the reminder to drop more.

**Limits.** A scripted model; 54 runs of 1 to 4 minutes (32 turns, 12 long-session probes, 4 of capture turned on, 4 of the mark, 2 to the window's end, the last run once); the open session is Pi's RPC mode and OpenCode's server without a terminal, so a notice that only a terminal shows is not in the records (the toasts that OpenCode's event stream carries are). The switches were turned one at a time from all four on, or back to it.
