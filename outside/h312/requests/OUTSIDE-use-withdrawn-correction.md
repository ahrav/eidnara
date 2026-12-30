OUTSIDE use: a correction that the person took back keeps the earlier rule replaced, and the documented cure leaves the project with neither rule

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h312 (use, ergonomics), 30 December 2026, x86_64 Linux. Build: `origin/main` at `2879a144648bdb7da350e20e5b337a0eb3131741`, built and installed by the README's Install block into a HOME of its own for each person; Pi 1.12.0 (its terminal in a tmux pane, its RPC mode for the typing), OpenCode 1.19.6 (its server, and its terminal in two cells), Node.js 24.24.0. The model is scripted: a peer of the seat's own answers as Amazon Bedrock behind a proxy (seat h303's rig, changed), so the reading for memory is the product's own call and the answer is what a model that follows the capture instructions gives for these sentences (a second sentence on the same matter with another value names the stored one under `replaces`). Two persons a harness, one run a cell a person.

**What I saw.** A person states a rule in one session ("Always deploy the service of area topcp04 from the branch qzep04x."). In a later session the person types a correction ("Deploy the service of area topcp04 from the branch qzcp04x from now on."), sees that it was wrong, and takes the message back with the harness's own keys. To the person the earlier rule stands. To the product the correction stands: in every cell in which the withdrawn correction had been read for memory, a new session is served the correction as "User stated", and the earlier rule is on no surface.

Counts, both persons of each harness, cells without an edit and without a redo:
- Pi (tree step back, fork, session deleted in Pi's list; withdrawn while the reading was under way, after it, after a fold, with a summary of earlier turns left standing, and while the message waited behind a refused reading): 24 of 24 cells. The withdrawn correction is in the block, in the agent's search and in the list as `block`; the earlier rule is in none of the three.
- OpenCode (undo, revert to an earlier message, fork, session deleted): 28 of 32 cells, two of them typed at OpenCode's own terminal (`/undo`, then ctrl+x u twice; its list of sessions, ctrl+d twice). The other 4 are the session deleted before its reading for memory was answered: there the correction never became a memory and the earlier rule was never replaced.
- In no cell did an earlier rule that had been replaced come back.

**The run that shows it (Pi, person p1, cell 04, fork, reading under way at the withdrawal).** Typed in session "earlier", 03:14 UTC: `Always deploy the service of area topcp04 from the branch qzep04x.` Typed in the cell's session, 03:17:12 UTC: `Deploy the service of area topcp04 from the branch qzcp04x from now on.`, then Pi's `fork` from the message ahead of it. A new session at 03:20 UTC, its first request, the lines of the `<project-memory>` block on that matter, word for word:

```
mem_c41cb7645f1fe63cc7c83bb6a1131ac2: User stated: Deploy the service of area topcp04 from the branch qzcp04x from now on.
```

`grep -c qze` over that whole block: 0 (twelve earlier rules were typed, each was corrected in a cell, none is in the block). Then, in a new Pi session, what each command says of the earlier rule (`out/cmds/p1-show-earlier-04.json`):

```
> /eidnara-memory-mark list qzep04x
No memory of /data/tsw/tmp/h312.uuFAAx/p1/work/shop has "qzep04x". A rejected memory is not listed, and one that a correction replaced can be missing as well.

> /eidnara-memory-mark show mem_6e5c90f65ec634eb6e169d4fc05b75a2      (the earlier rule's own id)
mem_6e5c90f65ec634eb6e169d4fc05b75a2 is an earlier version of mem_c41cb7645f1fe63cc7c83bb6a1131ac2; this answer is for the newest.
- mem_c41cb7645f1fe63cc7c83bb6a1131ac2
  block: User stated: Deploy the service of area topcp04 from the branch qzcp04x from now on.

> /eidnara-memory-mark show mem_c41cb7645f1fe63cc7c83bb6a1131ac2      (the withdrawn correction)
- mem_c41cb7645f1fe63cc7c83bb6a1131ac2
  block: User stated: Deploy the service of area topcp04 from the branch qzcp04x from now on.
Source, as the stored line names it:
  who spoke: the user
  session: 01a2c4f3-9df4-7316-813f-23f0fca6de25
  message: 9e5d45fd
  quoted sentence: "Deploy the service of area topcp04 from the branch qzcp04x from now on."
It can enter the block.
```

So no command shows the words of the earlier rule, also not to a person who kept its id, and `show` of the correction does not say that it replaced anything. The agent's search by the matter ("deploy service branch area topcp04") returns the correction and not the earlier rule (`out/looks/p1-first.json`, key `cell-04-fork-A/c`).

**The documented cure, tried.** The README has two sentences for a message taken back (lines 55 and 84 at the tip): "Undo takes a message out of the conversation and not out of memory, so its rule can come back too. Mark it as stale to end that." and "A rule stays in memory where you undo the message in which you typed it, or go back ahead of that message in Pi's tree: mark it stale." Done as written on the withdrawn correction of cell 02 in each harness:

```
Pi:        /eidnara-memory-mark list topcp02            (1 line: the id)
           /eidnara-memory-mark mark_stale mem_f590c5609b1f4bd4fab8dccedca90027   (1 line, and Enter in the dialog)
OpenCode:  /eidnara-memory-mark list topco02
           /eidnara-memory-mark mark_stale mem_130a70e262d6e1053e7f48a328e62924
           /eidnara-memory-mark mark_stale mem_130a70e262d6e1053e7f48a328e62924 --yes
           -> "Eidnara Memory: Applied ... Disposition active -> stale ... To have it back, state the rule again."
```

A new session behind it, both harnesses (`out/tables/p1-after-stale-02.md`, `o1-after-stale.md`, row 02): the correction is `stale, not in block` in the list and in neither the block nor the search; the earlier rule is in none of the three. The project now has no rule on the matter, and nothing said so: the confirmation names "auto_inject: visible -> hidden" for the correction and no word of the rule it had replaced. `explicit_reject` on a withdrawn correction ends the same way: the correction leaves every read and the earlier rule is on none (Pi cell 10, OpenCode cell 07, one try each; `out/looks/*-after-reject-c.json`).

**What brings the earlier rule back, tried, with the steps counted.** One typed line: the earlier rule stated again as a plain sentence, in a session of the project. Tried five times, each took (Pi cell 02 behind the stale mark, cell 05 with no mark, cell 10 behind a reject; OpenCode cells 02 and 08 likewise): the reading for memory named the sentence, with `replaces` where the correction was still shown to it, the list then shows a new memory with a new id (`mem_ce78bf5bb31a2213d9b52d4c837d430f  block: User stated: Always deploy the service of area topcp02 from the branch qzep02x.`), a new session has it in the block, and the withdrawn correction is off the list. It works only where the person knows three things that no surface tells: that the correction was kept, that it took the earlier rule's place, and the earlier rule's words, which only the harness's own transcript of that earlier session still shows. Counted from the withdrawal for a person who follows the README: 3 typed lines in OpenCode or 2 lines and one Enter in Pi for the stale mark, which leave neither rule, then the fourth (third) line with the earlier rule's words from memory.

**What the session of the withdrawal itself has.** Right behind the withdrawal the request holds neither rule: the correction's message is gone, the block leaves out what its own session stated, and the earlier rule is replaced (`out/cells/p1-cell-02-tree-B.json` and `o1-cell-02-undo-B.json`, `nextRequest.places`: none of the cell's words; the same in the session opened again 15 minutes later, `p1-reopen-cell-01-tree-A.json`, `o1-reopen-cell-01-undo-A.json`). When the person works on in that session until Eidnara next folds it, the withdrawn correction comes into its block, and the harness shows no such message (`p1-refold-cell-01-tree-A.json`: turns 1 to 5 hold none of the cell's words, turn 6, the first with a summary, holds `qzcp01x` in the block; `o1-refold-cell-01-undo-A.json`: turns 1 to 7 none, turn 8 `qzco01x` in the block; `harnessShows: []` in both). Where a summary of turns ahead of the correction still stands in the session, the very next request behind the withdrawal has the correction in its block (`p1-cell-15-tree-M.json`, `o1-cell-22-revert-M.json`: `qzcp15x: block`, `qzco22x: block`, one summary, the harness shows none of the cell's words). A fork made from ahead of the correction, once the correction was read, has it in the block of its first request (`p1-cell-05-fork-B.json`, `o1-cell-11-fork-B.json`). So for one withdrawn correction the agent works by no rule, by the withdrawn rule, or by the withdrawn rule from the first request on, by which session it is and how long it has run; in none does it work by the rule that the person believes stands.

**Where it stands in the code.**
- The replacement is applied when the reading's answer is stored (`crates/daemon/src/memory_capture.rs`, the checks on `replaces` near line 1826 and the plan's commit), and nothing ties it to the life of the source message afterwards. The memory keeps the session and the message it came from (`show` prints both).
- Both plugins are told of the withdrawal and use it for the window alone: `packages/opencode-plugin/src/hooks/context/event-handler.ts:403` (`message.removed`: the compaction marker, the token cache, the work metrics) and `packages/pi-plugin/src/index.ts:2460` (`session_tree`: the refusal notices).
- A session's own statement joins its block by `as_folded` in `crates/daemon/src/transform.rs` (line 737, "An own statement joins where the request does not send its message behind that history"): a message taken back is not sent either, which is how the withdrawn correction comes into the block of its own session at the next fold.
- `packages/opencode-plugin/src/shared/memory-list.ts:402` ("one that a correction replaced can be missing as well") and `packages/opencode-plugin/src/shared/earlier-version.ts:25` ("is an earlier version of ...; this answer is for the newest") are the two sentences a person meets when looking for the earlier rule; neither shows its words.
- README lines 55 and 84 give "mark it stale" as the cure for a message taken back and do not part a correction from any other rule.

