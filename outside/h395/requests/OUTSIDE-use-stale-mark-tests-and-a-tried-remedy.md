OUTSIDE use: the stale mark in the real harnesses (four tests fail at the tip), and a remedy in the plugin that I tried and set aside

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

These are the tests and one tried remedy for `OUTSIDE-use-stale-mark-gone-with-a-revise`. Seat h395 (use, usability; statement O5.1), build of the default branch at `9d78a21f2e`, host x86_64, 31 December 2026. Branch `eid-outside/eid-1/outside-h395-usability`.

**The tests.** In `packages/e2e-tests/tests/`, each with the person's commands typed into the real harness over the fixture daemon:

| Test | Harness | At the tip |
| --- | --- | --- |
| `stale-mark-and-the-agents-revise-pi.test.ts`: tells the agent that reads the note by its id that the person marked it stale | Pi 1.10.0, RPC mode; the agent's `get` is the plugin's own tool body | fails 3 runs of 3 |
| the same file: keeps the person's mark behind the agent's revise of the note | Pi; the agent's `revise` is the plugin's tool body | fails 3 of 3 |
| `rule-file-section-opencode.test.ts`: tells the agent that reads a note by its id that the person marked it stale | OpenCode 1.19.6; the mark by `opencode run --command eidnara-memory-mark mark_stale <id>`, the `get` by the agent of a real OpenCode session (a scripted model) | fails 3 of 3 |
| the same file: keeps the person's mark behind the agent's revise of the note | OpenCode; the `revise` by the session's agent | fails 3 of 3 |

In the real OpenCode the agent's `get` of the stale note answered (run 1): `{"action":"get","knownAsOf":9,"memories":[{"objectId":"mem_d3e1ea08734ddda2ccaf42a0af70a4e6","category":"PROJECT_RULES","content":"Use the linter of the workspace before pushing.","labeled":true,"sensitivity":"normal","knownAsOf":9}],"missingObjectIds":[]}`, and behind the agent's `revise` (`"outcome":"applied"`, new id `mem_0a9d8476d536607066d742a2067c8eb0`) `opencode run --command eidnara-memory-mark list linter` listed that id as "not in block (written with the memory tool; a search finds it)". Records: `e2e-stale-mark-pi-tip-run1.txt` to `-run3.txt`, `e2e-section-opencode-tip-run1.txt` to `-run3.txt`.

**The remedy that I tried.** In `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, 34 lines added and 1 taken out (`outside/h395/prototype-2-stale-in-the-plugin.patch` on the branch; it is a file there and no commit): a `get` asks the daemon which of its memories are marked stale (`readStaleMarks`, the call that the list and the search make) and says `"stale":"marked stale: it no longer holds"` of each; a `revise` and a `merge` ask the same of their targets and refuse where one is stale: "... is marked stale: the user said that it no longer holds, and a new version would stand with no mark; nothing was written. To record what holds now, use create. The user states a rule anew to have it back."

**Measured.** Under the patch the four tests above pass, 1 run of 1 (`e2e-stale-tried-in-the-plugin-run1.txt`). But 10 of the repository's own unit tests fail under it (`bun test src/tools/eidnara-memory` in `packages/opencode-plugin`: 260 pass, 10 fail; at the tip 270 pass): they hold the calls that a `get`, a `revise` and a `merge` send, to the byte ("sends the bytes that it sent before", "issues one read for the token and supersedes", "one lookup and one read answer for every id"), and the patch sends one `kernel.chain` more in each.

**Why I set it aside.** Those tests guard what the tool sends on purpose, and a remedy that needs one more call in every `get`, `revise` and `merge` is the wrong place for it. The daemon holds the mark: it can say it in the row that a read serves (the plugin then says it in a `get` with no further call), and it can keep the mark on the version that a supersede writes, or refuse the supersede of a stale memory as it refuses a rewrite of the user's own rule. That is a change of the wire and of the daemon, which is a ticket's and not a seat's prototype. So the branch holds the tests and the patch as a record, and no commit of the remedy.

**For the statement.** As in the finding: the person's correction and the agent's each took effect once, in either harness; the person's does not stand behind the agent's, and neither is told.
