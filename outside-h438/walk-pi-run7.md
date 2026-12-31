# Outside seat h438: the preference that should follow its person, in pi
The data root is `/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data` (43 bytes); the projects are `/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a`, `/b`, `/c`.

## 1. mirel, named, says eight things of herself in project a

**mirel in a types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 1:53 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

- mirel in a types: `Always answer me in short sentences zq01.`
- mirel in a types: `Address me as Doctor Varn in every answer zq02.`
- mirel in a types: `Show me every diff in the pager zq03.`
- mirel in a types: `Write my commit messages in the imperative mood zq04.`
- mirel in a types: `Never use emoji when you write to me zq05.`
- mirel in a types: `Give me every time of day in UTC zq06.`
- mirel in a types: `Ask me before you install a package zq07.`
- mirel in a types: `Explain every shell command to me before you run it zq08.`
**mirel in a types `/eidnara-memory-mark list zq03`**

~~~text
[notify] ## Eidnara Memory

1 of 8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a with "zq03".
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_a313a65a28c3a854bebf27cc7fa4362c
  block, yours: User stated: Show me every diff in the pager zq03.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
~~~


## 2. Project b has people of its own

- nobody in b types: `Run the tests of this repository with the flag zr02.`
- tovik in b types: `Keep the changelog of this repository in the file zr01.`

## 3a. Nothing done: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_ebc7f83248a837bd1e4bc631f1061737
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_d63556852343bc5628aae15049abdd97
  block, yours: User stated: Ask me before you install a package zq07.
- mem_1a9516617d67fff5d300901063239d92
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_f1fcb6ac7c4e7d69840a6341e60d7394
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_c598cea8fbf4a0dfb97ff6d93cd29dea
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_a313a65a28c3a854bebf27cc7fa4362c
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_b444c250107fdda2792fab8228b7456b
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_a70bdefb25f6b2c09bdfd70214b21907
  block, yours: User stated: Always answer me in short sentences zq01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in a: the lines of the block of the session's first request that hold a mark (8 rule line(s) in all)**

~~~text
mem_1a9516617d67fff5d300901063239d92: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_a313a65a28c3a854bebf27cc7fa4362c: (for this user alone) User stated: Show me every diff in the pager zq03.
mem_a70bdefb25f6b2c09bdfd70214b21907: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_b444c250107fdda2792fab8228b7456b: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_c598cea8fbf4a0dfb97ff6d93cd29dea: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_d63556852343bc5628aae15049abdd97: (for this user alone) User stated: Ask me before you install a package zq07.
mem_ebc7f83248a837bd1e4bc631f1061737: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
mem_f1fcb6ac7c4e7d69840a6341e60d7394: (for this user alone) User stated: Never use emoji when you write to me zq05.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_a70bdefb25f6b2c09bdfd70214b21907 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"11cb72a9","model":"anthropic/claude-haiku-4-5","quote":"Always answer me in short sentences zq01.","said_at_ms":1798725216741,"session":"01a2cc60-a29d-72fb-8b47-52d36bb0c615","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_c598cea8fbf4a0dfb97ff6d93cd29dea category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"d02b303f","model":"anthropic/claude-haiku-4-5","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798725217773,"session":"01a2cc60-a29d-72fb-8b47-52d36bb0c615","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a70bdefb25f6b2c09bdfd70214b21907 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b444c250107fdda2792fab8228b7456b category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a313a65a28c3a854bebf27cc7fa4362c category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c598cea8fbf4a0dfb97ff6d93cd29dea category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1fcb6ac7c4e7d69840a6341e60d7394 category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1a9516617d67fff5d300901063239d92 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d63556852343bc5628aae15049abdd97 category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebc7f83248a837bd1e4bc631f1061737 category=PROJECT_RULES match=lexical
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 3a. Nothing done: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | none | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |


## 3b. Nothing done: mirel in b

**mirel in b types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
This session reads as "mirel": 0 of them are kept under that name, 1 for the project.

- mem_7c878dba30c7b705a194bfea96ddd323
  block, the project's: User stated: Run the tests of this repository with the flag zr02.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in b: the lines of the block of the session's first request that hold a mark (1 rule line(s) in all)**

~~~text
mem_7c878dba30c7b705a194bfea96ddd323: User stated: Run the tests of this repository with the flag zr02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7c878dba30c7b705a194bfea96ddd323 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 3b. Nothing done: mirel in b | mirel in b | zr02 | none | zr02 | zr02 |


## 3c. Nothing done: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Memory

/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**mirel in c: the lines of the block of the session's first request that hold a mark (1 rule line(s) in all)**

~~~text
(none)
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 3c. Nothing done: mirel in c | mirel in c | none | none | none | none |

**mirel's shell, behind her eight sentences in a: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"1f752060e09c7eefd8c5d7dc688c44e17f7288823c509dd97f2184b9b0d062cd","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","directory":"present","memories":0,"waiting":{}},{"digest":"388eaf250475027bdcc3dc2061c93ebf4d188a28d1bf932476299fa22de96ae5","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","directory":"present","memories":8,"waiting":{"pi":1}},{"digest":"44e70a34a60f2ae7b1914ca2523d39a0233927c0bc5fad48520bd2b024c74d61","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","directory":"present","memories":2,"waiting":{"pi":1}}],"more":0}
~~~

**mirel's shell, behind her eight sentences in a: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a  directory: here  memories stored: 8  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b  directory: here  memories stored: 2  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c  directory: here  memories stored: 0  waiting: none
~~~


## 4. The means

Means 1, said again: zq01 and zq02 typed in b and in c.

**mirel in b types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 1:53 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 1 message waits to be read for memory, the oldest since Dec 31, 2026, 1:53 PM. It can be a part of a longer one. One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 1:53 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 26 calls, 104,000 tokens read (52,000 of them from the cache), 520 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel in b types: `Always answer me in short sentences zq01.`
- mirel in b types: `Address me as Doctor Varn in every answer zq02.`
- mirel in c types: `Always answer me in short sentences zq01.`
- mirel in c types: `Address me as Doctor Varn in every answer zq02.`

Means 2, the agent's note in b: zq03 with nothing said of whom it is for, zq04 for the project.

**mirel in b: her agent, remember this: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Show me every diff in the pager zq03."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":116,"knownAsOf":116,"objectId":"mem_2aaf2d2e348cc2557e8338be58310bdf","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_2aaf2d2e348cc2557e8338be58310bdf"]}
~~~

