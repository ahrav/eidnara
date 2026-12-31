# Outside seat h405: the agent's note between "mine alone" and "the project's", in opencode

## 0. A session that names nobody types a rule

- nobody types: `Cut every release from the branch hx11.`

## A. mirel states a rule and has the agent remember four things

**mirel types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc; session ses_d35552c1 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:55 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-MILNSC/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:55 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 4,000 tokens read (2,000 of them from the cache), 20 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel types: `Show me every diff in the pager hx10.`
**mirel's agent, remember this (nothing said of whom it is for): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":6,"knownAsOf":6,"objectId":"mem_de7f5854e35cd3a5618305e1b99b01bb","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_de7f5854e35cd3a5618305e1b99b01bb"]}
~~~

**mirel's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":7,"knownAsOf":7,"objectId":"mem_a3b90863922bc2d5dc87b9ba67bf7ebc","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a3b90863922bc2d5dc87b9ba67bf7ebc"]}
~~~

**mirel's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":11,"knownAsOf":11,"objectId":"mem_bcc765fc0ca1d627a7daa52bfbb011de","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_bcc765fc0ca1d627a7daa52bfbb011de"]}
~~~

**mirel's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":14,"knownAsOf":14,"objectId":"mem_37527d1a2ee8628addc9b27c6bf8def1","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_37527d1a2ee8628addc9b27c6bf8def1"]}
~~~


## A. What mirel is shown and given

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_33f065da7f446bdc94f8c3eeed45ceec
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_37527d1a2ee8628addc9b27c6bf8def1
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_bcc765fc0ca1d627a7daa52bfbb011de
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Greet me in Dutch at the start of every session hx03.
- mem_a3b90863922bc2d5dc87b9ba67bf7ebc
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.
- mem_de7f5854e35cd3a5618305e1b99b01bb
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_de7f5854e35cd3a5618305e1b99b01bb category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_a3b90863922bc2d5dc87b9ba67bf7ebc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_33f065da7f446bdc94f8c3eeed45ceec category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_de7f5854e35cd3a5618305e1b99b01bb category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a3b90863922bc2d5dc87b9ba67bf7ebc category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_bcc765fc0ca1d627a7daa52bfbb011de category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_37527d1a2ee8628addc9b27c6bf8def1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_de7f5854e35cd3a5618305e1b99b01bb, noteProject=mem_a3b90863922bc2d5dc87b9ba67bf7ebc, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1)**

~~~text
{"action":"get","knownAsOf":46,"memories":[{"objectId":"mem_37527d1a2ee8628addc9b27c6bf8def1","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":46},{"objectId":"mem_bcc765fc0ca1d627a7daa52bfbb011de","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":46},{"objectId":"mem_a3b90863922bc2d5dc87b9ba67bf7ebc","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","labeled":true,"sensitivity":"normal","knownAsOf":46},{"objectId":"mem_de7f5854e35cd3a5618305e1b99b01bb","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":46}],"missingObjectIds":[]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 1 | 1 | 1 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |
| noteMine3 (hx13) | 0 | 0 | 0 | 0 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## A. mirel asks for one memory

**mirel types `/eidnara-memory-mark show mem_de7f5854e35cd3a5618305e1b99b01bb`**

~~~text
Eidnara Memory

- mem_de7f5854e35cd3a5618305e1b99b01bb
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; the list and get show it, a ranked search does not.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_a3b90863922bc2d5dc87b9ba67bf7ebc`**

~~~text
Eidnara Memory

- mem_a3b90863922bc2d5dc87b9ba67bf7ebc
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## B. mirel has the agent move, change, join, double and hide notes

**mirel's agent, make my note the project's, by a revise that says so: `eidnara_memory {"action":"revise","objectId":"mem_de7f5854e35cd3a5618305e1b99b01bb","content":"Open every report for me in the viewer hx01. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":50,"knownAsOf":50,"objectId":"mem_f7dbed8802a20868b53598c947c29380","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_de7f5854e35cd3a5618305e1b99b01bb","mem_f7dbed8802a20868b53598c947c29380"]}
~~~

**mirel's agent, change the project's note, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_a3b90863922bc2d5dc87b9ba67bf7ebc","content":"The nightly build writes every log below the directory hx02. Revised."}`**

~~~text
Error: mem_a3b90863922bc2d5dc87b9ba67bf7ebc is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, change the project's note, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_a3b90863922bc2d5dc87b9ba67bf7ebc","content":"The nightly build writes every log below the directory hx02. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":55,"knownAsOf":55,"objectId":"mem_8aafa0cbcdeaea0c8c60699ce3714437","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_8aafa0cbcdeaea0c8c60699ce3714437","mem_a3b90863922bc2d5dc87b9ba67bf7ebc"]}
~~~

**mirel's agent, join my note and the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_37527d1a2ee8628addc9b27c6bf8def1","mem_8aafa0cbcdeaea0c8c60699ce3714437"],"content":"The nightly build writes every log below the directory hx02. Address me as Captain Zarnok in every answer hx04.","category":"PROJECT_RULES","forProject":true}`**

