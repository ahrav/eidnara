OUTSIDE use: a named person's `mark_stale` on a memory of the project's that the memory tool wrote is written at once, for everybody, with no question; the README and the list say "before you confirm"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). Build of the default branch at `33bded449b`, host x86_64, 30 December 2026, 23:19 to 23:30 UTC. Two means: (1) real Pi in RPC mode over the fixture daemon, by the repository's own e2e harness (`piTalk`), in a test of the seat's own; (2) the plugins' own mark command (`runMemoryMarkCommand` with `readListed` and `readReach`, as both plugins call it) over the plugins' kernel client, one process a call.

**What the documents say.**

- README lines 1773 to 1775 (Configuration): "in a session that names a person, the list says of each memory `yours` or `the project's`, and a mark on one of the project's says before you confirm that it holds for all of them."
- The list of `/eidnara-memory-mark` ends, in every session: "Take one out of the block. You confirm it first, and it stays listed here:\n/eidnara-memory-mark mark_stale ID".
- README lines 80 to 81 limit the question to "a rule that can enter the block". A memory that the agent wrote with `eidnara_memory` cannot enter the block, so by that sentence no question is owed; the two texts above do not carry the limit.

**What a run shows.** The memory tool is the README's own way to share a rule between two named people ("have the agent write it with `eidnara_memory` for the project", line 1777). Alice's agent writes such a note. Bob, in his own session, lists it, reads "the project's ... A mark changes it for all of them" and "You confirm it first", and types the mark with no `--yes` to see the question. There is none:

```
bun test tests/named-person-mark-on-tool-note-pi.test.ts        (packages/e2e-tests, real Pi, 3 runs of 3 fail alike)
error: what Pi showed first for the mark with no --yes
-   "message": StringContaining "This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.",
-   "method": "confirm",
+   "message":
+ "## Eidnara Memory: Applied
+
+ mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. ...
+ Disposition active -> stale, by mark_stale on mem_1f1b0bb40695065880656573967999bf
+ To have it back, state the rule again. A rule stored again has a new id.
+ Receipt #2.
+ This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.
+ This mark does not hold the rule back in a session that names a person: ...
+   "method": "entry",
(fail) a named person's mark on a note of the project's > asks before it writes, and says in the question that the mark holds for every session of the project [1040.49ms]
```

The sentence that the README promises ahead of the confirmation stands behind the receipt. By the second means, in both harnesses' command (record `outside/h383/records/phase-g.txt`):

| Cell | Who, where | Command | First answer | Written |
| --- | --- | --- | --- | --- |
| G1 | alice, Pi | `mark_stale <the project's note>` | `## Eidnara Memory: Applied ... Receipt #14. This memory is kept for the project and not under the name "alice": a mark on it holds for every session ...` | yes, at once |
| G2 | alice, Pi | `mark_stale <her own note>` | `## Eidnara Memory: Applied ... Receipt #15.` | yes, at once |
| G9 | bob, Pi | `mark_stale <the project's note>`, already stale | `## Eidnara Memory: Applied ... Disposition stale -> stale ... Receipt #17. This memory is kept for the project and not under the name "bob" ...` | a commit that changes nothing |
| I4 | alice, OpenCode | `explicit_reject <the project's note>` | `## Eidnara Memory: Confirmation Needed\n\nNothing was written. ... This memory is kept for the project and not under the name "alice": a mark on it holds for every session of this project, whatever name it has.` | no |

Count: 3 marks with `mark_stale` and no `--yes` on memories that the tool wrote, 3 written at once, 0 questions; 1 mark with `explicit_reject`, 1 question, and that question does hold the sentence. What the others then see (G4, G6): Bob's list shows the note as `stale, not in block, the project's`, his search labels it `trust=[stale] (marked stale: it no longer holds)`, and nothing says who marked it or when. The answer names the way back as "state the rule again", which for a note of the tool's means a new memory under a new id.

**Where it stands.** `packages/opencode-plugin/src/shared/memory-mark-command.ts`, lines 494 to 504 at `33bded449b`: the question is asked `if (preview.visibility_changes && !args.confirmed)`. A `mark_stale` on a memory that is served to the search alone changes no surface (`explicit_search: labeled` before and behind), so the branch is not taken and the commit follows; `reach`, which `judgeBehind` has read by then (line 476), is printed by `formatMemoryMarkOutcome` behind the receipt. The list's last lines are written whatever the page holds (`packages/opencode-plugin/src/shared/memory-list.ts`, line 742).

**What I would change.** Either of two. (a) Ask where the mark reaches other people: take the question's branch also where `wayBack.reach` is set, so that a named person's mark on one of the project's is asked about whatever it changes on the surfaces; the question then says what it does today in cell I4. (b) Say what happens: README lines 1773 to 1775 "a mark on one of the project's that can enter the block says before you confirm that it holds for all of them; on any other, such as a note of the memory tool's, the mark is written at once and its answer says so", and the list's last line "Take one out of the block. For a memory in the block you confirm it first". (a) is the smaller surprise for the second person. The failing test stands on the seat's branch, `packages/e2e-tests/tests/named-person-mark-on-tool-note-pi.test.ts`.

**Nearest earlier findings.** Seat h354's finding 5 (a mark typed again from another session answers "Applied" on a commit that changes nothing) is cell G9 again, under a name. Seat h277's finding (the agent's `revise` takes a person's stale mark off a note) showed again in cell G10: Alice's agent revised the note she had marked stale, and the list shows the successor with no `stale`. Neither is counted here.

**Limits.** Pi in RPC mode with the e2e harness's Pi, and the command's body for OpenCode; OpenCode's own terminal was not driven. One project, two named people, 3 runs of the test and one run of each cell.
