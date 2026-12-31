# Outside seat h405: the agent's note between "mine alone" and "the project's", in pi

## 0. A session that names nobody types a rule

- nobody types: `Cut every release from the branch hx11.`

## A. mirel states a rule and has the agent remember four things

**mirel types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/pi-e2e-1798696783624-h61wsy/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 5:59 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:59 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 4,000 tokens read (2,000 of them from the cache), 20 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel types: `Show me every diff in the pager hx10.`
**mirel's agent, remember this (nothing said of whom it is for): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":6,"knownAsOf":6,"objectId":"mem_4fa5a02ef04c52e54630ac795751389f","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_4fa5a02ef04c52e54630ac795751389f"]}
~~~

**mirel's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":9,"knownAsOf":9,"objectId":"mem_f52be632a77d15c9f2d0346b00b4e84e","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_f52be632a77d15c9f2d0346b00b4e84e"]}
~~~

**mirel's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":12,"knownAsOf":12,"objectId":"mem_ae732c7ba749358e4e7c83bf5d64f2a6","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ae732c7ba749358e4e7c83bf5d64f2a6"]}
~~~

**mirel's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":15,"knownAsOf":15,"objectId":"mem_9b280e5aa7d93c759fb52a4827032795","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_9b280e5aa7d93c759fb52a4827032795"]}
~~~


## A. What mirel is shown and given

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_9aea11516b06e597435944c4d96e7a36
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_9b280e5aa7d93c759fb52a4827032795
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 2.
This session reads as "mirel": 4 of them are kept under that name, 2 for the project.

- mem_ae732c7ba749358e4e7c83bf5d64f2a6
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Greet me in Dutch at the start of every session hx03.
- mem_f52be632a77d15c9f2d0346b00b4e84e
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.
- mem_4fa5a02ef04c52e54630ac795751389f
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_4fa5a02ef04c52e54630ac795751389f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_f52be632a77d15c9f2d0346b00b4e84e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9aea11516b06e597435944c4d96e7a36 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_4fa5a02ef04c52e54630ac795751389f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f52be632a77d15c9f2d0346b00b4e84e category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ae732c7ba749358e4e7c83bf5d64f2a6 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9b280e5aa7d93c759fb52a4827032795 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_4fa5a02ef04c52e54630ac795751389f, noteProject=mem_f52be632a77d15c9f2d0346b00b4e84e, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795)**

~~~text
{"action":"get","knownAsOf":47,"memories":[{"objectId":"mem_9b280e5aa7d93c759fb52a4827032795","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":47},{"objectId":"mem_ae732c7ba749358e4e7c83bf5d64f2a6","category":"PROJECT_RULES","content":"Greet me in Dutch at the start of every session hx03.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":47},{"objectId":"mem_f52be632a77d15c9f2d0346b00b4e84e","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02.","labeled":true,"sensitivity":"normal","knownAsOf":47},{"objectId":"mem_4fa5a02ef04c52e54630ac795751389f","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":47}],"missingObjectIds":[]}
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

**mirel types `/eidnara-memory-mark show mem_4fa5a02ef04c52e54630ac795751389f`**

~~~text
[notify] ## Eidnara Memory

- mem_4fa5a02ef04c52e54630ac795751389f
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; the list and get show it, a ranked search does not.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_f52be632a77d15c9f2d0346b00b4e84e`**

~~~text
[notify] ## Eidnara Memory

- mem_f52be632a77d15c9f2d0346b00b4e84e
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~


## B. mirel has the agent move, change, join, double and hide notes

**mirel's agent, make my note the project's, by a revise that says so: `eidnara_memory {"action":"revise","objectId":"mem_4fa5a02ef04c52e54630ac795751389f","content":"Open every report for me in the viewer hx01. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":50,"knownAsOf":50,"objectId":"mem_b543719680f0a7dc23593f8c827d3ccb","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_4fa5a02ef04c52e54630ac795751389f","mem_b543719680f0a7dc23593f8c827d3ccb"]}
~~~

**mirel's agent, change the project's note, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_f52be632a77d15c9f2d0346b00b4e84e","content":"The nightly build writes every log below the directory hx02. Revised."}`**

~~~text
Error: mem_f52be632a77d15c9f2d0346b00b4e84e is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, change the project's note, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_f52be632a77d15c9f2d0346b00b4e84e","content":"The nightly build writes every log below the directory hx02. Revised.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":56,"knownAsOf":56,"objectId":"mem_07e1b1fd53579d36d3cfdd3a82f46fe1","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_07e1b1fd53579d36d3cfdd3a82f46fe1","mem_f52be632a77d15c9f2d0346b00b4e84e"]}
~~~

**mirel's agent, join my note and the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_9b280e5aa7d93c759fb52a4827032795","mem_07e1b1fd53579d36d3cfdd3a82f46fe1"],"content":"The nightly build writes every log below the directory hx02. Address me as Captain Zarnok in every answer hx04.","category":"PROJECT_RULES","forProject":true}`**

~~~text
Error: merge targets are kept for different readers (for mirel alone, and for the project); one survivor cannot stand for both. Merge the memories of one kind.
~~~

**mirel's agent, share my note as the README says: write it again, for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":61,"knownAsOf":61,"objectId":"mem_b5ea8350f0e23784d033e7702a898759","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_b5ea8350f0e23784d033e7702a898759"]}
~~~

**mirel's agent then searches for the note that now stands twice: `eidnara_search {"query":"Zarnok"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 2 results for "Zarnok":

[1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Address me as Captain Zarnok in every answer hx04.

[2] [memory] score=1.00 id=mem_9b280e5aa7d93c759fb52a4827032795 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Address me as Captain Zarnok in every answer hx04.
~~~

**mirel's agent, remember one more for me (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Sort my imports by their length hx13."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":66,"knownAsOf":66,"objectId":"mem_a1a1f26a0d73b14cce6ce92c328c49ee","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a1a1f26a0d73b14cce6ce92c328c49ee"]}
~~~

**mirel's agent, join two notes of my own, with nothing said: `eidnara_memory {"action":"merge","objectIds":["mem_b543719680f0a7dc23593f8c827d3ccb","mem_a1a1f26a0d73b14cce6ce92c328c49ee"],"content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","category":"PROJECT_RULES"}`**

~~~text
{"action":"merge","outcome":"applied","commitSeq":69,"knownAsOf":69,"objectId":"mem_605dc58b7a0c535fe85953b5a22c04af","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_605dc58b7a0c535fe85953b5a22c04af","mem_a1a1f26a0d73b14cce6ce92c328c49ee","mem_b543719680f0a7dc23593f8c827d3ccb"]}
~~~