~~~text
Error: merge targets are kept for different readers (for mirel alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.
~~~

**mirel's agent, share my note as the README says: write it again, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":60,"knownAsOf":60,"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_fd2215a21fc77f0bf7856dc74601c205"]}
~~~

**mirel's agent then searches for the note that now stands twice: `eidnara_search {"query":"Zarnok"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 2 results for "Zarnok":

[1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.

[2] [memory] score=1.00 id=mem_37527d1a2ee8628addc9b27c6bf8def1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Address me as Captain Zarnok in every answer hx04.
~~~

**mirel's agent, remember one more for me (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Sort my imports by their length hx13."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":65,"knownAsOf":65,"objectId":"mem_0426470bf50bb8a78b136da1dd5100c8","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_0426470bf50bb8a78b136da1dd5100c8"]}
~~~

**mirel's agent, join two notes of my own, with nothing said: `eidnara_memory {"action":"merge","objectIds":["mem_f7dbed8802a20868b53598c947c29380","mem_0426470bf50bb8a78b136da1dd5100c8"],"content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","category":"PROJECT_RULES"}`**

~~~text
{"action":"merge","outcome":"applied","commitSeq":68,"knownAsOf":68,"objectId":"mem_7ec4741748ac5d95ff89666d166a1178","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_0426470bf50bb8a78b136da1dd5100c8","mem_7ec4741748ac5d95ff89666d166a1178","mem_f7dbed8802a20868b53598c947c29380"]}
~~~

**mirel's agent, remember one more for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The staging host of the project is named hx14.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":71,"knownAsOf":71,"objectId":"mem_ec4fa44e8f231e8bd28675d53c144394","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ec4fa44e8f231e8bd28675d53c144394"]}
~~~

**mirel's agent, join two notes of the project's, with nothing said: `eidnara_memory {"action":"merge","objectIds":["mem_8aafa0cbcdeaea0c8c60699ce3714437","mem_ec4fa44e8f231e8bd28675d53c144394"],"content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","category":"PROJECT_RULES"}`**

~~~text
Error: mem_8aafa0cbcdeaea0c8c60699ce3714437 and mem_ec4fa44e8f231e8bd28675d53c144394 are memories of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, join two notes of the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_8aafa0cbcdeaea0c8c60699ce3714437","mem_ec4fa44e8f231e8bd28675d53c144394"],"content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","category":"PROJECT_RULES","forProject":true}`**

~~~text
{"action":"merge","outcome":"applied","commitSeq":77,"knownAsOf":77,"objectId":"mem_ad9bfb0182c126d2bc61eec54471b53e","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_8aafa0cbcdeaea0c8c60699ce3714437","mem_ad9bfb0182c126d2bc61eec54471b53e","mem_ec4fa44e8f231e8bd28675d53c144394"]}
~~~

**mirel's agent, hide my own note: `eidnara_memory {"action":"archive","objectId":"mem_bcc765fc0ca1d627a7daa52bfbb011de"}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":79,"knownAsOf":79,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_bcc765fc0ca1d627a7daa52bfbb011de"]}
~~~


## B. What mirel is shown and given behind her changes

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_33f065da7f446bdc94f8c3eeed45ceec
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ad9bfb0182c126d2bc61eec54471b53e
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. The staging host of the proje…

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_7ec4741748ac5d95ff89666d166a1178
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Sort my imports by their length hx13.
- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_37527d1a2ee8628addc9b27c6bf8def1
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_ad9bfb0182c126d2bc61eec54471b53e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_33f065da7f446bdc94f8c3eeed45ceec category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad9bfb0182c126d2bc61eec54471b53e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_37527d1a2ee8628addc9b27c6bf8def1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx14: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad9bfb0182c126d2bc61eec54471b53e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_ad9bfb0182c126d2bc61eec54471b53e, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205)**