**What I would change, smallest first.**
1. The README's two sentences: a correction that you took back has replaced the earlier rule; marking it stale leaves the project without either; state the earlier rule again, in its own words.
2. `/eidnara-memory-mark show` of a memory that replaced another says so and prints the replaced rule's words and id; `show` and `list` by an earlier version's id print that version's words beside the newest. The store keeps them ("The text of a replaced rule stays in the store").
3. The answer of `mark_stale` on a memory that replaced another says that the rule it replaced does not come back, and gives the line to type.
4. Where a plugin is told that a message is gone (`message.removed`, `session_tree`) and a memory of the project names that message as its source, one notice in that session names the memory, says whether it replaced another, and gives the command. This is the same word that the README asks the person to know unasked.

**Beside the project's record (read at 04:43 UTC, behind the filing; the request `OUTSIDE-use-beside-the-record.md` says more).** `docs/DECISIONS.md` D95 (line 2040) lets a statement stay when its turn is taken back, because "Taken back with the first message it would be gone without a word, while one that stays is seen in the list and can be marked", and D132 (line 2716) rejects hiding a rule whose message the user undid: "README says what ends it." Both speak of a rule. For a correction the reasons run the other way: the correction that stays is what makes a rule gone without a word, the earlier one, and what the README says ends the correction and leaves neither. No decision of the record and no sentence of the README names a correction that was taken back; this finding is that case.

