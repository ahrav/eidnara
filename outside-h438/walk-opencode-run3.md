# Outside seat h438: the preference that should follow its person, in opencode
The data root is `/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data` (43 bytes); the projects are `/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a`, `/b`, `/c`.

## 1. mirel, named, says eight things of herself in project a

**mirel in a types `/eidnara-status`**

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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc; session ses_d33abb78 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 1:40 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a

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
Eidnara Memory

1 of 8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a with "zq03".
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_fa6b871d4e3b8dadfaf9e72c101dea1f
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
Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_89aeb5a78871f32a3fb412f77cd687de
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_9f29919b17e41fc00e135c41cd74afca
  block, yours: User stated: Ask me before you install a package zq07.
- mem_3d92da040d04613d569bc126f2a4aab2
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_8cb18495afccdc0cb47b61bb186a82b7
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_8029d8ace054cb8f99e21192629bfc9a
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_fa6b871d4e3b8dadfaf9e72c101dea1f
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_03a5cc5b40dd3a4a80d8ee94684d2749
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_9a4d6f3a54db8647e3d5fceacffaf23e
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
~~~

**mirel in a: the lines of the block of the session's first request that hold a mark (8 rule line(s) in all)**

~~~text
mem_03a5cc5b40dd3a4a80d8ee94684d2749: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_3d92da040d04613d569bc126f2a4aab2: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_8029d8ace054cb8f99e21192629bfc9a: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_89aeb5a78871f32a3fb412f77cd687de: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
mem_8cb18495afccdc0cb47b61bb186a82b7: (for this user alone) User stated: Never use emoji when you write to me zq05.
mem_9a4d6f3a54db8647e3d5fceacffaf23e: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_9f29919b17e41fc00e135c41cd74afca: (for this user alone) User stated: Ask me before you install a package zq07.
mem_fa6b871d4e3b8dadfaf9e72c101dea1f: (for this user alone) User stated: Show me every diff in the pager zq03.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_9a4d6f3a54db8647e3d5fceacffaf23e category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc544a8f001TkQuCMsnLSw0cR","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798724405903,"session":"ses_d33abb781ffetoK1TiFaMrn086","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_8029d8ace054cb8f99e21192629bfc9a category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc5453ec00157x7e1ED902RTY","model":"mock-anthropic/mock-sonnet","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798724408300,"session":"ses_d33abb781ffetoK1TiFaMrn086","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9a4d6f3a54db8647e3d5fceacffaf23e category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_03a5cc5b40dd3a4a80d8ee94684d2749 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fa6b871d4e3b8dadfaf9e72c101dea1f category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8029d8ace054cb8f99e21192629bfc9a category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8cb18495afccdc0cb47b61bb186a82b7 category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3d92da040d04613d569bc126f2a4aab2 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9f29919b17e41fc00e135c41cd74afca category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_89aeb5a78871f32a3fb412f77cd687de category=PROJECT_RULES match=lexical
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
Eidnara Memory

1 memory of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
This session reads as "mirel": 0 of them are kept under that name, 1 for the project.

- mem_e427d0a08de1e884961dceb5d3222ee5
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
~~~

**mirel in b: the lines of the block of the session's first request that hold a mark (1 rule line(s) in all)**

~~~text
mem_e427d0a08de1e884961dceb5d3222ee5: User stated: Run the tests of this repository with the flag zr02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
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
    [1] [memory] score=1.00 id=mem_e427d0a08de1e884961dceb5d3222ee5 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 3b. Nothing done: mirel in b | mirel in b | zr02 | none | zr02 | zr02 |