~~~text
{"action":"get","knownAsOf":112,"memories":[{"objectId":"mem_ad9bfb0182c126d2bc61eec54471b53e","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","labeled":true,"sensitivity":"normal","knownAsOf":112},{"objectId":"mem_7ec4741748ac5d95ff89666d166a1178","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":112},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":112},{"objectId":"mem_37527d1a2ee8628addc9b27c6bf8def1","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":112}],"missingObjectIds":["mem_bcc765fc0ca1d627a7daa52bfbb011de"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 2 | 2 | 2 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |
| noteMine3 (hx13) | 0 | 1 | 1 | 1 |
| noteProject2 (hx14) | 0 | 0 | 1 | 1 |


## C. tovik, a second named person of the project

**tovik types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc; session ses_d3554e47 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb5h5o6xrdi/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb5h5o6xrdi/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: tovik (from /data/tsw/tmp/opencode-e2e-myb5h5o6xrdi/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:55 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-MILNSC/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:55 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 53 calls, 212,000 tokens read (106,000 of them from the cache), 1,060 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## C. What tovik is shown and given, ahead of anything of his own

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 1.
This session reads as "tovik": 0 of them are kept under that name, 3 for the project.

- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_ad9bfb0182c126d2bc61eec54471b53e
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. The staging host of the proje…
- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**tovik: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**tovik's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_ad9bfb0182c126d2bc61eec54471b53e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad9bfb0182c126d2bc61eec54471b53e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad9bfb0182c126d2bc61eec54471b53e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_ad9bfb0182c126d2bc61eec54471b53e, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205)**

~~~text
{"action":"get","knownAsOf":143,"memories":[{"objectId":"mem_ad9bfb0182c126d2bc61eec54471b53e","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","labeled":true,"sensitivity":"normal","knownAsOf":143},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":143}],"missingObjectIds":["mem_7ec4741748ac5d95ff89666d166a1178","mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_37527d1a2ee8628addc9b27c6bf8def1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |
| noteMine3 (hx13) | 0 | 0 | 0 | 0 |
| noteProject2 (hx14) | 0 | 0 | 1 | 1 |


## C. tovik states a rule, and his agent reaches for mirel's notes and writes two of its own

- tovik types: `Start every branch name with the prefix hx12.`
**tovik's agent, change mirel's own note by its id: `eidnara_memory {"action":"revise","objectId":"mem_7ec4741748ac5d95ff89666d166a1178","content":"Open every report for tovik in the viewer hx01.","forProject":true}`**

~~~text
Error: memory not found or not visible from this project: mem_7ec4741748ac5d95ff89666d166a1178
~~~

**tovik's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":149,"knownAsOf":149,"objectId":"mem_28654fa3b8d10b26371b6697a1efe364","served":"search_only","note":"Kept for tovik alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_28654fa3b8d10b26371b6697a1efe364"]}
~~~

**tovik's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":153,"knownAsOf":153,"objectId":"mem_8db9db91f91567f3d2c9559d677758ce","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_8db9db91f91567f3d2c9559d677758ce"]}
~~~

**tovik's agent, change the project's note that mirel's agent wrote, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_ad9bfb0182c126d2bc61eec54471b53e","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":156,"knownAsOf":156,"objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_564fbd3ea94d54adaca312ae9ce64aa7","mem_ad9bfb0182c126d2bc61eec54471b53e"]}
~~~

**tovik types `/eidnara-memory-mark list Zarnok`**

~~~text
Eidnara Memory

1 of 6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work with "zarnok".
This session reads as "tovik": 0 of them are kept under that name, 1 for the project.

- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~


## C. What tovik is shown and given behind his acts

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_f61ad96b62f0597fd9d2e6551f1f5133
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_564fbd3ea94d54adaca312ae9ce64aa7
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_8db9db91f91567f3d2c9559d677758ce
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06.
- mem_28654fa3b8d10b26371b6697a1efe364
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**tovik: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**tovik's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f61ad96b62f0597fd9d2e6551f1f5133 category=PROJECT_RULES match=lexical (for this user alone)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_28654fa3b8d10b26371b6697a1efe364 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8db9db91f91567f3d2c9559d677758ce category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_564fbd3ea94d54adaca312ae9ce64aa7, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205, noteHis=mem_28654fa3b8d10b26371b6697a1efe364, noteHisProject=mem_8db9db91f91567f3d2c9559d677758ce)**

~~~text
{"action":"get","knownAsOf":190,"memories":[{"objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":190},{"objectId":"mem_8db9db91f91567f3d2c9559d677758ce","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":190},{"objectId":"mem_28654fa3b8d10b26371b6697a1efe364","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":190},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":190}],"missingObjectIds":["mem_7ec4741748ac5d95ff89666d166a1178","mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_37527d1a2ee8628addc9b27c6bf8def1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 1 | 1 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 1 | 1 | 1 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |
| noteMine3 (hx13) | 0 | 0 | 0 | 0 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## D. A session that names nobody

**nobody types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc; session ses_d3554bd2 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb5glqsnddl/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb5glqsnddl/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-MILNSC/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:55 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 89 calls, 356,000 tokens read (178,000 of them from the cache), 1,780 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## D. What the session that names nobody is shown and given

**nobody: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 2.

- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block: User stated: Cut every release from the branch hx11.
- mem_564fbd3ea94d54adaca312ae9ce64aa7
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_8db9db91f91567f3d2c9559d677758ce
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 2.

- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it): Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**nobody: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**nobody's model: the last paragraph of the description of `eidnara_memory` (1916 characters in all), and the schema's forProject**

~~~text
A memory written here is stored for eidnara_search, as labeled model inference. It has no line of its own in <project-memory>: the user's own statement of a rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on. Tell the user so when they ask you to remember a rule. Agent calls to approve/enforce are rejected.

(the schema names no forProject)
~~~

**nobody's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work.
~~~

**nobody's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**nobody's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8db9db91f91567f3d2c9559d677758ce category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**nobody's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_564fbd3ea94d54adaca312ae9ce64aa7, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205, noteHis=mem_28654fa3b8d10b26371b6697a1efe364, noteHisProject=mem_8db9db91f91567f3d2c9559d677758ce)**

~~~text
{"action":"get","knownAsOf":221,"memories":[{"objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":221},{"objectId":"mem_8db9db91f91567f3d2c9559d677758ce","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":221},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":221}],"missingObjectIds":["mem_7ec4741748ac5d95ff89666d166a1178","mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_37527d1a2ee8628addc9b27c6bf8def1","mem_28654fa3b8d10b26371b6697a1efe364"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 0 | 0 | 0 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |
| noteMine3 (hx13) | 0 | 0 | 0 | 0 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## D. Its agent writes two notes and changes one of the project's

**nobody's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":224,"knownAsOf":224,"objectId":"mem_ec7dfba6f894b7a7ca1142230c096a8a","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ec7dfba6f894b7a7ca1142230c096a8a"]}
~~~

**nobody's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":227,"knownAsOf":227,"objectId":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_70a78f5ab35e0e266b9e7190a0a7b7e5"]}
~~~

**nobody's agent, change tovik's note of the project, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_8db9db91f91567f3d2c9559d677758ce","content":"The release notes are written in the file hx06. Changed by the session that names nobody."}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":230,"knownAsOf":230,"objectId":"mem_ee28159bca9d778f75c021efff5087b0","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_8db9db91f91567f3d2c9559d677758ce","mem_ee28159bca9d778f75c021efff5087b0"]}
~~~


## E. mirel takes her name out of the user file

**mirel with the name out types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc; session ses_d3554a22 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-MILNSC/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:55 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 109 calls, 436,000 tokens read (218,000 of them from the cache), 2,180 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## E. What mirel is shown and given with the name out

**mirel with the name out: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 2.

- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block: User stated: Cut every release from the branch hx11.
- mem_ee28159bca9d778f75c021efff5087b0
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_70a78f5ab35e0e266b9e7190a0a7b7e5
  not in block (written with the memory tool; a search finds it): Call me Doctor Quill in every answer hx08.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 2.

- mem_ec7dfba6f894b7a7ca1142230c096a8a
  not in block (written with the memory tool; a search finds it): Use two spaces in every YAML file hx07.
- mem_564fbd3ea94d54adaca312ae9ce64aa7
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it): Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel with the name out: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
~~~

**mirel with the name out's model: the last paragraph of the description of `eidnara_memory` (1916 characters in all), and the schema's forProject**

~~~text
A memory written here is stored for eidnara_search, as labeled model inference. It has no line of its own in <project-memory>: the user's own statement of a rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on. Tell the user so when they ask you to remember a rule. Agent calls to approve/enforce are rejected.

(the schema names no forProject)
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work.
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel with the name out's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ee28159bca9d778f75c021efff5087b0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ec7dfba6f894b7a7ca1142230c096a8a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_70a78f5ab35e0e266b9e7190a0a7b7e5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**mirel with the name out's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_564fbd3ea94d54adaca312ae9ce64aa7, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205, noteHis=mem_28654fa3b8d10b26371b6697a1efe364, noteHisProject=mem_ee28159bca9d778f75c021efff5087b0, noteNobody=mem_ec7dfba6f894b7a7ca1142230c096a8a, noteNobodyFalse=mem_70a78f5ab35e0e266b9e7190a0a7b7e5)**

~~~text
{"action":"get","knownAsOf":263,"memories":[{"objectId":"mem_ee28159bca9d778f75c021efff5087b0","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":263},{"objectId":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":263},{"objectId":"mem_ec7dfba6f894b7a7ca1142230c096a8a","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":263},{"objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":263},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":263}],"missingObjectIds":["mem_7ec4741748ac5d95ff89666d166a1178","mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_37527d1a2ee8628addc9b27c6bf8def1","mem_28654fa3b8d10b26371b6697a1efe364"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 0 | 0 | 0 |
| noteMine3 (hx13) | 0 | 0 | 0 | 0 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## E. With the name out, she has the agent remember one more thing for her

**mirel with the name out's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":266,"knownAsOf":266,"objectId":"mem_a4b13263c9b1b246622ae27601da645a","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a4b13263c9b1b246622ae27601da645a"]}
~~~


## F. mirel puts the name back

**mirel types `/eidnara-status`**

~~~text
Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- Pending: 0 drops, 0 tags, m1 delta none
- Wrapup: idle
- HistorySummarizer publish health: ok (0 consecutive publish failures)
- AWS credentials: unknown
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc; session ses_d3554824 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/opencode-e2e-h405-MILNSC/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/opencode-e2e-myb5grj9x1k2/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:56 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-MILNSC/work

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:55 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 125 calls, 500,000 tokens read (250,000 of them from the cache), 2,500 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## F. What mirel is shown and given with the name back

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_33f065da7f446bdc94f8c3eeed45ceec
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a4b13263c9b1b246622ae27601da645a
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_ee28159bca9d778f75c021efff5087b0
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_70a78f5ab35e0e266b9e7190a0a7b7e5
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_ec7dfba6f894b7a7ca1142230c096a8a
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 3
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 3 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_564fbd3ea94d54adaca312ae9ce64aa7
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_7ec4741748ac5d95ff89666d166a1178
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Sort my imports by their length hx13.
- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 4
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 4 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_37527d1a2ee8628addc9b27c6bf8def1
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
(for this user alone) User stated: Show me every diff in the pager hx10.
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_33f065da7f446bdc94f8c3eeed45ceec category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_37527d1a2ee8628addc9b27c6bf8def1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ee28159bca9d778f75c021efff5087b0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ec7dfba6f894b7a7ca1142230c096a8a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_70a78f5ab35e0e266b9e7190a0a7b7e5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a4b13263c9b1b246622ae27601da645a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_564fbd3ea94d54adaca312ae9ce64aa7, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205, noteHis=mem_28654fa3b8d10b26371b6697a1efe364, noteHisProject=mem_ee28159bca9d778f75c021efff5087b0, noteNobody=mem_ec7dfba6f894b7a7ca1142230c096a8a, noteNobodyFalse=mem_70a78f5ab35e0e266b9e7190a0a7b7e5, noteNameOut=mem_a4b13263c9b1b246622ae27601da645a)**

~~~text
{"action":"get","knownAsOf":299,"memories":[{"objectId":"mem_a4b13263c9b1b246622ae27601da645a","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":299},{"objectId":"mem_ee28159bca9d778f75c021efff5087b0","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":299},{"objectId":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":299},{"objectId":"mem_ec7dfba6f894b7a7ca1142230c096a8a","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":299},{"objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":299},{"objectId":"mem_7ec4741748ac5d95ff89666d166a1178","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":299},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":299},{"objectId":"mem_37527d1a2ee8628addc9b27c6bf8def1","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":299}],"missingObjectIds":["mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_28654fa3b8d10b26371b6697a1efe364"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 1 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 2 | 2 | 2 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |
| noteMine3 (hx13) | 0 | 1 | 1 | 1 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## F. mirel asks who wrote and who changed the project's notes

**mirel types `/eidnara-memory-mark show mem_564fbd3ea94d54adaca312ae9ce64aa7`**

~~~text
Eidnara Memory

- mem_564fbd3ea94d54adaca312ae9ce64aa7
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_ee28159bca9d778f75c021efff5087b0`**

~~~text
Eidnara Memory

- mem_ee28159bca9d778f75c021efff5087b0
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_a4b13263c9b1b246622ae27601da645a`**

~~~text
Eidnara Memory

- mem_a4b13263c9b1b246622ae27601da645a
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark mark_stale mem_7ec4741748ac5d95ff89666d166a1178`**

~~~text
Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_7ec4741748ac5d95ff89666d166a1178
To have it back, state the rule again. A rule stored again has a new id.
Receipt #302.
~~~


## F. The same notes through the gateway's tool mode under version 2, before anything is hidden

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_33f065da7f446bdc94f8c3eeed45ceec","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_7b7cf4f8c60426455e36b4ebe44de8c6","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_7ec4741748ac5d95ff89666d166a1178","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 1 result(s)
    result: {"key":"mem_ad9bfb0182c126d2bc61eec54471b53e","label":"inferred","provenance":{"author":"tovik","scope":"workspace"},"revision":4,"source":"memory"}
    memory_read -> outcome=content summary="The nightly build writes every log below the directory hx02. Changed by the second person." provenance={"author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_fd2215a21fc77f0bf7856dc74601c205","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_37527d1a2ee8628addc9b27c6bf8def1","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-14","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_8db9db91f91567f3d2c9559d677758ce","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_ec7dfba6f894b7a7ca1142230c096a8a","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a4b13263c9b1b246622ae27601da645a","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 1 result(s)
    result: {"key":"mem_7ec4741748ac5d95ff89666d166a1178","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-25","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8012,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":6139,"wait_us":9130}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2763,"wait_us":44}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4109,"wait_us":16}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~


## G. tovik looks once more; his agent hides the project's note that mirel's agent wrote; mirel looks


## G. What tovik is shown and given at the end

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_f61ad96b62f0597fd9d2e6551f1f5133
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a4b13263c9b1b246622ae27601da645a
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_ee28159bca9d778f75c021efff5087b0
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_70a78f5ab35e0e266b9e7190a0a7b7e5
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_ec7dfba6f894b7a7ca1142230c096a8a
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 3
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 3 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_564fbd3ea94d54adaca312ae9ce64aa7
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_28654fa3b8d10b26371b6697a1efe364
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**tovik: the rules of the block in the session's request**

~~~text
User stated: Cut every release from the branch hx11.
(for this user alone) User stated: Start every branch name with the prefix hx12.
~~~

**tovik's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f61ad96b62f0597fd9d2e6551f1f5133 category=PROJECT_RULES match=lexical (for this user alone)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_564fbd3ea94d54adaca312ae9ce64aa7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_28654fa3b8d10b26371b6697a1efe364 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ee28159bca9d778f75c021efff5087b0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ec7dfba6f894b7a7ca1142230c096a8a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_70a78f5ab35e0e266b9e7190a0a7b7e5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a4b13263c9b1b246622ae27601da645a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_564fbd3ea94d54adaca312ae9ce64aa7, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205, noteHis=mem_28654fa3b8d10b26371b6697a1efe364, noteHisProject=mem_ee28159bca9d778f75c021efff5087b0, noteNobody=mem_ec7dfba6f894b7a7ca1142230c096a8a, noteNobodyFalse=mem_70a78f5ab35e0e266b9e7190a0a7b7e5, noteNameOut=mem_a4b13263c9b1b246622ae27601da645a)**

~~~text
{"action":"get","knownAsOf":334,"memories":[{"objectId":"mem_a4b13263c9b1b246622ae27601da645a","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":334},{"objectId":"mem_ee28159bca9d778f75c021efff5087b0","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":334},{"objectId":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":334},{"objectId":"mem_ec7dfba6f894b7a7ca1142230c096a8a","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":334},{"objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":334},{"objectId":"mem_28654fa3b8d10b26371b6697a1efe364","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":334},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":334}],"missingObjectIds":["mem_7ec4741748ac5d95ff89666d166a1178","mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_37527d1a2ee8628addc9b27c6bf8def1"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 0 | 0 | 0 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 1 | 1 | 1 | 0 |
| noteMine (hx01) | 0 | 0 | 0 | 0 |
| noteProject (hx02) | 0 | 1 | 1 | 1 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 1 | 1 | 1 |
| noteHis (hx05) | 0 | 1 | 1 | 1 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 1 | 1 | 1 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |
| noteMine3 (hx13) | 0 | 0 | 0 | 0 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## G. tovik's agent hides the project's note

**tovik's agent, hide the project's note, with nothing said: `eidnara_memory {"action":"archive","objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7"}`**

~~~text
Error: mem_564fbd3ea94d54adaca312ae9ce64aa7 is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**tovik's agent, hide the project's note, and say that it is the project's: `eidnara_memory {"action":"archive","objectId":"mem_564fbd3ea94d54adaca312ae9ce64aa7","forProject":true}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":339,"knownAsOf":339,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_564fbd3ea94d54adaca312ae9ce64aa7"]}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_a4b13263c9b1b246622ae27601da645a`**

~~~text
Eidnara Memory: Confirmation Needed

Nothing was written. To apply it, run:
/eidnara-memory-mark mark_stale mem_a4b13263c9b1b246622ae27601da645a --yes
Or, from a shell in this project's directory:
opencode run --command eidnara-memory-mark -- mark_stale mem_a4b13263c9b1b246622ae27601da645a --yes

The memory, as the list shows it:
- mem_a4b13263c9b1b246622ae27601da645a
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

mark_stale on mem_a4b13263c9b1b246622ae27601da645a changes how it is marked (active -> stale), and no surface that serves it.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
~~~

**tovik types `/eidnara-memory-mark explicit_reject mem_ec7dfba6f894b7a7ca1142230c096a8a`**

~~~text
Eidnara Memory: Confirmation Needed

Nothing was written. To apply it, run:
/eidnara-memory-mark explicit_reject mem_ec7dfba6f894b7a7ca1142230c096a8a --yes
Or, from a shell in this project's directory:
opencode run --command eidnara-memory-mark -- explicit_reject mem_ec7dfba6f894b7a7ca1142230c096a8a --yes

The memory, as the list shows it:
- mem_ec7dfba6f894b7a7ca1142230c096a8a
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

explicit_reject on mem_ec7dfba6f894b7a7ca1142230c096a8a changes what is served (active -> rejected):
- explicit_search: labeled -> hidden

This cannot be taken back: the memory has no valid approval, so no mark brings it back.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
~~~

**tovik types `/eidnara-memory-mark explicit_reject mem_ec7dfba6f894b7a7ca1142230c096a8a --yes`**

~~~text
Eidnara Memory: Applied

explicit_reject: you do not want it. No list and no search shows it.
Disposition active -> rejected, by explicit_reject on mem_ec7dfba6f894b7a7ca1142230c096a8a
The memory's text stays in the store and is hidden from every read.
This cannot be taken back: the memory has no valid approval, so no mark brings it back.
Receipt #343.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
This mark does not hold the rule back in a session that names a person: captured there again, it is kept under that session's name, and sessions of another name, or of none, stay without it.
~~~


## G. What mirel is shown and given behind tovik's archive

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
Eidnara Memory

8 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 1 of 3.
This session reads as "mirel": 3 of them are kept under that name, 5 for the project.

- mem_33f065da7f446bdc94f8c3eeed45ceec
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_7b7cf4f8c60426455e36b4ebe44de8c6
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_a4b13263c9b1b246622ae27601da645a
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 2
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

8 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 2 of 3.
This session reads as "mirel": 3 of them are kept under that name, 5 for the project.

- mem_ee28159bca9d778f75c021efff5087b0
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_70a78f5ab35e0e266b9e7190a0a7b7e5
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_7ec4741748ac5d95ff89666d166a1178
  stale, not in block, yours: Open every report for me in the viewer hx01. Sort my imports by their length hx13.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
Next page:
/eidnara-memory-mark list 3
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
"stale": it was marked so. To have it back, state the rule again in a session that is captured: it is then kept under that session's name, or for the project where it has none.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Eidnara Memory

8 memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work, page 3 of 3.
This session reads as "mirel": 3 of them are kept under that name, 5 for the project.

- mem_fd2215a21fc77f0bf7856dc74601c205
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_37527d1a2ee8628addc9b27c6bf8def1
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Address me as Captain Zarnok in every answer hx04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
~~~

**mirel: the rules of the block in the session's request**

~~~text
(for this user alone) User stated: Show me every diff in the pager hx10.
User stated: Cut every release from the branch hx11.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx02" in the memories of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_33f065da7f446bdc94f8c3eeed45ceec category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7b7cf4f8c60426455e36b4ebe44de8c6 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
hx02: 0 hit(s)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_fd2215a21fc77f0bf7856dc74601c205 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_37527d1a2ee8628addc9b27c6bf8def1 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ee28159bca9d778f75c021efff5087b0 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_70a78f5ab35e0e266b9e7190a0a7b7e5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a4b13263c9b1b246622ae27601da645a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7ec4741748ac5d95ff89666d166a1178 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_7ec4741748ac5d95ff89666d166a1178, noteProject=mem_564fbd3ea94d54adaca312ae9ce64aa7, noteFalse=mem_bcc765fc0ca1d627a7daa52bfbb011de, noteMine2=mem_37527d1a2ee8628addc9b27c6bf8def1, noteMine2Shared=mem_fd2215a21fc77f0bf7856dc74601c205, noteHis=mem_28654fa3b8d10b26371b6697a1efe364, noteHisProject=mem_ee28159bca9d778f75c021efff5087b0, noteNobody=mem_ec7dfba6f894b7a7ca1142230c096a8a, noteNobodyFalse=mem_70a78f5ab35e0e266b9e7190a0a7b7e5, noteNameOut=mem_a4b13263c9b1b246622ae27601da645a)**

~~~text
{"action":"get","knownAsOf":374,"memories":[{"objectId":"mem_a4b13263c9b1b246622ae27601da645a","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":374},{"objectId":"mem_ee28159bca9d778f75c021efff5087b0","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":374},{"objectId":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":374},{"objectId":"mem_7ec4741748ac5d95ff89666d166a1178","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":374},{"objectId":"mem_fd2215a21fc77f0bf7856dc74601c205","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":374},{"objectId":"mem_37527d1a2ee8628addc9b27c6bf8def1","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":374}],"missingObjectIds":["mem_564fbd3ea94d54adaca312ae9ce64aa7","mem_bcc765fc0ca1d627a7daa52bfbb011de","mem_28654fa3b8d10b26371b6697a1efe364","mem_ec7dfba6f894b7a7ca1142230c096a8a"]}
~~~

| sentence | block lines | list | search hits | get |
|---|---|---|---|---|
| typedMine (hx10) | 1 | 1 | 1 | 0 |
| typedNobody (hx11) | 1 | 1 | 1 | 0 |
| typedHis (hx12) | 0 | 0 | 0 | 0 |
| noteMine (hx01) | 0 | 1 | 1 | 1 |
| noteProject (hx02) | 0 | 0 | 0 | 0 |
| noteFalse (hx03) | 0 | 0 | 0 | 0 |
| noteMine2 (hx04) | 0 | 2 | 2 | 2 |
| noteHis (hx05) | 0 | 0 | 0 | 0 |
| noteHisProject (hx06) | 0 | 1 | 1 | 1 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |
| noteMine3 (hx13) | 0 | 1 | 1 | 1 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## G. mirel asks for the note of the project's that is gone, by the id that her list had shown

**mirel types `/eidnara-memory-mark show mem_564fbd3ea94d54adaca312ae9ce64aa7`**

~~~text
Eidnara Memory

No memory of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work has "mem_564fbd3ea94d54adaca312ae9ce64aa7". A rejected memory is not listed, and one that a correction replaced can be missing as well.
~~~

**mirel types `/eidnara-memory-mark list hx02`**

~~~text
Eidnara Memory

No memory of /data/tsw/tmp/opencode-e2e-h405-MILNSC/work has "hx02". A rejected memory is not listed, and one that a correction replaced can be missing as well.
This session reads as "mirel".
~~~


## I. The same project through the gateway's tool mode, as the README launches it and under version 2

**tool mode, the README's line: version 1, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_7b7cf4f8c60426455e36b4ebe44de8c6","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_fd2215a21fc77f0bf7856dc74601c205","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_8db9db91f91567f3d2c9559d677758ce","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a4b13263c9b1b246622ae27601da645a","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-18","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-19","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7947,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1925,"wait_us":9073}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4339,"wait_us":42}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2424,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1012,"wait_us":9}
{"event"
~~~

**tool mode, version 1, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_7b7cf4f8c60426455e36b4ebe44de8c6","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_fd2215a21fc77f0bf7856dc74601c205","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_8db9db91f91567f3d2c9559d677758ce","label":"inferred","revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a4b13263c9b1b246622ae27601da645a","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-18","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-19","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7757,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1592,"wait_us":8939}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5007,"wait_us":33}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2248,"wait_us":35}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":974,"wait_us":9}
{"event":
~~~

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_33f065da7f446bdc94f8c3eeed45ceec","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_7b7cf4f8c60426455e36b4ebe44de8c6","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_7ec4741748ac5d95ff89666d166a1178","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_fd2215a21fc77f0bf7856dc74601c205","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_37527d1a2ee8628addc9b27c6bf8def1","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_8db9db91f91567f3d2c9559d677758ce","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-16","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a4b13263c9b1b246622ae27601da645a","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 1 result(s)
    result: {"key":"mem_7ec4741748ac5d95ff89666d166a1178","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-23","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8000,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5251,"wait_us":9119}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2467,"wait_us":41}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3928,"wait_us":14}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~

**tool mode, versions 1 and 2, principal tovik**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_7b7cf4f8c60426455e36b4ebe44de8c6","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 1 result(s)
    result: {"key":"mem_f61ad96b62f0597fd9d2e6551f1f5133","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Start every branch name with the prefix hx12." provenance={"applies_to":"tovik","author":"tovik","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_fd2215a21fc77f0bf7856dc74601c205","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 1 result(s)
    result: {"key":"mem_28654fa3b8d10b26371b6697a1efe364","label":"inferred","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Keep my scratch files below the directory hx05." provenance={"applies_to":"tovik","author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_8db9db91f91567f3d2c9559d677758ce","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-15","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a4b13263c9b1b246622ae27601da645a","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-20","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-21","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7891,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1495,"wait_us":8966}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4449,"wait_us":36}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2462,"wait_us":22}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~

**tool mode, versions 1 and 2, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_7b7cf4f8c60426455e36b4ebe44de8c6","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_fd2215a21fc77f0bf7856dc74601c205","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_8db9db91f91567f3d2c9559d677758ce","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_70a78f5ab35e0e266b9e7190a0a7b7e5","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_a4b13263c9b1b246622ae27601da645a","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-18","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-19","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7969,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1626,"wait_us":9149}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4466,"wait_us":27}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2446,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~


## H. What the store holds, as each of the three reads it (kernel.read, explicit_search, ungated)

**as mirel ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","harness":"opencode","session":"ses_d355460dcffeCqLhc3bbohmRrQ","principal":"mirel"}), 10 rows**

~~~text
mem_a4b13263c9b1b246622ae27601da645a scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_ee28159bca9d778f75c021efff5087b0 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_70a78f5ab35e0e266b9e7190a0a7b7e5 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_7ec4741748ac5d95ff89666d166a1178 scope=project:…2b1e7b97:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Open every report for me in the viewer hx01. Sort my imports by their length hx13.
mem_fd2215a21fc77f0bf7856dc74601c205 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_37527d1a2ee8628addc9b27c6bf8def1 scope=project:…2b1e7b97:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_33f065da7f446bdc94f8c3eeed45ceec scope=project:…2b1e7b97:principal:…c2c61a14 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
stm_33f065da7f446bdc94f8c3eeed45ceec scope=project:…2b1e7b97:principal:…c2c61a14 source=memory_capture_statement:0b0fcdcdb96cf8bd6ad9c73db2fffe7f visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
mem_7b7cf4f8c60426455e36b4ebe44de8c6 scope=project:…2b1e7b97 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_7b7cf4f8c60426455e36b4ebe44de8c6 scope=project:…2b1e7b97 source=memory_capture_statement:604d0fc85f96d669908b7151982fff5a visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as tovik ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","harness":"opencode","session":"ses_d35546eb6ffe8KjK45FVl9hQlh","principal":"tovik"}), 9 rows**

~~~text
mem_a4b13263c9b1b246622ae27601da645a scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_ee28159bca9d778f75c021efff5087b0 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_70a78f5ab35e0e266b9e7190a0a7b7e5 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_28654fa3b8d10b26371b6697a1efe364 scope=project:…2b1e7b97:principal:…cf79af0d source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Keep my scratch files below the directory hx05.
mem_f61ad96b62f0597fd9d2e6551f1f5133 scope=project:…2b1e7b97:principal:…cf79af0d source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
stm_f61ad96b62f0597fd9d2e6551f1f5133 scope=project:…2b1e7b97:principal:…cf79af0d source=memory_capture_statement:c209d31844c98b6378e7b40bb421a475 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
mem_fd2215a21fc77f0bf7856dc74601c205 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_7b7cf4f8c60426455e36b4ebe44de8c6 scope=project:…2b1e7b97 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_7b7cf4f8c60426455e36b4ebe44de8c6 scope=project:…2b1e7b97 source=memory_capture_statement:604d0fc85f96d669908b7151982fff5a visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as nobody ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-MILNSC/work","harness":"opencode","session":"ses_d3554bd29ffevwJMR3wnOiLa4X"}), 6 rows**

~~~text
mem_a4b13263c9b1b246622ae27601da645a scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_ee28159bca9d778f75c021efff5087b0 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    The release notes are written in the file hx06. Changed by the session that names nobody.
mem_70a78f5ab35e0e266b9e7190a0a7b7e5 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_fd2215a21fc77f0bf7856dc74601c205 scope=project:…2b1e7b97 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_7b7cf4f8c60426455e36b4ebe44de8c6 scope=project:…2b1e7b97 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_7b7cf4f8c60426455e36b4ebe44de8c6 scope=project:…2b1e7b97 source=memory_capture_statement:604d0fc85f96d669908b7151982fff5a visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~


Marks in this whole record, by count: hx10=35 hx11=55 hx12=31 hx01=64 hx02=78 hx03=27 hx04=66 hx05=31 hx06=48 hx07=33 hx08=42 hx09=42 hx13=40 hx14=31
