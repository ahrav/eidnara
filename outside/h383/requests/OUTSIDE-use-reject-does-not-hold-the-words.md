OUTSIDE use: a person's `explicit_reject` of a note that the memory tool wrote holds that one memory and not its words: the agent's tool writes them again, in the same harness and in the other, 3 of 3, and README line 106 reads as if they were kept out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h383 (use, usability; statement O5.1: a correction made in one harness should stand in the other). Build of the default branch at `33bded449b`, host x86_64, 30 December 2026, 23:19 and 23:48 UTC. The fixture daemon on a data root of the seat's own; the plugins' own `eidnara_memory` tool body, mark command, list and search over the plugins' kernel client, one process a call (records `outside/h383/records/phase-h1.txt` and `phase-o.txt` on the branch `eid-outside/eid-1/outside-h383-usability`). The count is `eidnara-host workspace show`.

**What the documents say.** README lines 103 to 106: "After `explicit_reject` or `quarantine` no read shows the memory. If it is a rule of yours that capture had approved for the block, the same words stated again are normally kept out as well, and that session says so once; a memory stored for search alone is only hidden, and the same words are normally kept out when the agent reports them again; to have them as a rule, state them yourself." A memory that the agent wrote with `eidnara_memory` is "stored for search alone" (its own answer says "Stored for search"). The answer to the applied reject says "explicit_reject: you do not want it."

**What a run shows.** With no name set, one project:

```
## O1-nobody-create   harness=pi session=pi-o1 toolCallId=toolu_O1 action=create
args={"content":"The kowari cache is flushed every night at two","category":"CONFIG_VALUES"}
{"action":"create","outcome":"applied","commitSeq":44,...,"objectId":"mem_7104f5f8d92bc5a38571536afdc1a855","served":"search_only","note":"Stored for search. ..."}
count: {"memories":1,"kept_for_one_person":0,...}
## O2-person-rejects-yes   /eidnara-memory-mark explicit_reject mem_7104f5f8d92bc5a38571536afdc1a855 --yes
## Eidnara Memory: Applied

explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.
Disposition active -> rejected, by explicit_reject on mem_7104f5f8d92bc5a38571536afdc1a855
The memory's text stays in the store and is hidden from every read.
This cannot be taken back: the memory has no valid approval, so no mark brings it back.
Receipt #45.
## O3-agent-writes-same-words-new-session-same-harness   harness=pi session=pi-o2 toolCallId=toolu_O3 action=create (the same args)
{"action":"create","outcome":"applied","commitSeq":46,...,"objectId":"mem_32720e11775f51d556792a5847ac3f0e","served":"search_only","note":"Stored for search. ..."}
count: {"memories":2,...}
## O4-agent-writes-same-words-other-harness   harness=opencode session=ses_o1 toolCallId=call_O4 action=create (the same args)
{"action":"create","outcome":"applied","commitSeq":47,...,"objectId":"mem_1a039db38af8e494e70196cc1f9c87c3",...}
count: {"memories":3,...}
## O5-list
2 memories of /data/tsw/tmp/h383.p3Cubs/proj/p4, page 1 of 1.

- mem_1a039db38af8e494e70196cc1f9c87c3
  not in block (written with the memory tool; a search finds it): The kowari cache is flushed every night at two
- mem_32720e11775f51d556792a5847ac3f0e
  not in block (written with the memory tool; a search finds it): The kowari cache is flushed every night at two
## O6-search   query=kowari cache
Found 2 results for "kowari cache": ... [1] ... id=mem_1a03... [2] ... id=mem_3272...
```

The same under a name (cells H1 to H5): Alice rejects her own note "Alice prefers quokka-width two tabs in zig files" in Pi (the question says "This cannot be taken back", Receipt #19); in OpenCode her agent's `create` of the same words answers `"outcome":"applied"` with a new id, the count goes from 3 to 4, her search finds it and her list shows it as `yours`. And behind the operator's erase (cell I13) the same words under a new call are stored anew, which the contract says of its `write` and no sentence says of the tool.

Count: 3 writes of the rejected words by the agent's tool (O3 in the harness of the reject; O4 and H3 in the other), 3 stored, 0 kept out, 0 answers that say that the person had rejected those words. The agent cannot know it: no read shows a rejected memory, and a `get` of its id lists it as missing, as an id never written.

**Where it stands.** The tool's `create` in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` (lines 919 to 959 at `33bded449b`) reads no row ahead of its commit, and the daemon admitted each of the four. What holds the words of a rejected rule back stands in memory capture's road, which is the road that README line 104 names.

**What I would change.** Either of two. (a) Say it as it is, README line 106: "a memory stored for search alone is only hidden: where it was captured from what the agent said, the same words are normally kept out when the agent says them again, and where the agent wrote it with `eidnara_memory`, a later call of that tool can store the same words again as a new memory"; and in the answer to an applied reject of such a note, one line: "The memory tool can store these words again; tell the agent not to." (b) Hold it: a `create` whose text equals that of a rejected memory of the same reader is refused with the words that capture's road has ("the user rejected these words; nothing was written"). (b) needs a read of rows that no read serves today, so it is the daemon's; (a) is two sentences.

**Nearest earlier finding.** Seat h277: the agent's `revise` takes a person's stale or disputed mark off a note (seen again here, cell G10). That is a mark lifted from a memory the agent can read; here the agent cannot read what was rejected and writes it anew. I found no earlier request on it among the requests that the seats h277, h300, h312, h337, h354 and h373 pushed to their branches.

**Limits.** Notes of the memory tool alone: no capture ran in this rig, so what line 106 says of words that capture recorded was not tried. The agent's calls were made by a driver in the model's place. One run a cell.