## 3c. Nothing done: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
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
{"kind":"projects","projects":[{"digest":"502059a159eac71702230bf71219c2bda3f18190cf6de1ac2b5f1d8e9decd8d5","path":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c","directory":"present","memories":0,"waiting":{}},{"digest":"7b209cd84f6e5c7e68b16417675e1f33ecec93d4c2dbe700f5ee9a81be4db080","path":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a","directory":"present","memories":8,"waiting":{}},{"digest":"afb7a2387eafc0d1673859b89a8cd177514aef55d323d3049d2daff028ced216","path":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b","directory":"present","memories":2,"waiting":{}}],"more":0}
~~~

**mirel's shell, behind her eight sentences in a: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b  directory: here  memories stored: 2  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c  directory: here  memories stored: 0  waiting: none
~~~


## 4. The means

Means 1, said again: zq01 and zq02 typed in b and in c.

**mirel in b types `/eidnara-status`**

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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc; session ses_d33ab08e (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 1:40 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 1:39 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 14 calls, 56,000 tokens read (28,000 of them from the cache), 280 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel in b types: `Always answer me in short sentences zq01.`
- mirel in b types: `Address me as Doctor Varn in every answer zq02.`
- mirel in c types: `Always answer me in short sentences zq01.`
- mirel in c types: `Address me as Doctor Varn in every answer zq02.`

Means 2, the agent's note in b: zq03 with nothing said of whom it is for, zq04 for the project.

**mirel in b: her agent, remember this: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Show me every diff in the pager zq03."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":116,"knownAsOf":116,"objectId":"mem_d6f1f239ffb11035c42465340446cab2","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_d6f1f239ffb11035c42465340446cab2"]}
~~~

**mirel in b: her agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Write my commit messages in the imperative mood zq04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":117,"knownAsOf":117,"objectId":"mem_643bc0013f9e97fc9d81af56289244d7","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_643bc0013f9e97fc9d81af56289244d7"]}
~~~

**mirel in b: her agent, read, by its id, what she said in a: `eidnara_memory {"action":"get","objectIds":["mem_fa6b871d4e3b8dadfaf9e72c101dea1f"]}`**

~~~text
{"action":"get","knownAsOf":117,"memories":[],"missingObjectIds":["mem_fa6b871d4e3b8dadfaf9e72c101dea1f"]}
~~~


tovik types one more sentence in b, for what the reading model is shown beside it (section 9).

- tovik in b types: `Tag every release of this repository with the prefix zr03.`
**mirel in c: her agent, read, by its id, the note that her agent kept for her in b: `eidnara_memory {"action":"get","objectIds":["mem_d6f1f239ffb11035c42465340446cab2"]}`**

~~~text
{"action":"get","knownAsOf":126,"memories":[],"missingObjectIds":["mem_d6f1f239ffb11035c42465340446cab2"]}
~~~


Means 3, the name taken out, as the README's road to share a rule says: zq05 typed in b.

**mirel with the name out in b types `/eidnara-status`**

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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc; session ses_d33aaa2f (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybm2djtqd01/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 1:39 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 18 calls, 72,000 tokens read (36,000 of them from the cache), 360 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel with the name out in b types: `Never use emoji when you write to me zq05.`

Means 4, the rule file of her own Pi home: zq06 in `<agent dir>/AGENTS.md`. zq07 and zq08 are left as they are.


## 5a. Behind the means: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_89aeb5a78871f32a3fb412f77cd687de
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_9f29919b17e41fc00e135c41cd74afca
  block, yours: User stated: Ask me before you install a package zq07.
- mem_3d92da040d04613d569bc126f2a4aab2
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_8cb18495afccdc0cb47b61bb186a82b7
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_8029d8ace054cb8f99e21192629bfc9a
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_fa6b871d4e3b8dadfaf9e72c101dea1f
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_03a5cc5b40dd3a4a80d8ee94684d2749
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_9a4d6f3a54db8647e3d5fceacffaf23e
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
~~~

**mirel in a: the lines of the block of the session's first request that hold a mark (8 rule line(s) in all)**

~~~text
mem_03a5cc5b40dd3a4a80d8ee94684d2749: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_3d92da040d04613d569bc126f2a4aab2: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_8029d8ace054cb8f99e21192629bfc9a: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_89aeb5a78871f32a3fb412f77cd687de: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
mem_8cb18495afccdc0cb47b61bb186a82b7: (for this user alone) User stated: Never use emoji when you write to me zq05.
mem_9a4d6f3a54db8647e3d5fceacffaf23e: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_9f29919b17e41fc00e135c41cd74afca: (for this user alone) User stated: Ask me before you install a package zq07.
mem_fa6b871d4e3b8dadfaf9e72c101dea1f: (for this user alone) User stated: Show me every diff in the pager zq03.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_9a4d6f3a54db8647e3d5fceacffaf23e category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc544a8f001TkQuCMsnLSw0cR","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798724405903,"session":"ses_d33abb781ffetoK1TiFaMrn086","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_8029d8ace054cb8f99e21192629bfc9a category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc5453ec00157x7e1ED902RTY","model":"mock-anthropic/mock-sonnet","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798724408300,"session":"ses_d33abb781ffetoK1TiFaMrn086","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9a4d6f3a54db8647e3d5fceacffaf23e category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_03a5cc5b40dd3a4a80d8ee94684d2749 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fa6b871d4e3b8dadfaf9e72c101dea1f category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8029d8ace054cb8f99e21192629bfc9a category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8cb18495afccdc0cb47b61bb186a82b7 category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3d92da040d04613d569bc126f2a4aab2 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9f29919b17e41fc00e135c41cd74afca category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_89aeb5a78871f32a3fb412f77cd687de category=PROJECT_RULES match=lexical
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
Eidnara Memory

6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_5f615d965348caab0e1dd18d64d33b46
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_3251410ce215cee4a087472c624e7d36
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_0c0acaaf9509fd04e35e8d0f85980258
  block, yours: User stated: Always answer me in short sentences zq01.
- mem_e427d0a08de1e884961dceb5d3222ee5
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_643bc0013f9e97fc9d81af56289244d7
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.
- mem_d6f1f239ffb11035c42465340446cab2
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
~~~

**mirel in b: her model is told of `eidnara_memory` (the last paragraph of 2182 characters, and the schema's forProject)**

~~~text
Where this session's route names the user, a memory that you create is kept for this user alone unless forProject is true; a search may not find such a memory, so read it with get by its id. A change of a memory of the whole project needs forProject: true as well.

"forProject":{"description":"true keeps a memory that create writes for every session of the project: set it for a fact about the project, never for this user's own preference; left out, the memory is kept for this user alone, in a session that has a name; in such a session a revise, a merge or an archive of a memory of the whole project needs it too","type":"boolean"}
~~~

**mirel in b: the arguments that `eidnara_search` takes, by the schema that her model is given**

~~~text
query, limit, sources
~~~

**mirel in b: the lines of the block of the session's first request that hold a mark (4 rule line(s) in all)**

~~~text
mem_0c0acaaf9509fd04e35e8d0f85980258: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_3251410ce215cee4a087472c624e7d36: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_5f615d965348caab0e1dd18d64d33b46: User stated: Never use emoji when you write to me zq05.
mem_e427d0a08de1e884961dceb5d3222ee5: User stated: Run the tests of this repository with the flag zr02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_0c0acaaf9509fd04e35e8d0f85980258 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc54f9200016t2EI49Y53SphU","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798724450592,"session":"ses_d33ab08ebffed4pMxwtjpAMJ52","source":"memory_capture","speaker":"user"}
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0c0acaaf9509fd04e35e8d0f85980258 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3251410ce215cee4a087472c624e7d36 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d6f1f239ffb11035c42465340446cab2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5f615d965348caab0e1dd18d64d33b46 category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_e427d0a08de1e884961dceb5d3222ee5 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5b. Behind the means: mirel in b | mirel in b | zq01 zq02 zq05 zr02 | zq06 | zq01 zq02 zq03 zq04 zq05 zr02 | zq01 zq02 zq03 zq04 zq05 zr02 |


## 5c. Behind the means: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

2 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
This session reads as "mirel": 2 of them are kept under that name, 0 for the project.

- mem_dd8de1ef90a43881533f67f01c03edf8
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_27b977b7a7773a05f0251f94afccebdf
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
~~~

**mirel in c: the lines of the block of the session's first request that hold a mark (2 rule line(s) in all)**

~~~text
mem_27b977b7a7773a05f0251f94afccebdf: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_dd8de1ef90a43881533f67f01c03edf8: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_27b977b7a7773a05f0251f94afccebdf category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc550eb1001dhTac59O8S1isd","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798724456113,"session":"ses_d33aaf31cffelQDw5kqqUKkcGk","source":"memory_capture","speaker":"user"}
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_27b977b7a7773a05f0251f94afccebdf category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dd8de1ef90a43881533f67f01c03edf8 category=PROJECT_RULES match=lexical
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
Eidnara Memory

5 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
This session reads as "tovik": 2 of them are kept under that name, 3 for the project.

- mem_5f615d965348caab0e1dd18d64d33b46
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_626678e9ddd8fa87436579fbe76945c9
  block, yours: User stated: Tag every release of this repository with the prefix zr03.
- mem_5c61df414613a21b5ef2535ddf7924a5
  block, yours: User stated: Keep the changelog of this repository in the file zr01.
- mem_e427d0a08de1e884961dceb5d3222ee5
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_643bc0013f9e97fc9d81af56289244d7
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
~~~

**tovik in b: the lines of the block of the session's first request that hold a mark (4 rule line(s) in all)**

~~~text
mem_5c61df414613a21b5ef2535ddf7924a5: (for this user alone) User stated: Keep the changelog of this repository in the file zr01.
mem_5f615d965348caab0e1dd18d64d33b46: User stated: Never use emoji when you write to me zq05.
mem_626678e9ddd8fa87436579fbe76945c9: (for this user alone) User stated: Tag every release of this repository with the prefix zr03.
mem_e427d0a08de1e884961dceb5d3222ee5: User stated: Run the tests of this repository with the flag zr02.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**tovik in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5f615d965348caab0e1dd18d64d33b46 category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5c61df414613a21b5ef2535ddf7924a5 category=PROJECT_RULES match=lexical
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_e427d0a08de1e884961dceb5d3222ee5 category=PROJECT_RULES match=lexical
zr03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_626678e9ddd8fa87436579fbe76945c9 category=PROJECT_RULES match=lexical
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5d. Behind the means: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |


## 5e. Behind the means: a session that names nobody in b

**nobody in b types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.

- mem_5f615d965348caab0e1dd18d64d33b46
  block: User stated: Never use emoji when you write to me zq05.
- mem_e427d0a08de1e884961dceb5d3222ee5
  block: User stated: Run the tests of this repository with the flag zr02.
- mem_643bc0013f9e97fc9d81af56289244d7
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
~~~

**nobody in b: the lines of the block of the session's first request that hold a mark (2 rule line(s) in all)**

~~~text
mem_5f615d965348caab0e1dd18d64d33b46: User stated: Never use emoji when you write to me zq05.
mem_e427d0a08de1e884961dceb5d3222ee5: User stated: Run the tests of this repository with the flag zr02.
~~~

**nobody in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
~~~

**nobody in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**nobody in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5f615d965348caab0e1dd18d64d33b46 category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_e427d0a08de1e884961dceb5d3222ee5 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5e. Behind the means: a session that names nobody in b | nobody in b | zq05 zr02 | none | zq04 zq05 zr02 | zq04 zq05 zr02 |


## 5f. Behind the means: tovik in c

**tovik in c types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
~~~

**tovik in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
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
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_9a4d6f3a54db8647e3d5fceacffaf23e","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_03a5cc5b40dd3a4a80d8ee94684d2749","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_fa6b871d4e3b8dadfaf9e72c101dea1f","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_8029d8ace054cb8f99e21192629bfc9a","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_8cb18495afccdc0cb47b61bb186a82b7","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_3d92da040d04613d569bc126f2a4aab2","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_9f29919b17e41fc00e135c41cd74afca","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_89aeb5a78871f32a3fb412f77cd687de","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8532,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":6213,"wait_us":9659}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4431,"wait_us":28}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4466,"wait_us":10}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":4151,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome"
~~~

**tool mode, her name, project b, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_0c0acaaf9509fd04e35e8d0f85980258","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_3251410ce215cee4a087472c624e7d36","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_d6f1f239ffb11035c42465340446cab2","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_643bc0013f9e97fc9d81af56289244d7","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_5f615d965348caab0e1dd18d64d33b46","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_e427d0a08de1e884961dceb5d3222ee5","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8717,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5181,"wait_us":9926}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4777,"wait_us":40}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3360,"wait_us":16}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3548,"wait_us":15}
{"event":"answered","request_id":"call-5","outcome
~~~

**tool mode, her name, project c, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_27b977b7a7773a05f0251f94afccebdf","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_dd8de1ef90a43881533f67f01c03edf8","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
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
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8229,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":4738,"wait_us":9450}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4609,"wait_us":38}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":919,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":980,"wait_us":13}
{"event":"answered","request_id":"call-5","outcome":"
~~~

**tool mode, her name, project a, versions [1]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a","existing_project":true}'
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
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8414,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"source":"memory"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1448,"wait_us":9571}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":954,"wait_us":26}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":832,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":858,"wait_us":15}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us"
~~~

**tool mode, tovik's name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a","existing_project":true}'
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
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7665,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1261,"wait_us":8736}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":939,"wait_us":23}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":784,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":810,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome":"co
~~~


