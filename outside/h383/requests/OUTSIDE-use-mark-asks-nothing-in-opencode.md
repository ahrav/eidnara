OUTSIDE use: the mark that asks nothing, seen in real OpenCode 1.19.6 as well (a second failing test; it passes at the prototype)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). This adds to `OUTSIDE-use-mark-on-projects-note-asks-nothing` and to `OUTSIDE-use-mark-question-prototype`, whose limit named OpenCode as not driven. Branch `eid-outside/eid-1/outside-h383-usability`; build of the default branch at `33bded449b`, host x86_64, 30 December 2026, 23:40 to 23:43 UTC.

**The run.** `packages/e2e-tests/tests/named-person-mark-on-tool-note-opencode.test.ts`, after the repository's `command-run-opencode.test.ts`: a real OpenCode 1.19.6 with the built plugin over the fixture daemon, the user file with `"principal": "bob"`. In a real session the scripted model calls `eidnara_memory` with `{"action":"create","content":"The release branch of the heron service is named cut-monthly.","category":"NAMING","forProject":true}`; then `opencode run --command eidnara-memory-mark` lists, and `opencode run --command eidnara-memory-mark -- mark_stale <id>` marks with no `--yes`.

What held, in both builds (9 of the test's expectations): the tool's answer holds `"note":"Kept for the project and stored for search`; the list says `This session reads as "bob": 0 of them are kept under that name`, shows the id with `the project's: The release branch of the heron service is named cut-monthly.` and ends with `You confirm it first`.

What did not, at the tip, 3 runs of 3:

```
Expected to start with: "Error: Eidnara Memory: Confirmation Needed\n"
Received: "Error: Eidnara Memory: Applied\n\nmark_stale: it no longer holds. ...\nDisposition active -> stale, by mark_stale on mem_a704cebf93648502bea3b10914c8c7df\nTo have it back, state the rule again. A rule stored again has a new id.\nReceipt #3.\nThis memory is kept for the project and not under the name \"bob\": a mark on it holds for every session of this project, whatever name it has.\nThis mark does not hold the rule back in a session that names a person: ...\n"
(fail) a named person's mark on a note of the project's, in OpenCode > asks before it writes, and says in the answer that the mark holds for every session of the project [6262.65ms]
```

At the prototype (`2c6bbef26d`, the 12 lines in `memory-mark-command.ts`) the same test passes 3 runs of 3: the answer begins `Error: Eidnara Memory: Confirmation Needed` and holds the sentence.

| Test | Harness | Tip | Prototype |
| --- | --- | --- | --- |
| `named-person-mark-on-tool-note-pi.test.ts` | Pi 1.10.0, RPC mode | fails 3 of 3 | passes 3 of 3 |
| `named-person-mark-on-tool-note-opencode.test.ts` | OpenCode 1.19.6, `opencode run --command` | fails 3 of 3 | passes 3 of 3 |

Records: `outside/h383/records/e2e-mark-on-tool-note-opencode-tip-run1.txt` to `-run3.txt` and `-prototype-run1.txt` to `-run3.txt`.

**Limits.** `opencode run --command` and not OpenCode's terminal; the daemon is the fixture daemon; the person who marks is the one whose agent wrote the note, since one user file serves the test's one OpenCode (the Pi test has Alice write and Bob mark).
