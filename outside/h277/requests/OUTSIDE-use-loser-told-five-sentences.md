OUTSIDE use: the hand that lost is told five different sentences for one event, and the commonest ones say the memory is not there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h277 (use, ergonomics), bet "two hands on one memory". Build: `origin/main` at `ad82686441a682788aedb43cf2cfabff772b0bde`, installed by the README's Install block; Pi 1.12.0, OpenCode 1.19.6, host x86_64; scripted model. 36 cells of `rig/race.ts` (one of them run twice), 15 runs each (14 with the second hand 0 to 1,500 ms before or behind the first, one with `eidnara daemon restart` between the two answers), and `rig/probe-confirm.ts`.

**The event.** A hand names a memory by the id it has on its screen, and another hand replaced, archived or retired that memory a moment before. The product knows what happened: a `get`, a `list` and a `show` under the same id, in the same second, answer `mem_X is an earlier version of mem_Y; this answer is for the newest.` What the acting hand is told depends on the surface and on milliseconds:

| Surface, and when its read came | Told, word for word | Times |
| --- | --- | --- |
| `/eidnara-memory-mark`, read behind the other hand's commit | `Eidnara Memory: Not Applied` / `mem_X is an earlier version of mem_Y; this answer is for the newest.` / `- mem_Y` / `  block: User stated: For T we use birch.` / `Nothing was written. To mark the newest version, run:` / `/eidnara-memory-mark mark_stale mem_Y` | 42 of 45 losing marks in the cells; 8 of 8 behind OpenCode's second line |
| `/eidnara-memory-mark`, the other hand's commit between its read and its commit; and **every time behind Pi's confirmation dialog** | `Eidnara Memory: Commit Refused` / `The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)` | 3 of 45 in the cells; 4 of 4 behind Pi's dialog |
| `eidnara_memory` revise, archive, merge, read behind the other hand's commit | `Error: memory not found or not visible from this project: mem_X` | 109 of 118 losing tool calls |
| `eidnara_memory`, the other hand's revise between its read and its commit | `Error: The object was superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get, then retry.` | 6 of 118 |
| `eidnara_memory`, the other hand's archive, erase or retire between its read and its commit | `Error: The object was retracted; read again and choose a live object. Re-read mem_X with eidnara_memory get, then retry.` | 3 of 118 |
| the host's seeding `correct` or `retire` | `eidnara-host gateway: seeding rejected (invalid: not_found); nothing was written` (14), or, where the other hand was a second host's `correct`, `seeding rejected (invalid: operation_key_reused); nothing was written` (15 of 15) | 29 |
| a typed sentence | `Noted.` and no word, then or later | every run |

The first row is the answer a person can act on: what happened, which id is the newest, and the command for it. The others are the same event.

**Pi's dialog is the plain case, at a person's own pace** (`rig/probe-confirm.ts c`, `out/probes/probe-confirm-c.json`). The person types `/eidnara-memory-mark mark_stale mem_d81b42faf3f5ed27ebf661b988b64e57`; Pi asks:

```
Apply mark_stale to mem_d81b42faf3f5ed27ebf661b988b64e57
The memory, as the list shows it:
- mem_d81b42faf3f5ed27ebf661b988b64e57
  block: User stated: For crp1 we use amber.
mark_stale on mem_d81b42faf3f5ed27ebf661b988b64e57 changes what is served (active -> stale):
- auto_inject: visible -> hidden
- auto_search: visible -> hidden
- explicit_search: visible -> labeled
```

While the dialog stands (17:33:51.857 to 17:33:54.444, 2.6 s), the OpenCode window types "For crp1 we use cedar." (answered `Noted.`). The person says yes:

```
## Eidnara Memory: Commit Refused

The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found)
```

