OUTSIDE use: the table of two hands on one memory, part 2 of 2 (the agent's notes, findings, a host's record, the session note, the restart, the next morning)

## What I need

Nothing. This is an outside seat's result table for the lead; part 1 holds the setup and the rows of what a person typed.

## What I have

Seat h277 (use, ergonomics), build `ad82686441a682788aedb43cf2cfabff772b0bde`, as part 1 says. 15 runs a cell; "of 15" counts runs.

### A note of the agent's memory tool, a finding with its evidence

| # | Memory, cell | Hand 1 + hand 2 | What stood at the end (of 15) | The loser was told | Both told yes? |
| --- | --- | --- | --- | --- | --- |
| 22 | tool note, `note-revise-revise` | Pi's agent `revise` to birch + OpenCode's agent `revise` to cedar | one note: birch 11, cedar 4; the first commit wins | `Error: memory not found or not visible from this project: mem_X` 14; `Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.` 1 | no |
| 23 | finding with evidence, `finding-revise-revise` | the same, each with `evidence` | birch 10, cedar 5 | not found 14, superseded 1 | no |
| 24 | tool note, `note-same-words` | both `revise` to birch | birch 15 | the second, 15 times, an error (not found 14, superseded 1), though the note holds the words it asked for | no |
| 25 | no memory yet, `note-new-same-words` | both `create` the same words | two notes of the same words 15 | nobody | yes; stored twice. A later `revise` of one leaves the other |
| 26 | tool note, `note-revise-archive` | Pi's agent `revise` + OpenCode's agent `archive` | the revised note 10; nothing 5 | archive behind the revise: not found 10. Revise behind the archive: not found 4, `Error: The object was retracted; read again and choose a live object. ...` 1 | no |
| 27 | two tool notes, `note-merge-archive` | Pi's agent `merge` of both + OpenCode's agent `archive` of the first | the merged note 10; the second note alone (umber) 5 | archive: not found 9, superseded 1. Merge: not found 4, retracted 1 | no |
| 28 | tool note, `note-mark-revise` | OpenCode's person `mark_stale <id> --yes` + Pi's agent `revise` | **the note live and unmarked, birch, 15** (finding: the agent's revise takes the mark off) | mark behind the revise: `Not Applied` with the newest id, 4 | 11 of 15: mark `Applied ... Disposition active -> stale`, revise `"outcome":"applied"`; the mark is gone |
| 29 | finding, `finding-dispute-revise` | OpenCode's person `mark_disputed <id> --path README.md@<oid> --yes` + Pi's agent `revise` | the finding with the label `inferred`, 15 | `Not Applied` 3 | 12 of 15: mark `Applied ... Disposition active -> disputed`, revise applied; the dispute and its evidence are gone |
| 30 | tool note, `note-erase-revise` | operator `erase-record` + Pi's agent `revise` | nothing 15 | revise behind the erase: not found 11, retracted 1 | 3 of 15: revise applied, then erased with the note (an erase takes every revision; the agent is not told) |
| 31 | tool note, `note-typed-vs-tool` | Pi's person types "For T we use birch." + OpenCode's agent `revise` to cedar | both stand 15: a rule of the user's (birch, in the block) and the note (cedar, search); the typed sentence does not reach the note | nobody | yes; two memories say the opposite |

### A record that a host seeded (`eidnara-host gateway --seed`, lineage of the host's own)

| # | Cell | Hand 1 + hand 2 | What stood at the end (of 15) | The loser was told | Both told yes? |
| --- | --- | --- | --- | --- | --- |
| 32 | `seed-correct-revise` | the host's `correct` to birch + Pi's agent `revise` to cedar | birch 12, cedar 3. The agent's tool rewrites a host's record as its own note | the tool: not found 11, superseded 1. The host: `eidnara-host gateway: seeding rejected (invalid: not_found); nothing was written` 3 | no |
| 33 | `seed-retire-revise` | the host's `retire` + OpenCode's agent `revise` | nothing 12, cedar 3 | the tool: not found 12. The host: `not_found` 3 | no |
| 34 | `seed-erase-correct` | operator `erase-record` + the host's `correct` | nothing 15 | the host behind the erase: `not_found` 8 | 7 of 15: the host's `correct` printed its id and revision, then the erase took it |
| 35 | `seed-correct-correct` | one host's `correct` to birch + a second host's to cedar | birch 9, cedar 6 | `seeding rejected (invalid: operation_key_reused); nothing was written` 15: the word for a writer's own resend, said to a second writer with other words | no |
| 36 | `seed-mark-correct` | Pi's person `mark_stale <id> --yes` + the host's `correct` | the record live with `inferred`, birch, 15 | mark behind the correct: `Not Applied` 6; crossing it: `Commit Refused ... (invalid:not_found)` 1 | 8 of 15: mark `Applied`, correct done; the mark is gone |

### A session note (`eidnara_note`), one Pi session open in two windows (`pi --session <id>`), 11 pairs each (`rig/probe-notes.ts`)

| # | Hand 1 + hand 2 | What stood | The loser was told | Both told yes? |
| --- | --- | --- | --- | --- |
| 37 | `update` to birch + `dismiss` | dismissed 11; with the new text where the update came first | update behind the dismiss: `Error: Note #N not found in your session/project or has no compatible fields to update.` 5 | 6 of 11: `Updated note #N: ...` and `Note #N dismissed.` |
| 38 | `update` to birch + `update` to cedar | the later text: birch 6, cedar 5 | nothing: both `Updated note #N: Revisit T after <its own word>.` | **11 of 11**; the earlier text is gone |
| 39 | `dismiss` + `dismiss` | dismissed 11 | `Error: Note #N not found in your session/project or already dismissed.` 11 | no |

An OpenCode window of the same project is no hand here: it reads `No session notes or conditional notes.` and its `update` and `dismiss` of the note's number answer the errors of rows 37 and 39.

### The confirmation, at a person's pace (`rig/probe-confirm.ts`, 4 runs each)

| # | Memory | The marking hand, the other hand | The marking hand was told at its yes | What stood |
| --- | --- | --- | --- | --- |
| 40 | typed rule | Pi asks in its dialog (`Apply mark_stale to mem_X ... active -> stale`); while it stands 2.6 s, OpenCode types cedar | 4 of 4: `Eidnara Memory: Commit Refused` / `The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)` | cedar live in the block |
| 41 | typed rule | OpenCode answers `Confirmation Needed` with the line that ends in `--yes`; Pi types cedar; then the `--yes` line | 4 of 4: `Not Applied` / `mem_X is an earlier version of mem_Y ...` / `To mark the newest version, run: ...` | cedar live in the block |

### The daemon restarted between the two answers (one run in each of 37 cells)

`eidnara daemon restart` answered `Daemon restart: running (started) Effects: stop_committed=true start_committed=true ...` each time. The open Pi and OpenCode windows said nothing of it, and the second hand's act was answered by the new daemon as a second hand's act is at any later time: every restart run's outcome is one of its cell's outcomes for a second hand that comes behind (rule: the later sentence stood; note: `memory not found or not visible`; mark: `Not Applied` with the newest id or `Applied`). No act took effect twice and none was lost. The host's tool-mode server answered its next Find `{"results":[],"sources":[{"outcome":"unavailable","source":"memory"}]}` and ended, as the README says of a lost daemon; a new launch read the state (once in each cell).

### How a person finds out the next morning that the other hand had been there

- By the list: `/eidnara-memory-mark list <a word of the rule>` shows the memory as it stands, with the other hand's words. It does not show that there were other words, when it changed, or that a mark was on it.
- By an id they kept: `show`, `list` and the tool's `get` under the id they acted on say `mem_X is an earlier version of mem_Y; this answer is for the newest.` For a captured rule `show` then names the session and the message of the newest version ("who spoke: the user / session: ... / message: ... / quoted sentence: ...") and ends "This answer says no time; the harness has it". For a note: "No source is kept: the memory tool or a gateway wrote this memory."
- Where the memory went (archived, rejected, retired, erased): the list says `No memory of <project> has "T". A rejected memory is not listed, and one that a correction replaced can be missing as well.`, the tool's `get` puts the id under `missingObjectIds`, the host's Read says `missing`. None says which of these happened or that another hand did it.
- By nothing else: no notice came to either window in any of 555 pairs but row 17's; no surface lists a memory's versions or the replaced words; the status of the harness whose correction is held back has the one hint, `1 message waits to be read for memory` (see that finding).

### The lead's five things, by row

1. Both are told yes and one is gone: rows 1 to 3, 18 and 20 (`Noted.` twice, one sentence on no surface); 28, 29 and 36 (the person's mark); 38 (the session note); 11, 30 and 34 (behind an erase, which is an erase's work).
2. The loser is told nothing, or a sentence that sends them the wrong way: every typed loser (nothing); the agent's tool (`memory not found or not visible`, 109 of 118); Pi's dialog (`Commit Refused ... does not exist`, row 40); row 17's notice ("You took this rule out of memory before") to the person who did not.
3. Two memories that say the opposite and both stand: rows 6 and 16 (both the user's, both in the block); rows 14 and 31 (the user's rule and the agent's note); row 25 (the same note twice).
4. A correction that landed on the version the other hand had just replaced: it is not lost and not refused: it waits and lands at that harness's next message, also over a newer correction (finding `OUTSIDE-use-held-back-correction-lands-over-newer`; rows 1 to 3, 18, 20).
5. The next morning: the section above.

### Limits

One build, one host, one run of each cell (15 pairs), a scripted model that answers in a millisecond: the offsets at which two acts cross are those of this rig, and with a real model the capture's window is seconds wide (shown once with a 3 s extraction). Pi beside OpenCode throughout; two Pi windows only for a correction of a standing rule and for the session note; OpenCode beside OpenCode not tried. The seeding mode is test support and stands in for a host's writes, since the tool mode reads only and the contract's `write` is in work (#2096). Not tried: `quarantine` and `contradict` marks, the agent's `dispute` action (not offered by default), ranked search (the install has none), memory review, two principals on one memory.

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/` (`rig/`, `out/summary.md`, `out/counts.txt`, `out/cells/*.json`, `out/probes/*.json`); the same under `~/research/outside/h277/`.

Behind the first filing: OpenCode beside OpenCode and Pi beside Pi were tried for typed sentences (`OUTSIDE-use-crossing-is-between-harnesses`: 36 pairs, none crossed), and the answers of rows 22 to 27 and 40 are the scope that ticket #2070 left as it was (`OUTSIDE-use-loser-sentences-scope-of-2070-and-prototype`, with a measured prototype of the tool's answer).

### Four more cells and the session note across a restart (behind the first filing, 18:37 to 18:44 UTC)

| # | Memory, cell | Hand 1 + hand 2 | What stood at the end (of 15) | The loser was told | Both told yes? |
| --- | --- | --- | --- | --- | --- |
| 42 | rule corrected once, `corr-erase-correct` | operator `erase-record` under the rule's first id + Pi types birch | birch stands as a new rule 13; nothing 2 (the correction landed first; the erase under the first id took the whole chain) | the typist `Noted.`; the operator `pending` on the first run, as in row 11 | in 2 runs the typist was told `Noted.` and the sentence was erased |
| 43 | rule corrected once, `corr-correct-reject` | Pi types birch + OpenCode `explicit_reject <newest id> --yes` | birch live 15 (behind a reject under a key of its own, 11; correction first, 4) | reject behind the correction: `Not Applied` with the newest id, 4 | 11 of 15, as in row 7 |
| 44 | finding with evidence, `finding-revise-archive` | Pi's agent `revise` + OpenCode's agent `archive` | the revised finding 6; nothing 9 | archive behind the revise: `memory not found or not visible` 6. Revise behind the archive: `The object was retracted; ...` 6, not found 3 | no |
| 45 | plan, `plan-erase-change` | operator `erase-record` + Pi changes the plan to birch | the new plan `open work`, birch, 15 (also where it was typed up to 600 ms ahead of the erase) | the typist `Noted.` | no loser: the erased plan is gone and the new one stands |
| 46 | session note, one Pi session in two windows, `eidnara daemon restart` between the two answers (`rig/probe-notes-restart.ts`, one run each) | `update` then `dismiss`; `update` then `update`; `dismiss` then `update` | dismissed with the new text; the later text (cedar); dismissed | the last one: `Error: Note #37 not found in your session/project or has no compatible fields to update.` | yes, yes, no: as rows 37 to 39 without a restart |

These five are not in the counts of the other requests: `out/counts.txt` is of the first filing's 37 cell runs, `out/counts-all.txt` holds these cells too.