**Beside the tickets in work (branch names and their diffs against the default branch, read at 04:33 UTC; none is in the build I walked).** `eid/eid-1/2170-says-what-capture-replaced` has the session say behind the turn which rule a correction replaced ("Memory replaced this rule with what you said:"). Once it lands, the person is told of the replacement at the turn of the correction, by the replaced memory's id on a line of its own (`correctionNotice` in `packages/opencode-plugin/src/shared/memory-capture.ts` on that branch); it says nothing at the withdrawal and changes neither cure, and since `show` of an earlier version's id answers for the newest, the earlier rule's words would still stand on no surface. `eid/eid-1/2264-taken-back-rule-gates` holds an open session to a rule that was taken back through the product (another session's memory tool, the operator's command); a message taken back with the harness's keys is not among its acts. `eid/eid-1/2368-own-session-told` tells a session of its own rules that changed since they were stated, where the session still has the message.

**Limits.** One scripted model, which names a second sentence on a stored matter under `replaces` each time; a real model does so when it reads the sentence as a correction, so the count of cells is a count of this walk and no rate. One project a person, small (about 60 memories), a standard installation without ranked search. OpenCode's undo, revert, fork and delete were asked of its server as the terminal's keys ask them (`POST /session/<id>/revert`, `/unrevert`, `/fork`, `DELETE /session/<id>`), and typed at OpenCode's own terminal in two cells (o1, cells 21 and 23), which agreed. Pi's tree and Pi's list were typed at its terminal in a tmux pane; Pi's fork was asked over its RPC mode. Nothing was measured for time. The rig, the records of every cell and the tables stand under `~/research/outside/h312/` on the seat's host and on the branch `eid-outside/eid-1/outside-h312-ergonomics` (`outside/h312/`), and the table of all cells is the request `OUTSIDE-use-table-1.md`.