4 of 4 runs. The list then holds `mem_8403ffa1... block: User stated: For crp1 we use cedar.`, live and in the block. The same thing done in OpenCode, where the confirmation is a second command (`/eidnara-memory-mark mark_stale <id>` answers `Confirmation Needed`, then the same line with `--yes`), answers the first row's text 4 of 4 times (and 4 of 4 for a note that the other window's agent revised between the two lines; a note is marked at the first line, without a question). So the two harnesses tell the same person two different things about the same event, and Pi's sends them to look for a memory that "does not exist" while it stands in the block under a new id with the other person's words.

**The agent's tool is told the least.** 109 of 118 times the answer was `Error: memory not found or not visible from this project: mem_X`: no word that the memory was replaced a moment ago, no newest id, no next step. The tool's own description promises otherwise (`packages/opencode-plugin/src/tools/eidnara-memory/constants.ts`: `A result starting with "Error:" names the memory state and what to do next.`), and the README says of this case only that "a revision, an archive and a merge refuse the first id". An agent told that a note is "not found" has one tool left for its task, `create`; the cell `note-new-same-words` shows what `create` does beside an existing note of the same words: 15 of 15 times a second note (the script here did not take that step by itself; a real model's next call is not shown). The rarer text for the crossing case (`superseded; read again and target its replacement. Re-read mem_X with eidnara_memory get`) is the better one, and it names the old id to re-read, where `get` then answers for the newest.

**Where it stands.**

- `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, `requireVisible` (about line 349 to 362) and the archive path (about line 871): a target that the project-scoped read does not serve is refused as `memory not found or not visible from this project`, without the question that `get` asks, `newestVersions(client, ids, options)` of `packages/opencode-plugin/src/shared/earlier-version.ts` (the daemon's `chainHeads`), whose `earlierVersionText` writes the sentence of the first row.
- `packages/opencode-plugin/src/shared/memory-mark-command.ts`: the commit behind a confirmation is sent with the preview's target, and its `invalid:not_found` is printed in the daemon's general words (`packages/opencode-plugin/src/shared/kernel-client/state.ts`, about line 190). The pre-read that gives `Not Applied` runs ahead of the question and not again behind the yes; OpenCode's `--yes` line is a new command and so reads again.

**What I would change.** One sentence for one event, from the mechanism that exists: (1) where a mutation's target is not served, the tool asks `newestVersions` for it; with a newer version it answers as `get` does, `mem_X is an earlier version of mem_Y; nothing was written; read mem_Y with eidnara_memory get and revise that`, and without one it says that the memory was archived, rejected or erased since, or never was here, which is what "not found or not visible" can honestly say. (2) A mark whose commit answers `invalid:not_found` behind a preview that had served the memory asks the same question and answers `Not Applied` with the newest id and its command, in Pi's dialog as in OpenCode's second step. (3) The host's `not_found` and `operation_key_reused` are the seeding mode's, which is to be removed; the contract's `write` (#2096, in work) is the place to give a writer that lost to another writer a word of its own, apart from the word for its own resend.

**Limits.** One build, one host, a scripted model; the counts are of 37 cell runs of 15 runs each and 16 runs of the confirmation probe. In the cell `contest-mark-settle` all 15 marks named the rule's id from before its contest, which the contest itself had replaced, so its 15 `Not Applied` answers are of that kind and not of a race. The Pi dialog was held 2.6 s by the rig; any hold longer than the other window's capture (tens of milliseconds here, seconds with a real model) gives the same.

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/out/counts.txt`, `out/summary.md`, `out/cells/*.json`, `out/probes/probe-confirm-c.json`; the same under `~/research/outside/h277/`.

Corrected and completed by `OUTSIDE-use-loser-sentences-scope-of-2070-and-prototype` (filed 18:20 UTC): the tool's `not found or not visible` under an earlier id and the mark's `Commit Refused` behind an overtaken preview are the scope that ticket #2070 (pull request #2091) left as it was and holds by tests, so "Where it stands" above describes a decision and no oversight; that request also holds a measured prototype of the tool's answer.
