OUTSIDE use: a mark sent again from another session or the other harness is written again and answered "Applied"; a prototype of four lines records it once

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026. Branch `eid-outside/eid-1/outside-h395-usability`.

**The path walked.** README lines 371 to 373 send a person to `/eidnara-memory-mark mark_stale <object_id>`; lines 81 to 83 give the form for a shell, `opencode run --command eidnara-memory-mark -- mark_stale <object_id> --yes`. A person who is not sure that the mark took sends it again: in the same window, in another one, in the other harness, or by the same `opencode run` line, each run of which is a session of its own.

**What I saw.** Sent again in the same session, the mark is answered "Unchanged ... is stale already, so mark_stale changes nothing. Nothing was written." Sent again from any other session, it is written again: the daemon takes a second commit for a memory that is stale already, and the answer is "Applied" with a new receipt and the line "Disposition stale -> stale". What is served does not change and the count of memories stays; the store's commit log grows by one record a send, and the person is told twice that the mark was applied.

Cells O2 to O9 (`records/phase-o1.txt`; a note of the agent's, `mem_c641a0381c09a551ae8033e7f0a45991`; the plugins' own command code, one process a cell):

```
O2  OpenCode, session oc-none-10:  /eidnara-memory-mark mark_stale mem_c641...
    ## Eidnara Memory: Applied
    Disposition active -> stale, by mark_stale on mem_c641...        Receipt #33.
O3  the agent's get: "knownAsOf":33
O4  Pi, session pi-none-11 (its dialog would answer yes; no question came):  the same line
    ## Eidnara Memory: Applied
    Disposition stale -> stale, by mark_stale on mem_c641...         Receipt #34.
O5  the agent's get: "knownAsOf":34
O6  OpenCode, a third session oc-none-12:  the same line with --yes
    ## Eidnara Memory: Applied
    Disposition stale -> stale, by mark_stale on mem_c641...         Receipt #35.
O7  OpenCode, session oc-none-10 again:  the same line
    ## Eidnara Memory: Unchanged
    mem_c641... is stale already, so mark_stale changes nothing. Nothing was written.
O8  Pi, session pi-none-11 again:  ## Eidnara Memory: Unchanged ... Nothing was written.
O9  the agent's get: "knownAsOf":35
```

The count of `eidnara-host workspace show` stayed 12 through all of them.

In the real OpenCode 1.19.6, two runs of one line (`packages/e2e-tests/tests/rule-file-section-opencode.test.ts`, the test "records a mark once where the person sends it again in another run"): the first answers "Applied ... Disposition active -> stale", the second (run 3 at the tip, word for word) "Error: Eidnara Memory: Applied ... Disposition stale -> stale, by mark_stale on mem_0d64b45657bab9453a4088302ac99019 ... Receipt #10." The same on a rule that stands in the block (`records/explore-opencode-block-rule-list-and-mark.txt`): `-- mark_stale mem_bbbb... --yes` answered "Applied ... active -> stale ... Receipt #5.", and the same line once more "Applied ... Disposition stale -> stale ... Receipt #6."

**The counts.** Sends of a mark to a memory that already had it: from another session, 4 of 4 written again and answered "Applied" (O4, O6, the real OpenCode's note, which the test repeated in each of its 3 runs, and its block rule); from the same session, 4 of 4 "Unchanged", nothing written (O7, O8, and F3, F4 of the result table). The memory's state and the count of memories: unchanged in all 8.

**Where it stands in the code.** `packages/opencode-plugin/src/shared/memory-mark-command.ts`, `runMemoryMarkCommand`: the answer "unchanged" is given only where the daemon holds a receipt under the command's own identity (`repeated`, line 451; the identity is the session's id and the line, `memoryMarkOperationId`), so a first send of a session goes on to the commit though the preview says that the disposition stays (`preview.disposition === preview.previous_disposition`, line 477). The unit test "a user's repeat of a dispute with the same evidence records it once" holds the intent for one session.

**The prototype.** Commit `5a5b9d700c`, 4 lines added and 1 taken out in that function, with a unit test of 27 lines: a mark that cites no evidence (`mark_stale`, `explicit_reject`, `quarantine`) answers "unchanged" where the memory has its disposition already, whichever session sends it; a dispute with evidence is written as before, since other evidence adds something.

| Test | Tip `9d78a21f2e` | With the prototype |
| --- | --- | --- |
| real OpenCode: "records a mark once where the person sends it again in another run" | fails 3 runs of 3 | passes 3 of 3 |
| unit: "a mark without evidence that another session sends again records nothing, and a dispute with other evidence does" | fails against the tip's source | passes |
| `bun test src/shared/memory-mark-command.test.ts src/shared/memory-list.test.ts src/hooks/context/command-handler.test.ts` in `packages/opencode-plugin` | 340 pass on the branch ahead of this commit (the first prototype is in it) | 341 pass, the new test among them |
| `bun test src/commands` in `packages/pi-plugin` | 163 pass | 163 pass |

Records: `e2e-section-opencode-tip-run1.txt` to `-run3.txt`, `e2e-mark-prototype-run1.txt` to `-run3.txt`, `unit-mark-new-test-at-the-tips-source.txt`.

**What the prototype leaves.** The agent's tool is not touched. The daemon still takes such a commit from a client that sends it; the remedy here is in the command, where the question is asked.

**For the statement.** O5.1, "a retried write takes effect once": the effect on what is served is one, in every cell. The write itself is taken as often as it is sent from another session, 4 of 4, and the person's answer says "Applied" each time.
