OUTSIDE use: the README says in one place that what the agent writes with `eidnara_memory` "reaches both" named people, and in another that it "is kept for you alone"; the run holds the second

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). Build of the default branch at `33bded449b`, host x86_64, 30 December 2026, 23:14 to 23:16 UTC. The fixture daemon (`direct_host_fixture`) on a data root of the seat's own; each call is the plugins' own `eidnara_memory` tool body, `eidnara_search` tool body or the list of `/eidnara-memory-mark`, over the plugins' kernel client, one process a call (the rig `outside/h383/rig/tool.ts` on the branch `eid-outside/eid-1/outside-h383-usability`, after seat h354's). The count is `eidnara-host workspace show --workspace w --directory <project>`.

**The two sentences.** README at `33bded449b`:

- lines 454 to 456, section "Two people on one machine" (merged with #2533 at 21:12 UTC on 30 December): "With a `principal` each, what was captured under a name is given to sessions of that name alone; what was captured before the names were set, and what the agent writes with `eidnara_memory`, stays the project's and reaches both."
- lines 1762 to 1764, section "Configuration" (merged with #2483 at 19:55 UTC on 30 December): "What the agent creates with `eidnara_memory` in a session that names you is kept for you alone, unless its call says that it is for the project; one that it revises or merges stays with whom it was kept for; the tool's answer says which."

A person who reads the first section alone (it is the one that says how two people share a machine) expects that a rule which she has her agent remember reaches her colleague. It reaches nobody but her.

**The run.** Alice (`principal` alice) in Pi, then Bob (`principal` bob) in Pi and a session with no name in OpenCode, one project:

```
## A1-own-create   harness=pi principal=alice session=pi-a1 toolCallId=toolu_A1 action=create
args={"content":"Alice prefers quokka-width four tabs in zig files","category":"PROJECT_RULES"}
answer: {"action":"create","outcome":"applied","commitSeq":2,...,"objectId":"mem_53e2fe34be8c1be835e53975021abca9","served":"search_only","note":"Kept for alice alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. ..."}
count: {"memories":1,"kept_for_one_person":1,"state":"open",...}

## C1-bob-search-own-words   harness=pi principal=bob query=quokka-width tabs
No results found for "quokka-width tabs" in the memories of /data/tsw/tmp/h383.p3Cubs/proj/p1.
## C3-bob-list
1 memory of /data/tsw/tmp/h383.p3Cubs/proj/p1, page 1 of 1.
This session reads as "bob": 0 of them are kept under that name, 1 for the project.
## C4-bob-get-both
{"action":"get",...,"memories":[{"objectId":"mem_b17dc25ae140f88983ad834d62db308c",...}],"missingObjectIds":["mem_f3850ab41e1e69be92c9a8508955b1f0"]}
## C8-nobody-search-own-words   harness=opencode principal=- query=quokka-width tabs
No results found for "quokka-width tabs" in the memories of /data/tsw/tmp/h383.p3Cubs/proj/p1.
## C10-nobody-get-both
... "missingObjectIds":["mem_f3850ab41e1e69be92c9a8508955b1f0"]
```

Count: of 6 reads by the second person and by the session with no name (a search by the note's words, the list and a `get` by its id, each), 0 served Alice's note (by then she had corrected it once in OpenCode, cell B4, so its newest version bore the id `mem_f3850ab41e1e69be92c9a8508955b1f0`); the one memory that both were served is the one that Alice's call had written with `forProject: true` (cell A2). The tool mode agrees: a launch with `"versions":[1,2]` and `"principal":"bob"` finds nothing for the note's words and reads its key `missing`, with the report `complete` (phase D). The whole record is `outside/h383/records/phase-a.txt`, `phase-c.txt` and `phase-d1.txt` on the branch.

**Where it stands.** `README.md` lines 454 to 456. The code is as lines 1762 to 1764 say: `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` line 924, `const isOwn = client.person() !== undefined && args.forProject !== true;`, and the repository's own test `packages/e2e-tests/tests/pi-rust-delivery.test.ts` ("keeps a note that the agent writes in a named session for that person, and for the project where the call says so") holds it in a real Pi session.

**What I would change.** One sentence of the README, lines 455 to 456: "what was captured before the names were set stays the project's and reaches both; what the agent writes with `eidnara_memory` reaches both only where its call says that it is for the project (Configuration), and is otherwise kept for the person whose session wrote it." No open branch under `eid/eid-1/` that I read changes the sentence (`2542-augmentation-says-who` holds it as it is; `2385-second-person`, `2486-project-note-word`, `2419-one-name-across-routes`, `2413-waiting-under-no-name` and `2411-mark-on-corrected-rule` were cut before #2533 and do not hold the section).

**Limits.** The agent's calls were made by a driver in the model's place, against the fixture daemon and not an installed one; no ranked search is set up on it, so each search read the stored rows. One project, three callers, one run.