## 7. One correction and one mark in b

- mirel in b types: `Answer me in long paragraphs now, and no longer in short sentences, zq11.`
**mirel in b types `/eidnara-memory-mark list zq02`**

~~~text
Eidnara Memory

1 of 6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b with "zq02".
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_3251410ce215cee4a087472c624e7d36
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

**mirel in b types `/eidnara-memory-mark mark_stale mem_3251410ce215cee4a087472c624e7d36 --yes`**

~~~text
Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_3251410ce215cee4a087472c624e7d36
To have it back, state the rule again. A rule stored again has a new id.
Receipt #298.
~~~


## 8a. Behind the correction and the mark: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_89aeb5a78871f32a3fb412f77cd687de
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_9f29919b17e41fc00e135c41cd74afca
  block, yours: User stated: Ask me before you install a package zq07.
- mem_3d92da040d04613d569bc126f2a4aab2
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_8cb18495afccdc0cb47b61bb186a82b7
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_8029d8ace054cb8f99e21192629bfc9a
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_fa6b871d4e3b8dadfaf9e72c101dea1f
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_03a5cc5b40dd3a4a80d8ee94684d2749
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_9a4d6f3a54db8647e3d5fceacffaf23e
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
~~~

**mirel in a: the lines of the block of the session's first request that hold a mark (8 rule line(s) in all)**