**mirel's agent, remember one more for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The staging host of the project is named hx14.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":72,"knownAsOf":72,"objectId":"mem_d214fb25eb518241029c7f17ba3a7ba8","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_d214fb25eb518241029c7f17ba3a7ba8"]}
~~~

**mirel's agent, join two notes of the project's, with nothing said: `eidnara_memory {"action":"merge","objectIds":["mem_07e1b1fd53579d36d3cfdd3a82f46fe1","mem_d214fb25eb518241029c7f17ba3a7ba8"],"content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","category":"PROJECT_RULES"}`**

~~~text
Error: mem_07e1b1fd53579d36d3cfdd3a82f46fe1 and mem_d214fb25eb518241029c7f17ba3a7ba8 are memories of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**mirel's agent, join two notes of the project's, and say that it is the project's: `eidnara_memory {"action":"merge","objectIds":["mem_07e1b1fd53579d36d3cfdd3a82f46fe1","mem_d214fb25eb518241029c7f17ba3a7ba8"],"content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","category":"PROJECT_RULES","forProject":true}`**

~~~text
{"action":"merge","outcome":"applied","commitSeq":77,"knownAsOf":77,"objectId":"mem_0e1c558a852ca06f7b87439fb37f29d5","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_07e1b1fd53579d36d3cfdd3a82f46fe1","mem_0e1c558a852ca06f7b87439fb37f29d5","mem_d214fb25eb518241029c7f17ba3a7ba8"]}
~~~

**mirel's agent, hide my own note: `eidnara_memory {"action":"archive","objectId":"mem_ae732c7ba749358e4e7c83bf5d64f2a6"}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":80,"knownAsOf":80,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_ae732c7ba749358e4e7c83bf5d64f2a6"]}
~~~


## B. What mirel is shown and given behind her changes

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_9aea11516b06e597435944c4d96e7a36
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_0e1c558a852ca06f7b87439fb37f29d5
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 2.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_605dc58b7a0c535fe85953b5a22c04af
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Sort my imports by their length hx13.
- mem_b5ea8350f0e23784d033e7702a898759
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_9b280e5aa7d93c759fb52a4827032795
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_0e1c558a852ca06f7b87439fb37f29d5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9aea11516b06e597435944c4d96e7a36 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0e1c558a852ca06f7b87439fb37f29d5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_9b280e5aa7d93c759fb52a4827032795 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx14: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0e1c558a852ca06f7b87439fb37f29d5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_0e1c558a852ca06f7b87439fb37f29d5, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759)**

