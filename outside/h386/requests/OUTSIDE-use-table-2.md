OUTSIDE use: the table of the named person's story (O5.5), part 2 of 2

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Part 1 (`OUTSIDE-use-table-1.md`) holds the two tables. This part holds the person's road step by step, each case in which the statement was not met, each sentence of the documents that a run met, the trials, and the limits. Build `f33db02f65648f12846cb86cc0eedf018649dc23`; records `outside/h386/runs/` on the branch `eid-outside/eid-1/outside-h386-usability` and `~/research/outside/h386/`.

### The person's road in the commonest case (`naa`), with the documents in hand

The README speaks of the name in its section on two people on one machine, which a person who works alone has no reason to read, and gives the setting in Configuration, 1,250 lines below the install; so the name comes after her first decisions.

| Step | What she does | What the documents tell her to expect | What she saw | Verdict |
|---|---|---|---|---|
| 1 | Types the decision in the first harness, no name set | It is read for memory | Stored; the list shows it | as told |
| 2 | Writes `"principal": "alice"` into the user file | "What was captured before you set it still belongs to the project." | Nothing is shown; nothing needs to be | as told |
| 3 | Opens the second harness behind a restart of the daemon and asks | The project's rule is given to her session | The block holds the decision | as told (retrieved) |
| 4 | Types the correction | README, on the memory tool: "To change a rule of yours, state the new rule in a plain sentence, which normally replaces it while memory capture is on". Configuration, 1,600 lines on: a correction "of what you said before you set the name, is kept for you alone and leaves the old memory as it is" | No toast, no notice. Pi's footer reads `eidnara: 20 (0%) · on` (`run8/naa-OpenCode-root.json`). The correction is stored beside the decision | the path misleads: the first sentence is what she reads at the tool, the second she has to know of |
| 5 | Opens the first harness behind a restart and asks | The correction | The block holds both rules, the correction first with `(for this user alone)`, with no word on which is newer | the path stops: the agent has two rules |
| 6 | Starts the host's task again | The header of `resumed_task.rs`: it "asks the memory what that record says now" | `"told":"content"` with the old decision, status 0, no line of its own | not met, and nothing says so |
| 7 | Looks for the cause: `/eidnara-memory-mark list` | Configuration: the list says `yours` or `the project's` | "block, yours: ... kw83" and "block, the project's: ... zq17" | as told; the first surface that shows the two |
| 8 | The README's cure: `/eidnara-memory-mark mark_stale <id>`, and its confirmation | It "takes one of the project's out of everybody's block" | Block: the correction alone. The task without her name: status 1, `only a record marked `outdated` is left; no result`. The task with `--principal alice` at its second start: the correction, told `content` | the block is cured; the host is not: it needs her name, and is never told `changed` |
| 9 | Or: takes the name out of the file, starts the first harness anew, types the correction again, puts the name back, starts both harnesses anew | No document names this for a correction | Every reader has the correction; all four starts of the task are told `changed` | works; five acts that no document gives her |

Steps at which the path stops or misleads: 4, 5, 6 and 8, of 9. Acts that the cure of step 9 costs: 2 edits of the file, 3 starts of a harness and 1 typed sentence.

### Each case in which the statement was not met

By what the person did, with the schedule and the count of cell runs (runs 1 to 6):

1. She set her name between the decision and the correction (`naa`, 18): the resumed task prints the old decision in all four ways of naming her. Finding `OUTSIDE-use-late-name-keeps-old-decision.md`.
2. Her name is in the file, Pi has read it, and the OpenCode that ran meanwhile has not; OpenCode first (`nan` 10, `nas` 7, `nar` 8): the correction typed in Pi is hers alone, OpenCode's next block holds the old decision alone, and the resumed task prints the old decision. Finding `OUTSIDE-use-opencode-unread-name.md`.
3. The same, Pi first (`ana` 10, `asa` 7, `ara` 6): the decision is not retrieved in OpenCode at all, the correction typed there is a second rule, Pi's next block holds both, and the task that names her at both starts prints the old decision. The same finding.
4. She took her name out between the decision and the correction (`ann`, 5): as 3, with the first harness given the correction alone.
5. In `aaa` and `aan`, where the statement is met for the task that names her twice: the task begun without her name has no result (15 of 15), and the task begun with it and started again without it says that the record is gone (15 of 15). Finding `OUTSIDE-use-task-says-record-gone.md`, with a prototype.