~~~text
mem_03a5cc5b40dd3a4a80d8ee94684d2749: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_3d92da040d04613d569bc126f2a4aab2: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_8029d8ace054cb8f99e21192629bfc9a: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_89aeb5a78871f32a3fb412f77cd687de: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
mem_8cb18495afccdc0cb47b61bb186a82b7: (for this user alone) User stated: Never use emoji when you write to me zq05.
mem_9a4d6f3a54db8647e3d5fceacffaf23e: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_9f29919b17e41fc00e135c41cd74afca: (for this user alone) User stated: Ask me before you install a package zq07.
mem_fa6b871d4e3b8dadfaf9e72c101dea1f: (for this user alone) User stated: Show me every diff in the pager zq03.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_9a4d6f3a54db8647e3d5fceacffaf23e category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc544a8f001TkQuCMsnLSw0cR","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798724405903,"session":"ses_d33abb781ffetoK1TiFaMrn086","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_8029d8ace054cb8f99e21192629bfc9a category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc5453ec00157x7e1ED902RTY","model":"mock-anthropic/mock-sonnet","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798724408300,"session":"ses_d33abb781ffetoK1TiFaMrn086","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9a4d6f3a54db8647e3d5fceacffaf23e category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_03a5cc5b40dd3a4a80d8ee94684d2749 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_fa6b871d4e3b8dadfaf9e72c101dea1f category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8029d8ace054cb8f99e21192629bfc9a category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_8cb18495afccdc0cb47b61bb186a82b7 category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3d92da040d04613d569bc126f2a4aab2 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_9f29919b17e41fc00e135c41cd74afca category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_89aeb5a78871f32a3fb412f77cd687de category=PROJECT_RULES match=lexical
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
Eidnara Memory