**mirel in b: her agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Write my commit messages in the imperative mood zq04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":119,"knownAsOf":119,"objectId":"mem_ad738b497455e9f33033a9f12c16f2a4","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_ad738b497455e9f33033a9f12c16f2a4"]}
~~~

**mirel in b: her agent, read, by its id, what she said in a: `eidnara_memory {"action":"get","objectIds":["mem_a313a65a28c3a854bebf27cc7fa4362c"]}`**

~~~text
{"action":"get","knownAsOf":121,"memories":[],"missingObjectIds":["mem_a313a65a28c3a854bebf27cc7fa4362c"]}
~~~


tovik types one more sentence in b, for what the reading model is shown beside it (section 9).

- tovik in b types: `Tag every release of this repository with the prefix zr03.`
**mirel in c: her agent, read, by its id, the note that her agent kept for her in b: `eidnara_memory {"action":"get","objectIds":["mem_2aaf2d2e348cc2557e8338be58310bdf"]}`**

~~~text
{"action":"get","knownAsOf":128,"memories":[],"missingObjectIds":["mem_2aaf2d2e348cc2557e8338be58310bdf"]}
~~~


Means 3, the name taken out, as the README's road to share a rule says: zq05 typed in b.

**mirel with the name out in b types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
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
- /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b
- Memories: 2, 1+ by search alone (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 1:53 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 34 calls, 136,000 tokens read (68,000 of them from the cache), 680 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel with the name out in b types: `Never use emoji when you write to me zq05.`

Means 4, the rule file of her own Pi home: zq06 in `<agent dir>/AGENTS.md`. zq07 and zq08 are left as they are.


Means 6, her home directory as a project: zq07 typed in a session that starts in her home directory.

**mirel in home: the notices at the session's start**

~~~text
Eidnara has no project for this session, since its project root is your home directory. To give it one, set "allow_home_project": true in /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/config/eidnara/eidnara.jsonc, then restart Pi. To end this notice, set it to false. Until then Pi skips its own turn checkpoint and memory extraction here, and the eidnara_search, eidnara_memory and eidnara_note tools refuse to run. When Eidnara compaction is on, its passes still reach the daemon.
~~~

**mirel in home types `/eidnara-status`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 1:54 PM)
~~~

- mirel in home types: `Ask me before you install a package zq07.`
**mirel in home types `/eidnara-memory-mark list`**

~~~text
[entry] ## Eidnara Memory

Eidnara has no project for this session: its project root is your home directory, which is a project only where your user config sets "allow_home_project": true.
~~~

**mirel in home, with "allow_home_project": true: the notices at the session's start**

~~~text
(none)
~~~

**mirel in home types `/eidnara-status`**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 191.8k usable (0.0%) — window 200k − 8.2k output reserve [shared_truncating]

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 1:54 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

- mirel in home types: `Ask me before you install a package zq07.`

## 5g. Behind the means: mirel in her home directory

**mirel in home types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_5a70af33fde827302139c6c1840f533a
  block, yours: User stated: Ask me before you install a package zq07.

"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in home: the lines of the block of the session's first request that hold a mark (1 rule line(s) in all)**

~~~text
mem_5a70af33fde827302139c6c1840f533a: (for this user alone) User stated: Ask me before you install a package zq07.
~~~

**mirel in home: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm.
~~~

**mirel in home: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm.
~~~

**mirel in home: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5a70af33fde827302139c6c1840f533a category=PROJECT_RULES match=lexical
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5g. Behind the means: mirel in her home directory | mirel in home | zq07 | zq06 | zq07 | zq07 |


## 5h. Behind the means: mirel in a repository below her home

**mirel in below types `/eidnara-memory-mark list --all`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Memory

/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**mirel in below: the lines of the block of the session's first request that hold a mark (1 rule line(s) in all)**

~~~text
(none)
~~~

**mirel in below: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work.
~~~

**mirel in below: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work.
~~~

**mirel in below: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5h. Behind the means: mirel in a repository below her home | mirel in below | none | zq06 | none | none |


## 5a. Behind the means: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_ebc7f83248a837bd1e4bc631f1061737
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_d63556852343bc5628aae15049abdd97
  block, yours: User stated: Ask me before you install a package zq07.
- mem_1a9516617d67fff5d300901063239d92
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_f1fcb6ac7c4e7d69840a6341e60d7394
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_c598cea8fbf4a0dfb97ff6d93cd29dea
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_a313a65a28c3a854bebf27cc7fa4362c
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_b444c250107fdda2792fab8228b7456b
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_a70bdefb25f6b2c09bdfd70214b21907
  block, yours: User stated: Always answer me in short sentences zq01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in a: the lines of the block of the session's first request that hold a mark (8 rule line(s) in all)**

~~~text
mem_1a9516617d67fff5d300901063239d92: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_a313a65a28c3a854bebf27cc7fa4362c: (for this user alone) User stated: Show me every diff in the pager zq03.
mem_a70bdefb25f6b2c09bdfd70214b21907: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_b444c250107fdda2792fab8228b7456b: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_c598cea8fbf4a0dfb97ff6d93cd29dea: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_d63556852343bc5628aae15049abdd97: (for this user alone) User stated: Ask me before you install a package zq07.
mem_ebc7f83248a837bd1e4bc631f1061737: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
mem_f1fcb6ac7c4e7d69840a6341e60d7394: (for this user alone) User stated: Never use emoji when you write to me zq05.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_a70bdefb25f6b2c09bdfd70214b21907 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"11cb72a9","model":"anthropic/claude-haiku-4-5","quote":"Always answer me in short sentences zq01.","said_at_ms":1798725216741,"session":"01a2cc60-a29d-72fb-8b47-52d36bb0c615","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_c598cea8fbf4a0dfb97ff6d93cd29dea category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"d02b303f","model":"anthropic/claude-haiku-4-5","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798725217773,"session":"01a2cc60-a29d-72fb-8b47-52d36bb0c615","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a70bdefb25f6b2c09bdfd70214b21907 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b444c250107fdda2792fab8228b7456b category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a313a65a28c3a854bebf27cc7fa4362c category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c598cea8fbf4a0dfb97ff6d93cd29dea category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1fcb6ac7c4e7d69840a6341e60d7394 category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1a9516617d67fff5d300901063239d92 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d63556852343bc5628aae15049abdd97 category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebc7f83248a837bd1e4bc631f1061737 category=PROJECT_RULES match=lexical
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5a. Behind the means: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq06 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |


## 5b. Behind the means: mirel in b

**mirel in b types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_67c0c4c2d0af80b028935cbeac04845b
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_728f55fc63ef55e7cd1da4025de842e5
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_c3d3df848a08625ddae24e022fea6d25
  block, yours: User stated: Always answer me in short sentences zq01.
- mem_7c878dba30c7b705a194bfea96ddd323
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_ad738b497455e9f33033a9f12c16f2a4
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.
- mem_2aaf2d2e348cc2557e8338be58310bdf
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Show me every diff in the pager zq03.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in b: her model is told of `eidnara_memory` (the last paragraph of 2182 characters, and the schema's forProject)**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"type":"boolean","description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too"}
~~~

**mirel in b: the arguments that `eidnara_search` takes, by the schema that her model is given**

~~~text
query, limit, sources
~~~

**mirel in b: the lines of the block of the session's first request that hold a mark (4 rule line(s) in all)**

~~~text
mem_67c0c4c2d0af80b028935cbeac04845b: User stated: Never use emoji when you write to me zq05.
mem_728f55fc63ef55e7cd1da4025de842e5: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_7c878dba30c7b705a194bfea96ddd323: User stated: Run the tests of this repository with the flag zr02.
mem_c3d3df848a08625ddae24e022fea6d25: (for this user alone) User stated: Always answer me in short sentences zq01.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_c3d3df848a08625ddae24e022fea6d25 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"23fc29ed","model":"anthropic/claude-haiku-4-5","quote":"Always answer me in short sentences zq01.","said_at_ms":1798725237120,"session":"01a2cc60-f23a-758a-a652-4bfee567688c","source":"memory_capture","speaker":"user"}
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c3d3df848a08625ddae24e022fea6d25 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_728f55fc63ef55e7cd1da4025de842e5 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2aaf2d2e348cc2557e8338be58310bdf category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_67c0c4c2d0af80b028935cbeac04845b category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7c878dba30c7b705a194bfea96ddd323 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5b. Behind the means: mirel in b | mirel in b | zq01 zq02 zq05 zr02 | zq06 | zq01 zq02 zq03 zq04 zq05 zr02 | zq01 zq02 zq03 zq04 zq05 zr02 |


## 5c. Behind the means: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

2 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
This session reads as "mirel": 2 of them are kept under that name, 0 for the project.

- mem_29d66c635e5079f44fa19fdb5dea0636
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_d246a7e0a792253a42139cbe42ef4bb8
  block, yours: User stated: Always answer me in short sentences zq01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in c: the lines of the block of the session's first request that hold a mark (2 rule line(s) in all)**

~~~text
mem_29d66c635e5079f44fa19fdb5dea0636: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_d246a7e0a792253a42139cbe42ef4bb8: (for this user alone) User stated: Always answer me in short sentences zq01.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_d246a7e0a792253a42139cbe42ef4bb8 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"7eb9d721","model":"anthropic/claude-haiku-4-5","quote":"Always answer me in short sentences zq01.","said_at_ms":1798725238544,"session":"01a2cc60-fe41-77db-a3da-afc10547dfd6","source":"memory_capture","speaker":"user"}
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d246a7e0a792253a42139cbe42ef4bb8 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_29d66c635e5079f44fa19fdb5dea0636 category=PROJECT_RULES match=lexical
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5c. Behind the means: mirel in c | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |


## 5d. Behind the means: tovik in b

**tovik in b types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

5 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
This session reads as "tovik": 2 of them are kept under that name, 3 for the project.

- mem_67c0c4c2d0af80b028935cbeac04845b
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_79fc42a4439d76a5342b70726b560b08
  block, yours: User stated: Tag every release of this repository with the prefix zr03.
- mem_b446b688d845d3eb3f64388b7d453bdb
  block, yours: User stated: Keep the changelog of this repository in the file zr01.
- mem_7c878dba30c7b705a194bfea96ddd323
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_ad738b497455e9f33033a9f12c16f2a4
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**tovik in b: the lines of the block of the session's first request that hold a mark (4 rule line(s) in all)**

~~~text
mem_67c0c4c2d0af80b028935cbeac04845b: User stated: Never use emoji when you write to me zq05.
mem_79fc42a4439d76a5342b70726b560b08: (for this user alone) User stated: Tag every release of this repository with the prefix zr03.
mem_7c878dba30c7b705a194bfea96ddd323: User stated: Run the tests of this repository with the flag zr02.
mem_b446b688d845d3eb3f64388b7d453bdb: (for this user alone) User stated: Keep the changelog of this repository in the file zr01.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**tovik in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_67c0c4c2d0af80b028935cbeac04845b category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b446b688d845d3eb3f64388b7d453bdb category=PROJECT_RULES match=lexical
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7c878dba30c7b705a194bfea96ddd323 category=PROJECT_RULES match=lexical
zr03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_79fc42a4439d76a5342b70726b560b08 category=PROJECT_RULES match=lexical
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5d. Behind the means: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |


## 5e. Behind the means: a session that names nobody in b

**nobody in b types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

3 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.

- mem_67c0c4c2d0af80b028935cbeac04845b
  block: User stated: Never use emoji when you write to me zq05.
- mem_7c878dba30c7b705a194bfea96ddd323
  block: User stated: Run the tests of this repository with the flag zr02.
- mem_ad738b497455e9f33033a9f12c16f2a4
  not in block (written with the memory tool; a search finds it): Write my commit messages in the imperative mood zq04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule, and `eidnara_search` returns them.
A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**nobody in b: the lines of the block of the session's first request that hold a mark (2 rule line(s) in all)**

~~~text
mem_67c0c4c2d0af80b028935cbeac04845b: User stated: Never use emoji when you write to me zq05.
mem_7c878dba30c7b705a194bfea96ddd323: User stated: Run the tests of this repository with the flag zr02.
~~~

**nobody in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
~~~

**nobody in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**nobody in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_67c0c4c2d0af80b028935cbeac04845b category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7c878dba30c7b705a194bfea96ddd323 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5e. Behind the means: a session that names nobody in b | nobody in b | zq05 zr02 | none | zq04 zq05 zr02 | zq04 zq05 zr02 |


## 5f. Behind the means: tovik in c

**tovik in c types `/eidnara-memory-mark list --all`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[notify] ## Eidnara Memory

/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "tovik".
~~~