In a workspace with no repository each of these reads as at a checkout's root, and with the harnesses reversed as the rows of table 1 say: no cell differed by place, and the two orders differ only where one harness alone has the name.

### Each sentence of the documents that a run met

Contradicted by a run:

- README, on the memory tool: "To change a rule of yours, state the new rule in a plain sentence, which normally replaces it while memory capture is on". Not so in `naa`, 23 of 23 cell runs with run 7.
- The line of the example itself, `resumed_task: the record is gone or marked outdated; finding again`, said of a record that stands and has no mark: 15 of 15 in `aaa` and `aan`, and 28 of 28 in `ann`, `ana`, `asa` and `ara`. The header says that this can happen; the line does not.

True, and read otherwise by a person in these cases:

- `docs/portable-contract.md` near line 595: "Only a Read that answers `content` confirms the text as current at the revision and in the state it read." In 71 of 71 cell runs the Read answered `content` for a text that its author had corrected.
- README, Configuration: "A session goes by the name read last once its route is opened anew: behind `/reload` in Pi, or behind a restart of the daemon or a changed provider key in either". A restart of the daemon made no session go by the name that the file held: the status read `Name: none` behind it in 8 of 8 cell runs of run 6 (`ara`, `nar`), in Pi and in OpenCode. "Read last" is the harness's own last reading, which the sentence does not say.
- README, Configuration: "`/eidnara-status` says which name its captures go by". OpenCode's says `Name: none` and does not say that the file names alice.
- The header of `typed-walk.ts`: it "Shows ... whether the correction typed there is what the first harness and the gateway's tool mode find behind the next restart". No cell of it sets a name.

Held as written (each in every cell run that reached it): "What was captured before you set it still belongs to the project"; "a correction ... of what you said before you set the name, is kept for you alone and leaves the old memory as it is"; "`mark_stale <object_id>` takes one of the project's out of everybody's block"; "To share one rule with another named person, state it in a new session with the name taken out"; "restart the server after you add, change or remove it"; "the rules kept under it are read only with that name and with version 2 among the Bind's `versions`"; "under version 1 alone or another name the answer leaves it out and does not say so, since its report can still read `complete`"; "In the memory block the line of a statement that is kept for you says `(for this user alone)`"; "it can dispute none of them".

### Trials, and what failed

- The extractor names the old rule under `contests` in place of `replaces` (run 7, 6 cells): no reader changed. A label `disputed` on the old rule needs a rule of the daemon's.
- The prototype of the third finding in the walk (run 7, 8 cells, the example of commit 905aec62fa): each start under another name than the first now ends with `resumed_task: the task was begun under another principal`, and the starts under the first name read as before.
- Typing into Pi within a second of the daemon's restart (run 5): the correction was not read for memory and the cell ended at its wait. I made the instrument wait for Pi's status and did not follow it further; seats h163, h176 and h344 took that minute.
- The instrument's first form waited for a notice of Pi behind `mark_stale ... --yes`, which Pi's RPC mode does not send (4 cells of run 2); run 3 has them whole.

### What the table leaves unestablished

The model is scripted: its extractor names the stored rule that a message changes, also where the prompt offers that rule with `can_replace` false, which a provider's model that keeps to the prompt would not; the store ends the same. The sessions were typed over Pi's RPC mode and OpenCode's server, and what each showed its user is Pi's requests to its screen and footer and OpenCode's toasts, not a terminal's screen. The daemon is the typed walk's fixture daemon, each cell from a fresh data root, on one host; the README's Install block was not walked and no release was run. The name was written by the walk into each harness's own user file, where a person has one file for both. A name with other bytes in the two places, a name read with `{env:}` or `{file:}`, and two people were not run. Which of two rules in one block a provider's model follows is not measured.

**A third part** (the rows of the runs 9 to 13: an extractor that keeps to the prompt, the correction said again, the README's other mark, one limit of the above closed, and the count of all 169 cell runs): `OUTSIDE-use-table-3.md`.