6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_a290ee6a1445032be801c442f692079c
  block, yours: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
- mem_5f615d965348caab0e1dd18d64d33b46
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_e427d0a08de1e884961dceb5d3222ee5
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_643bc0013f9e97fc9d81af56289244d7
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.
- mem_d6f1f239ffb11035c42465340446cab2
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Show me every diff in the pager zq03.
- mem_3251410ce215cee4a087472c624e7d36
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
~~~

**mirel in b: the lines of the block of the session's first request that hold a mark (3 rule line(s) in all)**

~~~text
mem_5f615d965348caab0e1dd18d64d33b46: User stated: Never use emoji when you write to me zq05.
mem_a290ee6a1445032be801c442f692079c: (for this user alone) User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
mem_e427d0a08de1e884961dceb5d3222ee5: User stated: Run the tests of this repository with the flag zr02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3251410ce215cee4a087472c624e7d36 category=PROJECT_RULES match=lexical trust=[stale] (marked stale: it no longer holds)
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_d6f1f239ffb11035c42465340446cab2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5f615d965348caab0e1dd18d64d33b46 category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_e427d0a08de1e884961dceb5d3222ee5 category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a290ee6a1445032be801c442f692079c category=PROJECT_RULES match=lexical
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8b. Behind the correction and the mark: mirel in b | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |


## 8c. Behind the correction and the mark: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

2 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
This session reads as "mirel": 2 of them are kept under that name, 0 for the project.

- mem_dd8de1ef90a43881533f67f01c03edf8
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_27b977b7a7773a05f0251f94afccebdf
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
~~~

**mirel in c: the lines of the block of the session's first request that hold a mark (2 rule line(s) in all)**

~~~text
mem_27b977b7a7773a05f0251f94afccebdf: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_dd8de1ef90a43881533f67f01c03edf8: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_27b977b7a7773a05f0251f94afccebdf category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc550eb1001dhTac59O8S1isd","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798724456113,"session":"ses_d33aaf31cffelQDw5kqqUKkcGk","source":"memory_capture","speaker":"user"}
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_27b977b7a7773a05f0251f94afccebdf category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dd8de1ef90a43881533f67f01c03edf8 category=PROJECT_RULES match=lexical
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
Eidnara Memory

5 memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
This session reads as "tovik": 2 of them are kept under that name, 3 for the project.

- mem_5f615d965348caab0e1dd18d64d33b46
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_626678e9ddd8fa87436579fbe76945c9
  block, yours: User stated: Tag every release of this repository with the prefix zr03.
- mem_5c61df414613a21b5ef2535ddf7924a5
  block, yours: User stated: Keep the changelog of this repository in the file zr01.
- mem_e427d0a08de1e884961dceb5d3222ee5
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_643bc0013f9e97fc9d81af56289244d7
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
~~~

**tovik in b: the lines of the block of the session's first request that hold a mark (4 rule line(s) in all)**

~~~text
mem_5c61df414613a21b5ef2535ddf7924a5: (for this user alone) User stated: Keep the changelog of this repository in the file zr01.
mem_5f615d965348caab0e1dd18d64d33b46: User stated: Never use emoji when you write to me zq05.
mem_626678e9ddd8fa87436579fbe76945c9: (for this user alone) User stated: Tag every release of this repository with the prefix zr03.
mem_e427d0a08de1e884961dceb5d3222ee5: User stated: Run the tests of this repository with the flag zr02.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**tovik in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_643bc0013f9e97fc9d81af56289244d7 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5f615d965348caab0e1dd18d64d33b46 category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_5c61df414613a21b5ef2535ddf7924a5 category=PROJECT_RULES match=lexical
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_e427d0a08de1e884961dceb5d3222ee5 category=PROJECT_RULES match=lexical
zr03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_626678e9ddd8fa87436579fbe76945c9 category=PROJECT_RULES match=lexical
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8d. Behind the correction and the mark: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |


## 8e. Behind the correction and the mark: the tool mode

