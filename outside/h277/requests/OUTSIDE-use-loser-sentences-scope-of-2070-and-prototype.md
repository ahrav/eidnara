OUTSIDE use: the loser's two poor answers are what ticket #2070 left as they were, on purpose; a prototype of the tool's answer, measured

## What I need

Nothing. This is an outside seat's finding for the lead; it corrects and completes `OUTSIDE-use-loser-told-five-sentences`, which I filed before I had read the ticket behind the sentence.

## What I have

Seat h277 (use, ergonomics). Build `origin/main` at `ad82686441a682788aedb43cf2cfabff772b0bde`, host x86_64, scripted model.

**What I got wrong in the earlier request.** I wrote that the agent's tool refuses an earlier id "without the question that `get` asks" as if it were an oversight. It is a scope that ticket #2070 (pull request #2091, merged 28 December) drew and that its tests hold:

- The ticket's body: "After this change each of the four takes the id of an earlier version, answers for the newest version and says so; a mark under an earlier id still writes nothing, and gives the command line with the newest id." and "**Not this ticket's:** `revise`, `archive` and `merge` under an earlier id answer as today."
- `packages/opencode-plugin/src/tools/eidnara-memory/execute.test.ts`, about line 1143: `%s under an earlier id is refused as before: it changes no memory and looks for no newest version` (it asserts `memory not found or not visible from this project: <id>` and that no `kernel.chain` request is made).
- `packages/opencode-plugin/src/hooks/context/earlier-id.test.ts`, line 154: `a mark that a correction overtakes behind its preview is refused at the commit, and looks for no newest version` (it asserts `Eidnara Memory: Commit Refused` ending in `(invalid:not_found)` and no lookup). Commit `e5b63d638`: "a mark that a correction overtakes behind its preview, make no lookup; revise, archive and merge under an earlier id change nothing and make no lookup".

So both answers stand as the repository means them to stand today. What the seat's runs add is what that scope costs once two hands act on one memory, which no test of #2070 plays: the agent's tool met the left-out case 109 times in 118 losing calls, and Pi's confirmation dialog meets the overtaken mark every time the other window corrects the rule while the person reads the question (4 of 4), where OpenCode's second line, a new command with a preview of its own, gets the ticket's good sentence (4 of 4). The counts and the words of the earlier request hold; its "Where it stands" should read as this paragraph.

**A prototype of the tool's half, as a patch** (`out/prototype-earlier-version-refusal.patch` on the seat's branch and under `~/research/outside/h277/`; 43 production lines in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, 63 added and 3 changed test lines in `execute.test.ts`; no tree that lands). One helper, `refuseEarlierVersions`, ahead of `requireVisible` in `revise` and `merge` and ahead of the archive path's last refusal: for the targets that the project's read does not serve it asks `newestVersions` (the ticket's `kernel.chain` client method), reads the heads through the tool's own read, and only where that read serves a head (the ticket's rule: "The head is named only where that read serves its row") refuses with `mem_X is an earlier version of mem_Y: a correction replaced it since you read it, and nothing was written. Read mem_Y with eidnara_memory get, then act on the newest version.` It writes nothing under the head's id, makes no lookup where the read serves the target, and leaves every other refusal as it is (an archived or rejected head, an id that never was, this call's own earlier delivery).

Measured on this host, the same two cells on the tip's build and on the tip with the patch (15 pairs each; plugins rebuilt with `bun run build`, packed and installed as the README's update steps say; one run each, so the split between rows moves with timing and only the texts are the result):

| Cell, the losing call | Tip: told | Prototype: told |
| --- | --- | --- |
| `note-revise-revise`, the second `revise` (15 losers) | `memory not found or not visible from this project` 14; `The object was superseded; read again ...` 1 | `... is an earlier version of ...: a correction replaced it since you read it, and nothing was written. Read ... with eidnara_memory get ...` 11; `superseded; read again ...` 4; `not found or not visible` 0 |
| `note-merge-archive`, an `archive` behind the other window's `merge` (10 on the tip, 8 on the prototype) | `not found or not visible` 9; `superseded` 1 | earlier-version sentence, naming the merged note, 7; `superseded` 1 |
| `note-merge-archive`, a `merge` behind the other window's `archive` (5 on the tip, 7 on the prototype) | `not found or not visible` 4; `The object was retracted; ...` 1 | `not found or not visible` 3 (an archived note has no newer version, so this stays true); `retracted` 4 |

What stood in the store was as on the tip in every pair: one winner, nothing written by the loser (records `out/cells/note-revise-revise-proto.json`, `note-merge-archive-proto.json`).

The checks I ran on the patched tree: `bun test src/tools/eidnara-memory/execute.test.ts` 54 pass (the three tests of #2070 named above changed to hold the new sentence and exactly one `kernel.chain` request; two tests added, one for the sentence at `revise`, `archive` and `merge` with nothing written, one for an archived head and an id that never was keeping the plain refusal); `bun test src/tools/eidnara-memory/ src/hooks/context/earlier-id.test.ts` 176 pass; in `packages/pi-plugin`, `bun test src/commands/earlier-id.test.ts src/tools/eidnara-memory.test.ts` 86 pass; `bun run typecheck` and `bun run lint` of `packages/opencode-plugin` exit 0. Not run: the other packages' suites, the Rust checks (no Rust file changes), `bun run check:repo` as a whole, a review.

**What the prototype leaves.** (1) The mark that a correction overtakes behind its preview (Pi's dialog): not prototyped; it is the same lookup behind a commit's `invalid:not_found` where the preview had served the memory, in the helper that OpenCode's and Pi's command share. (2) The cost: one `kernel.chain` request and one read on a refused rewrite, none on a rewrite that goes through. (3) The sentence is the seat's wording; #2070 fixed "<id> is an earlier version of <newest id>; this answer is for the newest." for doors that answer, and a refusal needs words of its own. (4) Whether an agent then revises the newest version or stops is a real model's to show.

**Limits.** One build, one host, a scripted model, one run of each cell on each build.

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/out/prototype-earlier-version-refusal.patch`, `out/cells/*-proto.json`, `rig/proto-edit.ts`, `rig/proto-edit2.ts`; the same under `~/research/outside/h277/`.