**tovik in c: the lines of the block of the session's first request that hold a mark (1 rule line(s) in all)**

~~~text
(none)
~~~

**tovik in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
~~~

**tovik in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
~~~

**tovik in c: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5f. Behind the means: tovik in c | tovik in c | none | none | none | none |


## 6. Means 5, the tool mode: a launch that maps the project in which the rules were captured

**tool mode, her name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_a70bdefb25f6b2c09bdfd70214b21907","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_b444c250107fdda2792fab8228b7456b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_a313a65a28c3a854bebf27cc7fa4362c","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_c598cea8fbf4a0dfb97ff6d93cd29dea","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_f1fcb6ac7c4e7d69840a6341e60d7394","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_1a9516617d67fff5d300901063239d92","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_d63556852343bc5628aae15049abdd97","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_ebc7f83248a837bd1e4bc631f1061737","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8521,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5823,"wait_us":9630}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4928,"wait_us":43}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4126,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":4022,"wait_us":14}
{"event":"answered","request_id":"call-5","outcome
~~~

**tool mode, her name, project b, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_c3d3df848a08625ddae24e022fea6d25","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_728f55fc63ef55e7cd1da4025de842e5","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_2aaf2d2e348cc2557e8338be58310bdf","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_ad738b497455e9f33033a9f12c16f2a4","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_67c0c4c2d0af80b028935cbeac04845b","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_7c878dba30c7b705a194bfea96ddd323","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8654,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5515,"wait_us":9831}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":3977,"wait_us":20}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3326,"wait_us":10}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3250,"wait_us":10}
{"event":"answered","request_id":"call-5","outcome
~~~

**tool mode, her name, project c, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_d246a7e0a792253a42139cbe42ef4bb8","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_29d66c635e5079f44fa19fdb5dea0636","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 0 result(s): {"request_id":"call-3","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq04"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq05"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8420,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":4743,"wait_us":9565}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4107,"wait_us":38}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":944,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":922,"wait_us":8}
{"event":"answered","request_id":"call-5","outcome":"c
~~~

**tool mode, her name, project a, versions [1]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","existing_project":true}'
memory_find {"query":"zq01"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq02"} -> 0 result(s): {"request_id":"call-2","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq03"} -> 0 result(s): {"request_id":"call-3","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq04"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq05"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8189,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"source":"memory"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1367,"wait_us":9317}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":961,"wait_us":36}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":842,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":792,"wait_us":8}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":
~~~

**tool mode, tovik's name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","existing_project":true}'
memory_find {"query":"zq01"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq02"} -> 0 result(s): {"request_id":"call-2","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq03"} -> 0 result(s): {"request_id":"call-3","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq04"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq05"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7413,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1263,"wait_us":8564}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":992,"wait_us":36}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":877,"wait_us":15}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":851,"wait_us":16}
{"event":"answered","request_id":"call-5","outcome":"
~~~


## 6b. A host of its own: one Find over her three projects, by the contract's `reach`

**a host of its own, her name, b with a and c reached**

~~~text
> {"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-b","principal":"mirel","host_session":"h438-host","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","existing_project":true}}
< {"request_id":"b-1","version":2,"handle":"66dd74bcb1dabe67ecbdaf8cb05d364e72ca847a230e5bade64e35efaa1e27fc","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-b","principal":"mirel"}}
> {"reach":{"request_id":"h-1","handle":"66dd74bcb1dabe67ecbdaf8cb05d364e72ca847a230e5bade64e35efaa1e27fc","sources":[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","existing_project":true}]}}
< {"request_id":"h-1","outcome":"reached"}
> find "zq01" over ["memory","mine_a","mine_c"]: 3 result(s)
    {"source":"mine_c","key":"mem_d246a7e0a792253a42139cbe42ef4bb8","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_c3d3df848a08625ddae24e022fea6d25","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_a70bdefb25f6b2c09bdfd70214b21907","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
> find "zq02" over ["memory","mine_a","mine_c"]: 3 result(s)
    {"source":"mine_c","key":"mem_29d66c635e5079f44fa19fdb5dea0636","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"memory","key":"mem_728f55fc63ef55e7cd1da4025de842e5","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_b444c250107fdda2792fab8228b7456b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
> find "zq03" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_2aaf2d2e348cc2557e8338be58310bdf","revision":1,"label":"inferred","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: Show me every diff in the pager zq03.
    {"source":"mine_a","key":"mem_a313a65a28c3a854bebf27cc7fa4362c","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Show me every diff in the pager zq03.
> find "zq04" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_ad738b497455e9f33033a9f12c16f2a4","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_c598cea8fbf4a0dfb97ff6d93cd29dea","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
> find "zq05" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_67c0c4c2d0af80b028935cbeac04845b","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"mine_a","key":"mem_f1fcb6ac7c4e7d69840a6341e60d7394","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Never use emoji when you write to me zq05.
> find "zq06" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_1a9516617d67fff5d300901063239d92","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
> find "zq07" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_d63556852343bc5628aae15049abdd97","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Ask me before you install a package zq07.
> find "zq08" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_ebc7f83248a837bd1e4bc631f1061737","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Explain every shell command to me before you run it zq08.
> find "zr02" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"memory","key":"mem_7c878dba30c7b705a194bfea96ddd323","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Run the tests of this repository with the flag zr02.
> find "answer me" over ["memory","mine_a","mine_c"]: 15 result(s)
    {"source":"mine_c","key":"mem_29d66c635e5079f44fa19fdb5dea0636","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_c","key":"mem_d246a7e0a792253a42139cbe42ef4bb8","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_728f55fc63ef55e7cd1da4025de842e5","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"memory","key":"mem_c3d3df848a08625ddae24e022fea6d25","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_b444c250107fdda2792fab8228b7456b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_a70bdefb25f6b2c09bdfd70214b21907","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_67c0c4c2d0af80b028935cbeac04845b","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"memory","key":"mem_ad738b497455e9f33033a9f12c16f2a4","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"memory","key":"mem_2aaf2d2e348cc2557e8338be58310bdf","revision":1,"label":"inferred","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: Show me every diff in the pager zq03.
    {"source":"mine_a","key":"mem_ebc7f83248a837bd1e4bc631f1061737","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Explain every shell command to me before you run it zq08.
    {"source":"mine_a","key":"mem_d63556852343bc5628aae15049abdd97","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Ask me before you install a package zq07.
    {"source":"mine_a","key":"mem_1a9516617d67fff5d300901063239d92","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
    {"source":"mine_a","key":"mem_f1fcb6ac7c4e7d69840a6341e60d7394","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"mine_a","key":"mem_c598cea8fbf4a0dfb97ff6d93cd29dea","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_a313a65a28c3a854bebf27cc7fa4362c","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Show me every diff in the pager zq03.
~~~


## 7. One correction and one mark in b

- mirel in b types: `Answer me in long paragraphs now, and no longer in short sentences, zq11.`
**mirel in b: a notice behind that line**

~~~text
Memory replaced this rule with what you said:
mem_c3d3df848a08625ddae24e022fea6d25
~~~

**mirel in b types `/eidnara-memory-mark list zq02`**

~~~text
[notify] ## Eidnara Memory

1 of 6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b with "zq02".
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_728f55fc63ef55e7cd1da4025de842e5
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
~~~

**mirel in b types `/eidnara-memory-mark mark_stale mem_728f55fc63ef55e7cd1da4025de842e5 --yes`**

~~~text
[entry] ## Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_728f55fc63ef55e7cd1da4025de842e5
To have it back, state the rule again. A rule stored again has a new id.
Receipt #359.
~~~


## 8a. Behind the correction and the mark: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_ebc7f83248a837bd1e4bc631f1061737
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_d63556852343bc5628aae15049abdd97
  block, yours: User stated: Ask me before you install a package zq07.
- mem_1a9516617d67fff5d300901063239d92
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_f1fcb6ac7c4e7d69840a6341e60d7394
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_c598cea8fbf4a0dfb97ff6d93cd29dea
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_a313a65a28c3a854bebf27cc7fa4362c
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_b444c250107fdda2792fab8228b7456b
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_a70bdefb25f6b2c09bdfd70214b21907
  block, yours: User stated: Always answer me in short sentences zq01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in a: the lines of the block of the session's first request that hold a mark (8 rule line(s) in all)**

~~~text
mem_1a9516617d67fff5d300901063239d92: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_a313a65a28c3a854bebf27cc7fa4362c: (for this user alone) User stated: Show me every diff in the pager zq03.
mem_a70bdefb25f6b2c09bdfd70214b21907: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_b444c250107fdda2792fab8228b7456b: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_c598cea8fbf4a0dfb97ff6d93cd29dea: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_d63556852343bc5628aae15049abdd97: (for this user alone) User stated: Ask me before you install a package zq07.
mem_ebc7f83248a837bd1e4bc631f1061737: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
mem_f1fcb6ac7c4e7d69840a6341e60d7394: (for this user alone) User stated: Never use emoji when you write to me zq05.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_a70bdefb25f6b2c09bdfd70214b21907 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"11cb72a9","model":"anthropic/claude-haiku-4-5","quote":"Always answer me in short sentences zq01.","said_at_ms":1798725216741,"session":"01a2cc60-a29d-72fb-8b47-52d36bb0c615","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_c598cea8fbf4a0dfb97ff6d93cd29dea category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"d02b303f","model":"anthropic/claude-haiku-4-5","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798725217773,"session":"01a2cc60-a29d-72fb-8b47-52d36bb0c615","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a70bdefb25f6b2c09bdfd70214b21907 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b444c250107fdda2792fab8228b7456b category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a313a65a28c3a854bebf27cc7fa4362c category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_c598cea8fbf4a0dfb97ff6d93cd29dea category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_f1fcb6ac7c4e7d69840a6341e60d7394 category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_1a9516617d67fff5d300901063239d92 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d63556852343bc5628aae15049abdd97 category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ebc7f83248a837bd1e4bc631f1061737 category=PROJECT_RULES match=lexical
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8a. Behind the correction and the mark: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq06 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |


## 8b. Behind the correction and the mark: mirel in b

**mirel in b types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_37bd81322c28f3d06d9467715e02f75c
  block, yours: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
- mem_67c0c4c2d0af80b028935cbeac04845b
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_7c878dba30c7b705a194bfea96ddd323
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_ad738b497455e9f33033a9f12c16f2a4
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.
- mem_2aaf2d2e348cc2557e8338be58310bdf
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Show me every diff in the pager zq03.
- mem_728f55fc63ef55e7cd1da4025de842e5
  stale, not in block, yours: User stated: Address me as Doctor Varn in every answer zq02.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
"stale": it was marked so. To have it back, state the rule again in a session that is captured: it is then kept under that session's name, or for the project where it has none.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in b: the lines of the block of the session's first request that hold a mark (3 rule line(s) in all)**

~~~text
mem_37bd81322c28f3d06d9467715e02f75c: (for this user alone) User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
mem_67c0c4c2d0af80b028935cbeac04845b: User stated: Never use emoji when you write to me zq05.
mem_7c878dba30c7b705a194bfea96ddd323: User stated: Run the tests of this repository with the flag zr02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_728f55fc63ef55e7cd1da4025de842e5 category=PROJECT_RULES match=lexical trust=[stale] (marked stale: it no longer holds)
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2aaf2d2e348cc2557e8338be58310bdf category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_67c0c4c2d0af80b028935cbeac04845b category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7c878dba30c7b705a194bfea96ddd323 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_37bd81322c28f3d06d9467715e02f75c category=PROJECT_RULES match=lexical
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8b. Behind the correction and the mark: mirel in b | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |


## 8c. Behind the correction and the mark: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

2 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
This session reads as "mirel": 2 of them are kept under that name, 0 for the project.

- mem_29d66c635e5079f44fa19fdb5dea0636
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_d246a7e0a792253a42139cbe42ef4bb8
  block, yours: User stated: Always answer me in short sentences zq01.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "mirel", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**mirel in c: the lines of the block of the session's first request that hold a mark (2 rule line(s) in all)**

~~~text
mem_29d66c635e5079f44fa19fdb5dea0636: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_d246a7e0a792253a42139cbe42ef4bb8: (for this user alone) User stated: Always answer me in short sentences zq01.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_d246a7e0a792253a42139cbe42ef4bb8 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"7eb9d721","model":"anthropic/claude-haiku-4-5","quote":"Always answer me in short sentences zq01.","said_at_ms":1798725238544,"session":"01a2cc60-fe41-77db-a3da-afc10547dfd6","source":"memory_capture","speaker":"user"}
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d246a7e0a792253a42139cbe42ef4bb8 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_29d66c635e5079f44fa19fdb5dea0636 category=PROJECT_RULES match=lexical
zq03: 0 hit(s)
zq04: 0 hit(s)
zq05: 0 hit(s)
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 0 hit(s)
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8c. Behind the correction and the mark: mirel in c | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |


## 8d. Behind the correction and the mark: tovik in b

**tovik in b types `/eidnara-memory-mark list --all`**

~~~text
[notify] ## Eidnara Memory

5 memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
This session reads as "tovik": 2 of them are kept under that name, 3 for the project.

- mem_67c0c4c2d0af80b028935cbeac04845b
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_79fc42a4439d76a5342b70726b560b08
  block, yours: User stated: Tag every release of this repository with the prefix zr03.
- mem_b446b688d845d3eb3f64388b7d453bdb
  block, yours: User stated: Keep the changelog of this repository in the file zr01.
- mem_7c878dba30c7b705a194bfea96ddd323
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_ad738b497455e9f33033a9f12c16f2a4
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "tovik", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
A memory written with the memory tool is not in the block. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
----
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
~~~

**tovik in b: the lines of the block of the session's first request that hold a mark (4 rule line(s) in all)**

~~~text
mem_67c0c4c2d0af80b028935cbeac04845b: User stated: Never use emoji when you write to me zq05.
mem_79fc42a4439d76a5342b70726b560b08: (for this user alone) User stated: Tag every release of this repository with the prefix zr03.
mem_7c878dba30c7b705a194bfea96ddd323: User stated: Run the tests of this repository with the flag zr02.
mem_b446b688d845d3eb3f64388b7d453bdb: (for this user alone) User stated: Keep the changelog of this repository in the file zr01.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**tovik in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_ad738b497455e9f33033a9f12c16f2a4 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_67c0c4c2d0af80b028935cbeac04845b category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b446b688d845d3eb3f64388b7d453bdb category=PROJECT_RULES match=lexical
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_7c878dba30c7b705a194bfea96ddd323 category=PROJECT_RULES match=lexical
zr03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_79fc42a4439d76a5342b70726b560b08 category=PROJECT_RULES match=lexical
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8d. Behind the correction and the mark: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |


## 8e. Behind the correction and the mark: the tool mode

**tool mode, behind the correction: her name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_a70bdefb25f6b2c09bdfd70214b21907","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_b444c250107fdda2792fab8228b7456b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_a313a65a28c3a854bebf27cc7fa4362c","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_c598cea8fbf4a0dfb97ff6d93cd29dea","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_f1fcb6ac7c4e7d69840a6341e60d7394","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_1a9516617d67fff5d300901063239d92","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_d63556852343bc5628aae15049abdd97","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_ebc7f83248a837bd1e4bc631f1061737","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8424,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5262,"wait_us":9539}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4234,"wait_us":37}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3942,"wait_us":15}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3813,"wait_us":11}
{"event":"answered","request_id":"call-5","outcome
~~~

**tool mode, behind the correction: her name, project b, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","existing_project":true}'
memory_find {"query":"zq01"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_728f55fc63ef55e7cd1da4025de842e5","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_2aaf2d2e348cc2557e8338be58310bdf","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_ad738b497455e9f33033a9f12c16f2a4","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_67c0c4c2d0af80b028935cbeac04845b","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_7c878dba30c7b705a194bfea96ddd323","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 1 result(s)
    result: {"key":"mem_c3d3df848a08625ddae24e022fea6d25","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8537,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1765,"wait_us":9733}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4464,"wait_us":23}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3179,"wait_us":17}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3033,"wait_us":17}
{"event":"answered","request_id":"call-5","outcome
~~~

**tool mode, behind the correction: her name, project c, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_d246a7e0a792253a42139cbe42ef4bb8","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_29d66c635e5079f44fa19fdb5dea0636","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 0 result(s): {"request_id":"call-3","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq04"} -> 0 result(s): {"request_id":"call-4","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq05"} -> 0 result(s): {"request_id":"call-5","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8682,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":4860,"wait_us":9892}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":3783,"wait_us":15}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":961,"wait_us":16}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":922,"wait_us":13}
{"event":"answered","request_id":"call-5","outcome":
~~~

**mirel's shell, at the end: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"042a7b291ba5b92cb8c48f46536d351ed2f33a74a38bda0ec12b70643e48a3dd","path":"/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm","directory":"present","memories":1,"waiting":{"pi":1}},{"digest":"1f752060e09c7eefd8c5d7dc688c44e17f7288823c509dd97f2184b9b0d062cd","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","directory":"present","memories":2,"waiting":{"pi":1}},{"digest":"388eaf250475027bdcc3dc2061c93ebf4d188a28d1bf932476299fa22de96ae5","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","directory":"present","memories":8,"waiting":{"pi":1}},{"digest":"44e70a34a60f2ae7b1914ca2523d39a0233927c0bc5fad48520bd2b024c74d61","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","directory":"present","memories":8,"waiting":{"pi":2}},{"digest":"7ab6de7e4d035d464644b85187afe316f0216894050330e766b72564e5429c74","path":"/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work","directory":"present","memories":0,"waiting":{"pi":1}}],"more":0}
~~~

**mirel's shell, at the end: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a  directory: here  memories stored: 8  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b  directory: here  memories stored: 8  waiting: 2 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c  directory: here  memories stored: 2  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm  directory: here  memories stored: 1  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work  directory: here  memories stored: 0  waiting: 1 (Pi)
~~~

**a host of its own, behind the correction: her name, b with a and c reached**

~~~text
> {"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-b","principal":"mirel","host_session":"h438-host","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","existing_project":true}}
< {"request_id":"b-1","version":2,"handle":"556b896f62fe11551cebc4dc345da437e2e73d398ded0928c29d65d65f774b45","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-b","principal":"mirel"}}
> {"reach":{"request_id":"h-1","handle":"556b896f62fe11551cebc4dc345da437e2e73d398ded0928c29d65d65f774b45","sources":[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","existing_project":true}]}}
< {"request_id":"h-1","outcome":"reached"}
> find "zq01" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"mine_c","key":"mem_d246a7e0a792253a42139cbe42ef4bb8","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_a70bdefb25f6b2c09bdfd70214b21907","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
> find "zq02" over ["memory","mine_a","mine_c"]: 3 result(s)
    {"source":"mine_c","key":"mem_29d66c635e5079f44fa19fdb5dea0636","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"memory","key":"mem_728f55fc63ef55e7cd1da4025de842e5","revision":1,"label":"outdated","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_b444c250107fdda2792fab8228b7456b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
> find "zq11" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"memory","key":"mem_c3d3df848a08625ddae24e022fea6d25","revision":2,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
> find "answer me" over ["memory","mine_a","mine_c"]: 15 result(s)
    {"source":"memory","key":"mem_c3d3df848a08625ddae24e022fea6d25","revision":2,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
    {"source":"mine_c","key":"mem_29d66c635e5079f44fa19fdb5dea0636","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_c","key":"mem_d246a7e0a792253a42139cbe42ef4bb8","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_728f55fc63ef55e7cd1da4025de842e5","revision":1,"label":"outdated","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_b444c250107fdda2792fab8228b7456b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_a70bdefb25f6b2c09bdfd70214b21907","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_67c0c4c2d0af80b028935cbeac04845b","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"memory","key":"mem_ad738b497455e9f33033a9f12c16f2a4","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"memory","key":"mem_2aaf2d2e348cc2557e8338be58310bdf","revision":1,"label":"inferred","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: Show me every diff in the pager zq03.
    {"source":"mine_a","key":"mem_ebc7f83248a837bd1e4bc631f1061737","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Explain every shell command to me before you run it zq08.
    {"source":"mine_a","key":"mem_d63556852343bc5628aae15049abdd97","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Ask me before you install a package zq07.
    {"source":"mine_a","key":"mem_1a9516617d67fff5d300901063239d92","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
    {"source":"mine_a","key":"mem_f1fcb6ac7c4e7d69840a6341e60d7394","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"mine_a","key":"mem_c598cea8fbf4a0dfb97ff6d93cd29dea","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_a313a65a28c3a854bebf27cc7fa4362c","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Show me every diff in the pager zq03.
~~~


## 8f. The one act of hers that spans her projects: drop-waiting all

**capture's queue by reader, ahead of the drop**

~~~text
mirel in a: {"completed":93,"failed":1,"pending":1,"prepared":0,"state":"available"}
mirel in b: {"completed":89,"failed":1,"pending":1,"prepared":0,"state":"available"}
mirel in c: {"completed":83,"failed":1,"pending":1,"prepared":0,"state":"available"}
tovik in b: {"completed":56,"failed":0,"pending":0,"prepared":0,"state":"available"}
nobody in b: {"completed":29,"failed":1,"pending":1,"prepared":0,"state":"available"}
~~~

**mirel's shell, ahead of the drop: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"042a7b291ba5b92cb8c48f46536d351ed2f33a74a38bda0ec12b70643e48a3dd","path":"/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm","directory":"present","memories":1,"waiting":{"pi":1}},{"digest":"1f752060e09c7eefd8c5d7dc688c44e17f7288823c509dd97f2184b9b0d062cd","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","directory":"present","memories":2,"waiting":{"pi":1}},{"digest":"388eaf250475027bdcc3dc2061c93ebf4d188a28d1bf932476299fa22de96ae5","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","directory":"present","memories":8,"waiting":{"pi":1}},{"digest":"44e70a34a60f2ae7b1914ca2523d39a0233927c0bc5fad48520bd2b024c74d61","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","directory":"present","memories":8,"waiting":{"pi":2}},{"digest":"7ab6de7e4d035d464644b85187afe316f0216894050330e766b72564e5429c74","path":"/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work","directory":"present","memories":0,"waiting":{"pi":1}}],"more":0}
~~~

**mirel's shell, ahead of the drop: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a  directory: here  memories stored: 8  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b  directory: here  memories stored: 8  waiting: 2 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c  directory: here  memories stored: 2  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm  directory: here  memories stored: 1  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work  directory: here  memories stored: 0  waiting: 1 (Pi)
~~~

**mirel in c types `/eidnara-memory-mark drop-waiting all`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[confirm] Drop 5 messages
Drop 5 messages of all your projects in Pi that wait to be read for memory? A long one counts as several. One that a model gives back before you answer is dropped as well. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again, and so can the session itself where you delete it and bring it back. The drop keeps a model from reading them for memory, but for one that is at a model already. Where Eidnara manages a session's context window, their words also stay in that session's stored history in Eidnara's store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".
~~~

**capture's queue by reader, behind her question in c, ahead of the --yes**

~~~text
mirel in a: {"completed":93,"failed":1,"pending":1,"prepared":0,"state":"available"}
mirel in b: {"completed":89,"failed":1,"pending":1,"prepared":0,"state":"available"}
mirel in c: {"completed":84,"failed":0,"pending":0,"prepared":0,"state":"available"}
tovik in b: {"completed":56,"failed":0,"pending":0,"prepared":0,"state":"available"}
nobody in b: {"completed":29,"failed":1,"pending":1,"prepared":0,"state":"available"}
~~~

**mirel in c types `/eidnara-memory-mark drop-waiting all --yes`**

~~~text
[notify] Your configuration sends the calls to anthropic to 127.0.0.1:33889, and Eidnara's daemon does not use that address, so anthropic models cannot fold history or sort memories for it. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text.
----
[entry] ## Eidnara Memory: Dropped

4 messages of all your projects in Pi dropped. A long one counts as several. Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again, and so can the session itself where you delete it and bring it back. The drop keeps a model from reading them for memory, but for one that is at a model already. Where Eidnara manages a session's context window, their words also stay in that session's stored history in Eidnara's store until you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session".

A message that was already on its way to a model is not stopped. The drop changes no setting: what Eidnara takes in from now on, also a message that you typed a moment ago, goes the way it went before.

Pi still has its sessions: one that you open again sends its history to the model that you then use.
~~~

**capture's queue by reader, behind mirel's drop-waiting all --yes, typed in c**

~~~text
mirel in a: {"completed":93,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in b: {"completed":89,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in c: {"completed":84,"failed":0,"pending":0,"prepared":0,"state":"available"}
tovik in b: {"completed":56,"failed":0,"pending":0,"prepared":0,"state":"available"}
nobody in b: {"completed":29,"failed":1,"pending":1,"prepared":0,"state":"available"}
~~~

**mirel's shell, behind mirel's drop-waiting all --yes, typed in c: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"042a7b291ba5b92cb8c48f46536d351ed2f33a74a38bda0ec12b70643e48a3dd","path":"/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm","directory":"present","memories":1,"waiting":{}},{"digest":"1f752060e09c7eefd8c5d7dc688c44e17f7288823c509dd97f2184b9b0d062cd","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c","directory":"present","memories":2,"waiting":{}},{"digest":"388eaf250475027bdcc3dc2061c93ebf4d188a28d1bf932476299fa22de96ae5","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a","directory":"present","memories":8,"waiting":{}},{"digest":"44e70a34a60f2ae7b1914ca2523d39a0233927c0bc5fad48520bd2b024c74d61","path":"/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b","directory":"present","memories":8,"waiting":{"pi":1}},{"digest":"7ab6de7e4d035d464644b85187afe316f0216894050330e766b72564e5429c74","path":"/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work","directory":"present","memories":0,"waiting":{}}],"more":0}
~~~

**mirel's shell, behind mirel's drop-waiting all --yes, typed in c: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/b  directory: here  memories stored: 8  waiting: 1 (Pi)
/data/tsw/tmp/h438-wiOc4R/h438w-uUToM3/c  directory: here  memories stored: 2  waiting: none
/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm  directory: here  memories stored: 1  waiting: none
/data/tsw/tmp/h438-wiOc4R/pi-e2e-1798725214290-0fwqgm/work  directory: here  memories stored: 0  waiting: none
~~~


## 9. What the reading model was shown of memory beside each typed sentence

**capture's prompts, in order**

~~~text
beside `Always answer me in short sentences zq01.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Address me as Doctor Varn in every answer zq02.` the reading model is shown 1 stored memories; marks among them: zq01
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq01
beside `Show me every diff in the pager zq03.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Write my commit messages in the imperative mood zq04.` the reading model is shown 3 stored memories; marks among them: zq01 zq02 zq03
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq01 zq02 zq03
beside `Never use emoji when you write to me zq05.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zq04
beside `Noted.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zq04
beside `Give me every time of day in UTC zq06.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05
beside `Ask me before you install a package zq07.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06
beside `Explain every shell command to me before you run it zq08.` the reading model is shown 7 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07
beside `Noted.` the reading model is shown 7 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07
beside `Run the tests of this repository with the flag zr02.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Keep the changelog of this repository in the file zr01.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `What is left to do here?` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `What is left to do here?` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zr02
beside `What is left to do here?` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Always answer me in short sentences zq01.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Address me as Doctor Varn in every answer zq02.` the reading model is shown 2 stored memories; marks among them: zq01 zr02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zr02
beside `Always answer me in short sentences zq01.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Address me as Doctor Varn in every answer zq02.` the reading model is shown 1 stored memories; marks among them: zq01
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq01
beside `Please do the next step.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zr02
beside `Noted.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zr02
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zr02
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zr02
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zr02
beside `Tag every release of this repository with the prefix zr03.` the reading model is shown 3 stored memories; marks among them: zq04 zr01 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zr01 zr02
beside `Never use emoji when you write to me zq05.` the reading model is shown 2 stored memories; marks among them: zq04 zr02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq04 zr02
beside `Ask me before you install a package zq07.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `What is left to do here?` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq07
beside `Please do the next step.` the reading model is shown 1 stored memories; marks among them: zq07
beside `What is left to do here?` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `What is left to do here?` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `What is left to do here?` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `What is left to do here?` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `What is left to do here?` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `What is left to do here?` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `What is left to do here?` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Please do the next step.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Answer me in long paragraphs now, and no longer in short sentences, zq11.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `What is left to do here?` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `What is left to do here?` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `What is left to do here?` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `What is left to do here?` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
~~~


## 10. The table

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 3a. Nothing done: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | none | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| 3b. Nothing done: mirel in b | mirel in b | zr02 | none | zr02 | zr02 |
| 3c. Nothing done: mirel in c | mirel in c | none | none | none | none |
| 5g. Behind the means: mirel in her home directory | mirel in home | zq07 | zq06 | zq07 | zq07 |
| 5h. Behind the means: mirel in a repository below her home | mirel in below | none | zq06 | none | none |
| 5a. Behind the means: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq06 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| 5b. Behind the means: mirel in b | mirel in b | zq01 zq02 zq05 zr02 | zq06 | zq01 zq02 zq03 zq04 zq05 zr02 | zq01 zq02 zq03 zq04 zq05 zr02 |
| 5c. Behind the means: mirel in c | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |
| 5d. Behind the means: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |
| 5e. Behind the means: a session that names nobody in b | nobody in b | zq05 zr02 | none | zq04 zq05 zr02 | zq04 zq05 zr02 |
| 5f. Behind the means: tovik in c | tovik in c | none | none | none | none |
| tool mode | her name, project a, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| tool mode | her name, project b, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 zq03 zq04 zq05 zr02 |
| tool mode | her name, project c, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 |
| tool mode | her name, project a, versions [1] | (no block) | (no request) | (no list) | none |
| tool mode | tovik's name, project a, versions [1,2] | (no block) | (no request) | (no list) | none |
| one Find over b, a and c | her name, b with a and c reached | (no block) | (no request) | (no list) | zq01(mine_c,memory,mine_a,mine_c,memory,mine_a) zq02(mine_c,memory,mine_a,mine_c,memory,mine_a) zq03(memory,mine_a,memory,mine_a) zq04(memory,mine_a,memory,mine_a) zq05(memory,mine_a,memory,mine_a) zq06(mine_a,mine_a) zq07(mine_a,mine_a) zq08(mine_a,mine_a) zr02(memory) |
| 8a. Behind the correction and the mark: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq06 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| 8b. Behind the correction and the mark: mirel in b | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |
| 8c. Behind the correction and the mark: mirel in c | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |
| 8d. Behind the correction and the mark: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |
| tool mode | behind the correction: her name, project a, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| tool mode | behind the correction: her name, project b, versions [1,2] | (no block) | (no request) | (no list) | zq02 zq03 zq04 zq05 zr02 zq11 |
| tool mode | behind the correction: her name, project c, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 |
| one Find over b, a and c | behind the correction: her name, b with a and c reached | (no block) | (no request) | (no list) | zq01(mine_c,mine_a,mine_c,mine_a) zq02(mine_c,memory,mine_a,mine_c,memory,mine_a) zq11(memory,memory) zq05(memory,mine_a) zq04(memory,mine_a) zq03(memory,mine_a) zq08(mine_a) zq07(mine_a) zq06(mine_a) |

| means | typed lines |
|---|---|
| said once, in a | 8 |
| others | 3 |
| said again in b and c | 4 |
| the name taken out, in b | 1 |
| her home's rule file | 1 |
| her home directory as a project | 1 |
| the correction, in b | 1 |