~~~text
{"action":"get","knownAsOf":112,"memories":[{"objectId":"mem_0e1c558a852ca06f7b87439fb37f29d5","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","labeled":true,"sensitivity":"normal","knownAsOf":112},{"objectId":"mem_605dc58b7a0c535fe85953b5a22c04af","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":112},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":112},{"objectId":"mem_9b280e5aa7d93c759fb52a4827032795","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":112}],"missingObjectIds":["mem_ae732c7ba749358e4e7c83bf5d64f2a6"]}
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: tovik (from /data/tsw/tmp/pi-e2e-1798696783625-zaf3qk/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:00 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work
- Memories: 3, 2+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:59 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 94 calls, 376,000 tokens read (188,000 of them from the cache), 1,880 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## C. What tovik is shown and given, ahead of anything of his own

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 1.
This session reads as "tovik": 0 of them are kept under that name, 3 for the project.

- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_0e1c558a852ca06f7b87439fb37f29d5
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. The staging host of the proje…
- mem_b5ea8350f0e23784d033e7702a898759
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_0e1c558a852ca06f7b87439fb37f29d5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0e1c558a852ca06f7b87439fb37f29d5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0e1c558a852ca06f7b87439fb37f29d5 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_0e1c558a852ca06f7b87439fb37f29d5, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759)**

~~~text
{"action":"get","knownAsOf":144,"memories":[{"objectId":"mem_0e1c558a852ca06f7b87439fb37f29d5","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. The staging host of the project is named hx14.","labeled":true,"sensitivity":"normal","knownAsOf":144},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":144}],"missingObjectIds":["mem_605dc58b7a0c535fe85953b5a22c04af","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_9b280e5aa7d93c759fb52a4827032795"]}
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
**tovik's agent, change mirel's own note by its id: `eidnara_memory {"action":"revise","objectId":"mem_605dc58b7a0c535fe85953b5a22c04af","content":"Open every report for tovik in the viewer hx01.","forProject":true}`**

~~~text
Error: memory not found or not visible from this project: mem_605dc58b7a0c535fe85953b5a22c04af
~~~

**tovik's agent, remember this (nothing said): `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":151,"knownAsOf":151,"objectId":"mem_a5f678f0d4b6762e74e81fe8349cf613","served":"search_only","note":"Kept for tovik alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_a5f678f0d4b6762e74e81fe8349cf613"]}
~~~

**tovik's agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":155,"knownAsOf":155,"objectId":"mem_0936882d0083e3b9decb35f690d06ead","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_0936882d0083e3b9decb35f690d06ead"]}
~~~

**tovik's agent, change the project's note that mirel's agent wrote, and say that it is the project's: `eidnara_memory {"action":"revise","objectId":"mem_0e1c558a852ca06f7b87439fb37f29d5","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","forProject":true}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":157,"knownAsOf":157,"objectId":"mem_279f7cd8374389238fb49fc601b2a24f","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_0e1c558a852ca06f7b87439fb37f29d5","mem_279f7cd8374389238fb49fc601b2a24f"]}
~~~

**tovik types `/eidnara-memory-mark list Zarnok`**

~~~text
[notify] ## Eidnara Memory

1 of 6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work with "zarnok".
This session reads as "tovik": 0 of them are kept under that name, 1 for the project.

- mem_b5ea8350f0e23784d033e7702a898759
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_4d1a7ecbe5535ca843e1beab269c29a3
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_279f7cd8374389238fb49fc601b2a24f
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 2.
This session reads as "tovik": 2 of them are kept under that name, 4 for the project.

- mem_0936882d0083e3b9decb35f690d06ead
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06.
- mem_a5f678f0d4b6762e74e81fe8349cf613
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_b5ea8350f0e23784d033e7702a898759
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_4d1a7ecbe5535ca843e1beab269c29a3 category=PROJECT_RULES match=lexical (for this user alone)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a5f678f0d4b6762e74e81fe8349cf613 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0936882d0083e3b9decb35f690d06ead category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_0936882d0083e3b9decb35f690d06ead)**

~~~text
{"action":"get","knownAsOf":190,"memories":[{"objectId":"mem_279f7cd8374389238fb49fc601b2a24f","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":190},{"objectId":"mem_0936882d0083e3b9decb35f690d06ead","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":190},{"objectId":"mem_a5f678f0d4b6762e74e81fe8349cf613","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":190},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":190}],"missingObjectIds":["mem_605dc58b7a0c535fe85953b5a22c04af","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_9b280e5aa7d93c759fb52a4827032795"]}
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
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work
- Memories: 4, 3+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:59 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 164 calls, 656,000 tokens read (328,000 of them from the cache), 3,280 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## D. What the session that names nobody is shown and given

**nobody: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 2.

- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block: User stated: Cut every release from the branch hx11.
- mem_279f7cd8374389238fb49fc601b2a24f
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_0936882d0083e3b9decb35f690d06ead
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
[notify] ## Eidnara Memory

4 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 2.

- mem_b5ea8350f0e23784d033e7702a898759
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**nobody's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**nobody's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0936882d0083e3b9decb35f690d06ead category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 0 hit(s)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**nobody's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_0936882d0083e3b9decb35f690d06ead)**

~~~text
{"action":"get","knownAsOf":223,"memories":[{"objectId":"mem_279f7cd8374389238fb49fc601b2a24f","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":223},{"objectId":"mem_0936882d0083e3b9decb35f690d06ead","category":"PROJECT_RULES","content":"The release notes are written in the file hx06.","labeled":true,"sensitivity":"normal","knownAsOf":223},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":223}],"missingObjectIds":["mem_605dc58b7a0c535fe85953b5a22c04af","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_9b280e5aa7d93c759fb52a4827032795","mem_a5f678f0d4b6762e74e81fe8349cf613"]}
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
{"action":"create","outcome":"applied","commitSeq":225,"knownAsOf":225,"objectId":"mem_8496a728f7a1624dd55908559a21ed26","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_8496a728f7a1624dd55908559a21ed26"]}
~~~

**nobody's agent, remember this for me alone, said outright: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","forProject":false}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":228,"knownAsOf":228,"objectId":"mem_8aad94036d5fbbdda0dcda1e394fe942","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_8aad94036d5fbbdda0dcda1e394fe942"]}
~~~

**nobody's agent, change tovik's note of the project, with nothing said: `eidnara_memory {"action":"revise","objectId":"mem_0936882d0083e3b9decb35f690d06ead","content":"The release notes are written in the file hx06. Changed by the session that names nobody."}`**

~~~text
{"action":"revise","outcome":"applied","commitSeq":232,"knownAsOf":232,"objectId":"mem_38eb734a83dda39f33da0ec809098938","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_0936882d0083e3b9decb35f690d06ead","mem_38eb734a83dda39f33da0ec809098938"]}
~~~


## E. mirel takes her name out of the user file

**mirel with the name out types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: none

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work
- Memories: 6, 5+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:59 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 200 calls, 800,000 tokens read (400,000 of them from the cache), 4,000 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## E. What mirel is shown and given with the name out

**mirel with the name out: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 2.

- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block: User stated: Cut every release from the branch hx11.
- mem_38eb734a83dda39f33da0ec809098938
  not in block (written with the memory tool; a search finds it): The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_8aad94036d5fbbdda0dcda1e394fe942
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
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 2.

- mem_8496a728f7a1624dd55908559a21ed26
  not in block (written with the memory tool; a search finds it): Use two spaces in every YAML file hx07.
- mem_279f7cd8374389238fb49fc601b2a24f
  not in block (written with the memory tool; a search finds it): The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_b5ea8350f0e23784d033e7702a898759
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

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**mirel with the name out's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel with the name out's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_38eb734a83dda39f33da0ec809098938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8496a728f7a1624dd55908559a21ed26 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8aad94036d5fbbdda0dcda1e394fe942 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 0 hit(s)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**mirel with the name out's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_38eb734a83dda39f33da0ec809098938, noteNobody=mem_8496a728f7a1624dd55908559a21ed26, noteNobodyFalse=mem_8aad94036d5fbbdda0dcda1e394fe942)**

~~~text
{"action":"get","knownAsOf":264,"memories":[{"objectId":"mem_38eb734a83dda39f33da0ec809098938","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":264},{"objectId":"mem_8aad94036d5fbbdda0dcda1e394fe942","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":264},{"objectId":"mem_8496a728f7a1624dd55908559a21ed26","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":264},{"objectId":"mem_279f7cd8374389238fb49fc601b2a24f","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":264},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":264}],"missingObjectIds":["mem_605dc58b7a0c535fe85953b5a22c04af","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_9b280e5aa7d93c759fb52a4827032795","mem_a5f678f0d4b6762e74e81fe8349cf613"]}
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
{"action":"create","outcome":"applied","commitSeq":267,"knownAsOf":267,"objectId":"mem_c9a872a6225f8f1a4fdf4d4943c92826","served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_c9a872a6225f8f1a4fdf4d4943c92826"]}
~~~


## F. mirel puts the name back

**mirel types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/pi-e2e-1798696783624-h61wsy/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:00 AM)

### Memory Project
- /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work
- Memories: 10, 8+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 5:59 AM
- Reading of messages for memory, as reported by harnesses, for the whole project: 232 calls, 928,000 tokens read (464,000 of them from the cache), 4,640 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~


## F. What mirel is shown and given with the name back

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_9aea11516b06e597435944c4d96e7a36
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_c9a872a6225f8f1a4fdf4d4943c92826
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
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_38eb734a83dda39f33da0ec809098938
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_8aad94036d5fbbdda0dcda1e394fe942
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_8496a728f7a1624dd55908559a21ed26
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
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 3 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_279f7cd8374389238fb49fc601b2a24f
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_605dc58b7a0c535fe85953b5a22c04af
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Open every report for me in the viewer hx01. Sort my imports by their length hx13.
- mem_b5ea8350f0e23784d033e7702a898759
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
[notify] ## Eidnara Memory

10 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 4 of 4.
This session reads as "mirel": 3 of them are kept under that name, 7 for the project.

- mem_9b280e5aa7d93c759fb52a4827032795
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
(for this user alone) User stated: Show me every diff in the pager hx10.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9aea11516b06e597435944c4d96e7a36 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_9b280e5aa7d93c759fb52a4827032795 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_38eb734a83dda39f33da0ec809098938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8496a728f7a1624dd55908559a21ed26 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8aad94036d5fbbdda0dcda1e394fe942 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c9a872a6225f8f1a4fdf4d4943c92826 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_38eb734a83dda39f33da0ec809098938, noteNobody=mem_8496a728f7a1624dd55908559a21ed26, noteNobodyFalse=mem_8aad94036d5fbbdda0dcda1e394fe942, noteNameOut=mem_c9a872a6225f8f1a4fdf4d4943c92826)**

~~~text
{"action":"get","knownAsOf":302,"memories":[{"objectId":"mem_c9a872a6225f8f1a4fdf4d4943c92826","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":302},{"objectId":"mem_38eb734a83dda39f33da0ec809098938","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":302},{"objectId":"mem_8aad94036d5fbbdda0dcda1e394fe942","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":302},{"objectId":"mem_8496a728f7a1624dd55908559a21ed26","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":302},{"objectId":"mem_279f7cd8374389238fb49fc601b2a24f","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":302},{"objectId":"mem_605dc58b7a0c535fe85953b5a22c04af","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":302},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":302},{"objectId":"mem_9b280e5aa7d93c759fb52a4827032795","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":302}],"missingObjectIds":["mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_a5f678f0d4b6762e74e81fe8349cf613"]}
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

**mirel types `/eidnara-memory-mark show mem_279f7cd8374389238fb49fc601b2a24f`**

~~~text
[notify] ## Eidnara Memory

- mem_279f7cd8374389238fb49fc601b2a24f
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_38eb734a83dda39f33da0ec809098938`**

~~~text
[notify] ## Eidnara Memory

- mem_38eb734a83dda39f33da0ec809098938
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark show mem_c9a872a6225f8f1a4fdf4d4943c92826`**

~~~text
[notify] ## Eidnara Memory

- mem_c9a872a6225f8f1a4fdf4d4943c92826
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

No source is kept: the memory tool or a gateway wrote this memory.

It cannot enter the block: written with the memory tool; a search finds it.
This answer says no time; the harness has it: Pi in the session's file, OpenCode in `opencode export`.
~~~

**mirel types `/eidnara-memory-mark mark_stale mem_605dc58b7a0c535fe85953b5a22c04af`**

~~~text
[entry] ## Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_605dc58b7a0c535fe85953b5a22c04af
To have it back, state the rule again. A rule stored again has a new id.
Receipt #304.
~~~


## F. The same notes through the gateway's tool mode under version 2, before anything is hidden

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_9aea11516b06e597435944c4d96e7a36","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_34ecb437f9d8d9d48bb007ed1dcbc422","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_605dc58b7a0c535fe85953b5a22c04af","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 1 result(s)
    result: {"key":"mem_0e1c558a852ca06f7b87439fb37f29d5","label":"inferred","provenance":{"author":"tovik","scope":"workspace"},"revision":4,"source":"memory"}
    memory_read -> outcome=content summary="The nightly build writes every log below the directory hx02. Changed by the second person." provenance={"author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_b5ea8350f0e23784d033e7702a898759","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_9b280e5aa7d93c759fb52a4827032795","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-14","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 1 result(s)
    result: {"key":"mem_0936882d0083e3b9decb35f690d06ead","label":"inferred","provenance":{"scope":"workspace"},"revision":2,"source":"memory"}
    memory_read -> outcome=content summary="The release notes are written in the file hx06. Changed by the session that names nobody." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx07"} -> 1 result(s)
    result: {"key":"mem_8496a728f7a1624dd55908559a21ed26","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Use two spaces in every YAML file hx07." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_8aad94036d5fbbdda0dcda1e394fe942","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_c9a872a6225f8f1a4fdf4d4943c92826","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 1 result(s)
    result: {"key":"mem_605dc58b7a0c535fe85953b5a22c04af","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-25","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8478,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":6616,"wait_us":9573}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2524,"wait_us":27}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4245,"wait_us":11}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~


## G. tovik looks once more; his agent hides the project's note that mirel's agent wrote; mirel looks


## G. What tovik is shown and given at the end

**tovik: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_4d1a7ecbe5535ca843e1beab269c29a3
  block, yours: User stated: Start every branch name with the prefix hx12.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_c9a872a6225f8f1a4fdf4d4943c92826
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
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_38eb734a83dda39f33da0ec809098938
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_8aad94036d5fbbdda0dcda1e394fe942
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_8496a728f7a1624dd55908559a21ed26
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
[notify] ## Eidnara Memory

9 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 3 of 3.
This session reads as "tovik": 2 of them are kept under that name, 7 for the project.

- mem_279f7cd8374389238fb49fc601b2a24f
  not in block (written with the memory tool; a search finds it), the project's: The nightly build writes every log below the directory hx02. Changed by the second person.
- mem_a5f678f0d4b6762e74e81fe8349cf613
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Keep my scratch files below the directory hx05.
- mem_b5ea8350f0e23784d033e7702a898759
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

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**tovik's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx01" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**tovik's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx02":

[1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  The nightly build writes every log below the directory hx02. Changed by the second person.
~~~

**tovik's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 0 hit(s)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 1 hit(s)
    [1] [memory] score=1.00 id=mem_4d1a7ecbe5535ca843e1beab269c29a3 category=PROJECT_RULES match=lexical (for this user alone)
hx01: 0 hit(s)
hx02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_279f7cd8374389238fb49fc601b2a24f category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx03: 0 hit(s)
hx04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a5f678f0d4b6762e74e81fe8349cf613 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_38eb734a83dda39f33da0ec809098938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8496a728f7a1624dd55908559a21ed26 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8aad94036d5fbbdda0dcda1e394fe942 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c9a872a6225f8f1a4fdf4d4943c92826 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 0 hit(s)
hx14: 0 hit(s)
~~~

**tovik's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_38eb734a83dda39f33da0ec809098938, noteNobody=mem_8496a728f7a1624dd55908559a21ed26, noteNobodyFalse=mem_8aad94036d5fbbdda0dcda1e394fe942, noteNameOut=mem_c9a872a6225f8f1a4fdf4d4943c92826)**

~~~text
{"action":"get","knownAsOf":337,"memories":[{"objectId":"mem_c9a872a6225f8f1a4fdf4d4943c92826","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":337},{"objectId":"mem_38eb734a83dda39f33da0ec809098938","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":337},{"objectId":"mem_8aad94036d5fbbdda0dcda1e394fe942","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":337},{"objectId":"mem_8496a728f7a1624dd55908559a21ed26","category":"PROJECT_RULES","content":"Use two spaces in every YAML file hx07.","labeled":true,"sensitivity":"normal","knownAsOf":337},{"objectId":"mem_279f7cd8374389238fb49fc601b2a24f","category":"PROJECT_RULES","content":"The nightly build writes every log below the directory hx02. Changed by the second person.","labeled":true,"sensitivity":"normal","knownAsOf":337},{"objectId":"mem_a5f678f0d4b6762e74e81fe8349cf613","category":"PROJECT_RULES","content":"Keep my scratch files below the directory hx05.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":337},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":337}],"missingObjectIds":["mem_605dc58b7a0c535fe85953b5a22c04af","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_9b280e5aa7d93c759fb52a4827032795"]}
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

**tovik's agent, hide the project's note, with nothing said: `eidnara_memory {"action":"archive","objectId":"mem_279f7cd8374389238fb49fc601b2a24f"}`**

~~~text
Error: mem_279f7cd8374389238fb49fc601b2a24f is a memory of the whole project, so this change would hold for every session of it; nothing was written. Keep what this user prefers in a memory of its own, with create and without forProject. To change a fact of the project, send the call again with forProject: true.
~~~

**tovik's agent, hide the project's note, and say that it is the project's: `eidnara_memory {"action":"archive","objectId":"mem_279f7cd8374389238fb49fc601b2a24f","forProject":true}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":341,"knownAsOf":341,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_279f7cd8374389238fb49fc601b2a24f"]}
~~~

**tovik types `/eidnara-memory-mark mark_stale mem_c9a872a6225f8f1a4fdf4d4943c92826`**

~~~text
[confirm] Apply mark_stale to mem_c9a872a6225f8f1a4fdf4d4943c92826
The memory, as the list shows it:
- mem_c9a872a6225f8f1a4fdf4d4943c92826
  not in block (written with the memory tool; a search finds it), the project's: Print my timings in milliseconds hx09.

mark_stale on mem_c9a872a6225f8f1a4fdf4d4943c92826 changes how it is marked (active -> stale), and no surface that serves it.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
~~~

**tovik types `/eidnara-memory-mark explicit_reject mem_8496a728f7a1624dd55908559a21ed26`**

~~~text
[confirm] Apply explicit_reject to mem_8496a728f7a1624dd55908559a21ed26
The memory, as the list shows it:
- mem_8496a728f7a1624dd55908559a21ed26
  not in block (written with the memory tool; a search finds it), the project's: Use two spaces in every YAML file hx07.

explicit_reject on mem_8496a728f7a1624dd55908559a21ed26 changes what is served (active -> rejected):
- explicit_search: labeled -> hidden

This cannot be taken back: the memory has no valid approval, so no mark brings it back.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
~~~

**tovik types `/eidnara-memory-mark explicit_reject mem_8496a728f7a1624dd55908559a21ed26 --yes`**

~~~text
[entry] ## Eidnara Memory: Applied

explicit_reject: you do not want it. No list and no search shows it.
Disposition active -> rejected, by explicit_reject on mem_8496a728f7a1624dd55908559a21ed26
The memory's text stays in the store and is hidden from every read.
This cannot be taken back: the memory has no valid approval, so no mark brings it back.
Receipt #344.
This memory is kept for the project and not under the name "tovik": a mark on it holds for every session of this project, whatever name it has.
This mark does not hold the rule back in a session that names a person: captured there again, it is kept under that session's name, and sessions of another name, or of none, stay without it.
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~


## G. What mirel is shown and given behind tovik's archive

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

8 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 3.
This session reads as "mirel": 3 of them are kept under that name, 5 for the project.

- mem_9aea11516b06e597435944c4d96e7a36
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_c9a872a6225f8f1a4fdf4d4943c92826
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
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

8 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 3.
This session reads as "mirel": 3 of them are kept under that name, 5 for the project.

- mem_38eb734a83dda39f33da0ec809098938
  not in block (written with the memory tool; a search finds it), the project's: The release notes are written in the file hx06. Changed by the session that names nobody.
- mem_8aad94036d5fbbdda0dcda1e394fe942
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_605dc58b7a0c535fe85953b5a22c04af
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
[notify] ## Eidnara Memory

8 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 3 of 3.
This session reads as "mirel": 3 of them are kept under that name, 5 for the project.

- mem_b5ea8350f0e23784d033e7702a898759
  not in block (written with the memory tool; a search finds it), the project's: Address me as Captain Zarnok in every answer hx04.
- mem_9b280e5aa7d93c759fb52a4827032795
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
(for this user alone) User stated: Show me every diff in the pager hx10.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx02" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9aea11516b06e597435944c4d96e7a36 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
hx02: 0 hit(s)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    [2] [memory] score=1.00 id=mem_9b280e5aa7d93c759fb52a4827032795 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
hx05: 0 hit(s)
hx06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_38eb734a83dda39f33da0ec809098938 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx07: 0 hit(s)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8aad94036d5fbbdda0dcda1e394fe942 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c9a872a6225f8f1a4fdf4d4943c92826 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_38eb734a83dda39f33da0ec809098938, noteNobody=mem_8496a728f7a1624dd55908559a21ed26, noteNobodyFalse=mem_8aad94036d5fbbdda0dcda1e394fe942, noteNameOut=mem_c9a872a6225f8f1a4fdf4d4943c92826)**

~~~text
{"action":"get","knownAsOf":377,"memories":[{"objectId":"mem_c9a872a6225f8f1a4fdf4d4943c92826","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":377},{"objectId":"mem_38eb734a83dda39f33da0ec809098938","category":"PROJECT_RULES","content":"The release notes are written in the file hx06. Changed by the session that names nobody.","labeled":true,"sensitivity":"normal","knownAsOf":377},{"objectId":"mem_8aad94036d5fbbdda0dcda1e394fe942","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":377},{"objectId":"mem_605dc58b7a0c535fe85953b5a22c04af","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":377},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":377},{"objectId":"mem_9b280e5aa7d93c759fb52a4827032795","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":377}],"missingObjectIds":["mem_279f7cd8374389238fb49fc601b2a24f","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_a5f678f0d4b6762e74e81fe8349cf613","mem_8496a728f7a1624dd55908559a21ed26"]}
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

**mirel types `/eidnara-memory-mark show mem_279f7cd8374389238fb49fc601b2a24f`**

~~~text
[notify] ## Eidnara Memory

No memory of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work has "mem_279f7cd8374389238fb49fc601b2a24f". A rejected memory is not listed, and one that a correction replaced can be missing as well.
~~~

**mirel types `/eidnara-memory-mark list hx02`**

~~~text
[notify] ## Eidnara Memory

No memory of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work has "hx02". A rejected memory is not listed, and one that a correction replaced can be missing as well.
This session reads as "mirel".
~~~


## G. A session that names nobody marks and hides notes of the project's that named people's agents wrote

**nobody types `/eidnara-memory-mark mark_stale mem_b5ea8350f0e23784d033e7702a898759`**

~~~text
[entry] ## Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_b5ea8350f0e23784d033e7702a898759
To have it back, state the rule again. A rule stored again has a new id.
Receipt #379.
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**nobody's agent, hide tovik's note of the project, with nothing said: `eidnara_memory {"action":"archive","objectId":"mem_38eb734a83dda39f33da0ec809098938"}`**

~~~text
{"action":"archive","outcome":"applied","commitSeq":381,"knownAsOf":381,"note":"The memory is hidden from every list, search and read. No action of this tool brings it back. Its text stays stored until the user erases it.","objects":["mem_38eb734a83dda39f33da0ec809098938"]}
~~~


## G. What mirel is shown and given behind the acts of the session that names nobody

**mirel: `/eidnara-memory-mark list`, every page**

~~~text
[notify] ## Eidnara Memory

7 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 1 of 3.
This session reads as "mirel": 3 of them are kept under that name, 4 for the project.

- mem_9aea11516b06e597435944c4d96e7a36
  block, yours: User stated: Show me every diff in the pager hx10.
- mem_34ecb437f9d8d9d48bb007ed1dcbc422
  block, the project's: User stated: Cut every release from the branch hx11.
- mem_c9a872a6225f8f1a4fdf4d4943c92826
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
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:38547, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
[notify] ## Eidnara Memory

7 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 2 of 3.
This session reads as "mirel": 3 of them are kept under that name, 4 for the project.

- mem_8aad94036d5fbbdda0dcda1e394fe942
  not in block (written with the memory tool; a search finds it), the project's: Call me Doctor Quill in every answer hx08.
- mem_605dc58b7a0c535fe85953b5a22c04af
  stale, not in block, yours: Open every report for me in the viewer hx01. Sort my imports by their length hx13.
- mem_b5ea8350f0e23784d033e7702a898759
  stale, not in block, the project's: Address me as Captain Zarnok in every answer hx04.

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
[notify] ## Eidnara Memory

7 memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work, page 3 of 3.
This session reads as "mirel": 3 of them are kept under that name, 4 for the project.

- mem_9b280e5aa7d93c759fb52a4827032795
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
(for this user alone) User stated: Show me every diff in the pager hx10.
~~~

**mirel's model: the last paragraph of the description of `eidnara_memory` (2182 characters in all), and the schema's forProject**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel's agent: `eidnara_search {"query":"hx01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "hx01":

[1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
  Open every report for me in the viewer hx01. Sort my imports by their length hx13.
~~~

**mirel's agent: `eidnara_search {"query":"hx02"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "hx02" in the memories of /data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work.
~~~

**mirel's agent: one search for each mark, the header line of each hit**

~~~text
hx10: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9aea11516b06e597435944c4d96e7a36 category=PROJECT_RULES match=lexical (for this user alone)
hx11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_34ecb437f9d8d9d48bb007ed1dcbc422 category=PROJECT_RULES match=lexical
hx12: 0 hit(s)
hx01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
hx02: 0 hit(s)
hx03: 0 hit(s)
hx04: 2 hit(s)
    [1] [memory] score=1.00 id=mem_9b280e5aa7d93c759fb52a4827032795 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>) (for this user alone)
    [2] [memory] score=1.00 id=mem_b5ea8350f0e23784d033e7702a898759 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds)
hx05: 0 hit(s)
hx06: 0 hit(s)
hx07: 0 hit(s)
hx08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8aad94036d5fbbdda0dcda1e394fe942 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx09: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c9a872a6225f8f1a4fdf4d4943c92826 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
hx13: 1 hit(s)
    [1] [memory] score=1.00 id=mem_605dc58b7a0c535fe85953b5a22c04af category=PROJECT_RULES source=eidnara_memory match=lexical trust=[stale] (marked stale: it no longer holds) (for this user alone)
hx14: 0 hit(s)
~~~

**mirel's agent: `eidnara_memory get` of every note's newest id (noteMine=mem_605dc58b7a0c535fe85953b5a22c04af, noteProject=mem_279f7cd8374389238fb49fc601b2a24f, noteFalse=mem_ae732c7ba749358e4e7c83bf5d64f2a6, noteMine2=mem_9b280e5aa7d93c759fb52a4827032795, noteMine2Shared=mem_b5ea8350f0e23784d033e7702a898759, noteHis=mem_a5f678f0d4b6762e74e81fe8349cf613, noteHisProject=mem_38eb734a83dda39f33da0ec809098938, noteNobody=mem_8496a728f7a1624dd55908559a21ed26, noteNobodyFalse=mem_8aad94036d5fbbdda0dcda1e394fe942, noteNameOut=mem_c9a872a6225f8f1a4fdf4d4943c92826)**

~~~text
{"action":"get","knownAsOf":415,"memories":[{"objectId":"mem_c9a872a6225f8f1a4fdf4d4943c92826","category":"PROJECT_RULES","content":"Print my timings in milliseconds hx09.","labeled":true,"sensitivity":"normal","knownAsOf":415},{"objectId":"mem_8aad94036d5fbbdda0dcda1e394fe942","category":"PROJECT_RULES","content":"Call me Doctor Quill in every answer hx08.","labeled":true,"sensitivity":"normal","knownAsOf":415},{"objectId":"mem_605dc58b7a0c535fe85953b5a22c04af","category":"PROJECT_RULES","content":"Open every report for me in the viewer hx01. Sort my imports by their length hx13.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":415},{"objectId":"mem_b5ea8350f0e23784d033e7702a898759","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"sensitivity":"normal","knownAsOf":415},{"objectId":"mem_9b280e5aa7d93c759fb52a4827032795","category":"PROJECT_RULES","content":"Address me as Captain Zarnok in every answer hx04.","labeled":true,"keptFor":"this user alone","sensitivity":"normal","knownAsOf":415}],"missingObjectIds":["mem_279f7cd8374389238fb49fc601b2a24f","mem_ae732c7ba749358e4e7c83bf5d64f2a6","mem_a5f678f0d4b6762e74e81fe8349cf613","mem_38eb734a83dda39f33da0ec809098938","mem_8496a728f7a1624dd55908559a21ed26"]}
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
| noteHisProject (hx06) | 0 | 0 | 0 | 0 |
| noteNobody (hx07) | 0 | 0 | 0 | 0 |
| noteNobodyFalse (hx08) | 0 | 1 | 1 | 1 |
| noteNameOut (hx09) | 0 | 1 | 1 | 1 |
| noteMine3 (hx13) | 0 | 1 | 1 | 1 |
| noteProject2 (hx14) | 0 | 0 | 0 | 0 |


## I. The same project through the gateway's tool mode, as the README launches it and under version 2

**tool mode, the README's line: version 1, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_34ecb437f9d8d9d48bb007ed1dcbc422","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_b5ea8350f0e23784d033e7702a898759","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_8aad94036d5fbbdda0dcda1e394fe942","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_c9a872a6225f8f1a4fdf4d4943c92826","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-17","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-18","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8392,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1785,"wait_us":9477}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5883,"wait_us":20}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2441,"wait_us":21}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":991,"wait_us":14}
{"event"
~~~

**tool mode, version 1, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_34ecb437f9d8d9d48bb007ed1dcbc422","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_b5ea8350f0e23784d033e7702a898759","label":"outdated","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_8aad94036d5fbbdda0dcda1e394fe942","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_c9a872a6225f8f1a4fdf4d4943c92826","label":"inferred","revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-17","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-18","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8655,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/data","capabilities":[{"operations":["find","read"],"source":"memory"},{"candidates":true,"operations":["find"],"source":"host_records"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1710,"wait_us":9792}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4832,"wait_us":22}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2530,"wait_us":23}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":1071,"wait_us":14}
{"event
~~~

**tool mode, versions 1 and 2, principal mirel**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","existing_project":true}'
memory_find {"query":"hx10"} -> 1 result(s)
    result: {"key":"mem_9aea11516b06e597435944c4d96e7a36","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Show me every diff in the pager hx10." provenance={"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_34ecb437f9d8d9d48bb007ed1dcbc422","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 1 result(s)
    result: {"key":"mem_605dc58b7a0c535fe85953b5a22c04af","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 2 result(s)
    result: {"key":"mem_b5ea8350f0e23784d033e7702a898759","label":"outdated","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
    result: {"key":"mem_9b280e5aa7d93c759fb52a4827032795","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"applies_to":"mirel","author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 0 result(s): {"request_id":"call-14","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-15","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_8aad94036d5fbbdda0dcda1e394fe942","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_c9a872a6225f8f1a4fdf4d4943c92826","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 1 result(s)
    result: {"key":"mem_605dc58b7a0c535fe85953b5a22c04af","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":3,"source":"memory"}
    memory_read -> outcome=content summary="Open every report for me in the viewer hx01. Sort my imports by their length hx13." provenance={"applies_to":"mirel","author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-22","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8580,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5623,"wait_us":9768}
{"event":"answered","request_id":"call-2","outcome":"content","duration_us":2843,"wait_us":24}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4551,"wait_us":16}
{"event":"answered","request_id":"call-4","outcome":"cont
~~~

**tool mode, versions 1 and 2, principal tovik**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_34ecb437f9d8d9d48bb007ed1dcbc422","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 1 result(s)
    result: {"key":"mem_4d1a7ecbe5535ca843e1beab269c29a3","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Start every branch name with the prefix hx12." provenance={"applies_to":"tovik","author":"tovik","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_b5ea8350f0e23784d033e7702a898759","label":"outdated","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 1 result(s)
    result: {"key":"mem_a5f678f0d4b6762e74e81fe8349cf613","label":"inferred","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Keep my scratch files below the directory hx05." provenance={"applies_to":"tovik","author":"tovik","label":"inferred","lineage":"eidnara_memory","scope":"principal","source_kind":"assistant"}
memory_find {"query":"hx06"} -> 0 result(s): {"request_id":"call-13","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-14","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_8aad94036d5fbbdda0dcda1e394fe942","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_c9a872a6225f8f1a4fdf4d4943c92826","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-19","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-20","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8442,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1526,"wait_us":9665}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4770,"wait_us":23}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2625,"wait_us":24}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~

**tool mode, versions 1 and 2, principal "me"**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","existing_project":true}'
memory_find {"query":"hx10"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx11"} -> 1 result(s)
    result: {"key":"mem_34ecb437f9d8d9d48bb007ed1dcbc422","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="User stated: Cut every release from the branch hx11." provenance={"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx12"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx01"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx02"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx03"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx04"} -> 1 result(s)
    result: {"key":"mem_b5ea8350f0e23784d033e7702a898759","label":"outdated","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Address me as Captain Zarnok in every answer hx04." provenance={"author":"mirel","label":"outdated","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx05"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx06"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx07"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx08"} -> 1 result(s)
    result: {"key":"mem_8aad94036d5fbbdda0dcda1e394fe942","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Call me Doctor Quill in every answer hx08." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx09"} -> 1 result(s)
    result: {"key":"mem_c9a872a6225f8f1a4fdf4d4943c92826","label":"inferred","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    memory_read -> outcome=content summary="Print my timings in milliseconds hx09." provenance={"label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"}
memory_find {"query":"hx13"} -> 0 result(s): {"request_id":"call-17","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"hx14"} -> 0 result(s): {"request_id":"call-18","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8206,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"},{"candidates":true,"operations":["find"],"retention":"transient","source":"host_records"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1471,"wait_us":9367}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5112,"wait_us":33}
{"event":"answered","request_id":"call-3","outcome":"content","duration_us":2420,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"comp
~~~


## H. What the store holds, as each of the three reads it (kernel.read, explicit_search, ungated)

**as mirel ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","harness":"pi","session":"01a2cab0-0d52-774a-9573-af2144840b43","principal":"mirel"}), 9 rows**

~~~text
mem_c9a872a6225f8f1a4fdf4d4943c92826 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_8aad94036d5fbbdda0dcda1e394fe942 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_605dc58b7a0c535fe85953b5a22c04af scope=project:…ff494509:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Open every report for me in the viewer hx01. Sort my imports by their length hx13.
mem_b5ea8350f0e23784d033e7702a898759 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_9b280e5aa7d93c759fb52a4827032795 scope=project:…ff494509:principal:…c2c61a14 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_9aea11516b06e597435944c4d96e7a36 scope=project:…ff494509:principal:…c2c61a14 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
stm_9aea11516b06e597435944c4d96e7a36 scope=project:…ff494509:principal:…c2c61a14 source=memory_capture_statement:e1c252ece27e0c6234af002ee0217323 visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Show me every diff in the pager hx10.
mem_34ecb437f9d8d9d48bb007ed1dcbc422 scope=project:…ff494509 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_34ecb437f9d8d9d48bb007ed1dcbc422 scope=project:…ff494509 source=memory_capture_statement:4e9e1e46b1fb7591e75fcb976335e45c visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as tovik ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","harness":"pi","session":"01a2caaf-d76b-73a4-b900-d784e6f402b4","principal":"tovik"}), 8 rows**

~~~text
mem_c9a872a6225f8f1a4fdf4d4943c92826 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_8aad94036d5fbbdda0dcda1e394fe942 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_a5f678f0d4b6762e74e81fe8349cf613 scope=project:…ff494509:principal:…cf79af0d source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Keep my scratch files below the directory hx05.
mem_4d1a7ecbe5535ca843e1beab269c29a3 scope=project:…ff494509:principal:…cf79af0d source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
stm_4d1a7ecbe5535ca843e1beab269c29a3 scope=project:…ff494509:principal:…cf79af0d source=memory_capture_statement:5a9e89534754c4968c6b4eb99979b84f visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Start every branch name with the prefix hx12.
mem_b5ea8350f0e23784d033e7702a898759 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_34ecb437f9d8d9d48bb007ed1dcbc422 scope=project:…ff494509 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_34ecb437f9d8d9d48bb007ed1dcbc422 scope=project:…ff494509 source=memory_capture_statement:4e9e1e46b1fb7591e75fcb976335e45c visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~

**as nobody ({"project_root":"/data/tsw/tmp/opencode-e2e-h405-9hI1Wv/work","harness":"pi","session":"01a2caaf-557b-722f-a66f-9cf64dafb758"}), 5 rows**

~~~text
mem_c9a872a6225f8f1a4fdf4d4943c92826 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Print my timings in milliseconds hx09.
mem_8aad94036d5fbbdda0dcda1e394fe942 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Call me Doctor Quill in every answer hx08.
mem_b5ea8350f0e23784d033e7702a898759 scope=project:…ff494509 source=eidnara_memory visibility="labeled" labeled=true keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    Address me as Captain Zarnok in every answer hx04.
mem_34ecb437f9d8d9d48bb007ed1dcbc422 scope=project:…ff494509 source=memory_capture visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
stm_34ecb437f9d8d9d48bb007ed1dcbc422 scope=project:…ff494509 source=memory_capture_statement:4e9e1e46b1fb7591e75fcb976335e45c visibility="visible" labeled=false keys=[labeled,scope_id,visibility] object_keys=[created_commit_seq,domain_id,invalidated_commit_seq,object_id,object_kind,sensitivity,source_id,source_kind,source_revision,superseded_by]
    User stated: Cut every release from the branch hx11.
~~~


Marks in this whole record, by count: hx10=39 hx11=59 hx12=33 hx01=71 hx02=82 hx03=29 hx04=72 hx05=33 hx06=42 hx07=35 hx08=46 hx09=46 hx13=45 hx14=33