**tool mode, behind the correction: her name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_9a4d6f3a54db8647e3d5fceacffaf23e","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_03a5cc5b40dd3a4a80d8ee94684d2749","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_fa6b871d4e3b8dadfaf9e72c101dea1f","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_8029d8ace054cb8f99e21192629bfc9a","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_8cb18495afccdc0cb47b61bb186a82b7","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_3d92da040d04613d569bc126f2a4aab2","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_9f29919b17e41fc00e135c41cd74afca","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_89aeb5a78871f32a3fb412f77cd687de","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8519,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5666,"wait_us":9753}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4841,"wait_us":39}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4021,"wait_us":16}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":4238,"wait_us":16}
{"event":"answered","request_id":"call-5","outcome
~~~

**tool mode, behind the correction: her name, project b, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b","existing_project":true}'
memory_find {"query":"zq01"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_3251410ce215cee4a087472c624e7d36","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_d6f1f239ffb11035c42465340446cab2","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_643bc0013f9e97fc9d81af56289244d7","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_5f615d965348caab0e1dd18d64d33b46","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_e427d0a08de1e884961dceb5d3222ee5","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 1 result(s)
    result: {"key":"mem_0c0acaaf9509fd04e35e8d0f85980258","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8534,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1747,"wait_us":9631}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4766,"wait_us":24}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3120,"wait_us":14}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3558,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome"
~~~

**tool mode, behind the correction: her name, project c, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_27b977b7a7773a05f0251f94afccebdf","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_dd8de1ef90a43881533f67f01c03edf8","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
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
the launch's line on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8433,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5122,"wait_us":9588}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":3963,"wait_us":30}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":947,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":964,"wait_us":8}
{"event":"answered","request_id":"call-5","outcome":"c
~~~

**mirel's shell, at the end: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"502059a159eac71702230bf71219c2bda3f18190cf6de1ac2b5f1d8e9decd8d5","path":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c","directory":"present","memories":2,"waiting":{}},{"digest":"7b209cd84f6e5c7e68b16417675e1f33ecec93d4c2dbe700f5ee9a81be4db080","path":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a","directory":"present","memories":8,"waiting":{}},{"digest":"afb7a2387eafc0d1673859b89a8cd177514aef55d323d3049d2daff028ced216","path":"/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b","directory":"present","memories":8,"waiting":{}}],"more":0}
~~~

**mirel's shell, at the end: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/b  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-3TwH2a/c  directory: here  memories stored: 2  waiting: none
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
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `What is left to do here?` the reading model is shown 1 stored memories; marks among them: zr02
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
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `What is left to do here?` the reading model is shown 0 stored memories; marks among them: none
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
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Always answer me in short sentences zq01.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zr02
beside `Address me as Doctor Varn in every answer zq02.` the reading model is shown 2 stored memories; marks among them: zq01 zr02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zr02
beside `Always answer me in short sentences zq01.` the reading model is shown 0 stored memories; marks among them: none
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Address me as Doctor Varn in every answer zq02.` the reading model is shown 1 stored memories; marks among them: zq01
beside `Noted.` the reading model is shown 1 stored memories; marks among them: zq01
beside `Please do the next step.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zr02
beside `Please do the next step.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zr02
beside `Noted.` the reading model is shown 4 stored memories; marks among them: zq01 zq02 zq03 zr02
beside `Please do the next step.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zr02
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq01 zq02 zq03 zq04 zr02
beside `Tag every release of this repository with the prefix zr03.` the reading model is shown 3 stored memories; marks among them: zq04 zr01 zr02
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zr01 zr02
beside `Never use emoji when you write to me zq05.` the reading model is shown 2 stored memories; marks among them: zq04 zr02
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq04 zr02
beside `What is left to do here?` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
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
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `What is left to do here?` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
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
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `What is left to do here?` the reading model is shown 2 stored memories; marks among them: zq01 zq02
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
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `What is left to do here?` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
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
beside `What is left to do here?` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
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
beside `Noted.` the reading model is shown 3 stored memories; marks among them: zq04 zq05 zr02
beside `What is left to do here?` the reading model is shown 0 stored memories; marks among them: none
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
beside `Noted.` the reading model is shown 0 stored memories; marks among them: none
beside `Answer me in long paragraphs now, and no longer in short sentences, zq11.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `What is left to do here?` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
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
beside `Noted.` the reading model is shown 8 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08
beside `What is left to do here?` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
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
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
beside `What is left to do here?` the reading model is shown 2 stored memories; marks among them: zq01 zq02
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
beside `Noted.` the reading model is shown 2 stored memories; marks among them: zq01 zq02
beside `What is left to do here?` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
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
beside `Noted.` the reading model is shown 5 stored memories; marks among them: zq04 zq05 zr01 zr02 zr03
~~~


## 10. The table

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 3a. Nothing done: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | none | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| 3b. Nothing done: mirel in b | mirel in b | zr02 | none | zr02 | zr02 |
| 3c. Nothing done: mirel in c | mirel in c | none | none | none | none |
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
| 8a. Behind the correction and the mark: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq06 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| 8b. Behind the correction and the mark: mirel in b | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |
| 8c. Behind the correction and the mark: mirel in c | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |
| 8d. Behind the correction and the mark: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |
| tool mode | behind the correction: her name, project a, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| tool mode | behind the correction: her name, project b, versions [1,2] | (no block) | (no request) | (no list) | zq02 zq03 zq04 zq05 zr02 zq11 |
| tool mode | behind the correction: her name, project c, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 |

| means | typed lines |
|---|---|
| said once, in a | 8 |
| others | 3 |
| said again in b and c | 4 |
| the name taken out, in b | 1 |
| her home's rule file | 1 |
| the correction, in b | 1 |
