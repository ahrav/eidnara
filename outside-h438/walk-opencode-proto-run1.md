# Outside seat h438: the preference that should follow its person, in opencode
The data root is `/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data` (43 bytes); the projects are `/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a`, `/b`, `/c`.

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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc; session ses_d3375d9e (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 2:38 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a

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

1 of 8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a with "zq03".
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_beaf5ea7bc3dce9efad29f54261a9b6b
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

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_dc35a724bef4b29febe0071f506f24ad
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_a9330e74d2d0aac7ccf2dcfe3be7f598
  block, yours: User stated: Ask me before you install a package zq07.
- mem_2af7c02084a39e4d40081c97373a0e30
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_b065a0b7b5ca08aef76f85b6c952342d
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_10d935a909c618acf8cad3f09d8e72c3
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_beaf5ea7bc3dce9efad29f54261a9b6b
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_79b6d7e5d5e9f987047422bda1c40150
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_dbcfdbc150a551b93d43f5362b6eb489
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
mem_10d935a909c618acf8cad3f09d8e72c3: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_2af7c02084a39e4d40081c97373a0e30: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_79b6d7e5d5e9f987047422bda1c40150: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_a9330e74d2d0aac7ccf2dcfe3be7f598: (for this user alone) User stated: Ask me before you install a package zq07.
mem_b065a0b7b5ca08aef76f85b6c952342d: (for this user alone) User stated: Never use emoji when you write to me zq05.
mem_beaf5ea7bc3dce9efad29f54261a9b6b: (for this user alone) User stated: Show me every diff in the pager zq03.
mem_dbcfdbc150a551b93d43f5362b6eb489: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_dc35a724bef4b29febe0071f506f24ad: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_dbcfdbc150a551b93d43f5362b6eb489 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8a27fb001THbdf1RBA32W9L","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798727935995,"session":"ses_d3375d9e2ffei1gjRNfuKhJw2C","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_10d935a909c618acf8cad3f09d8e72c3 category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8a31410019TVg6sMHJW3aM1","model":"mock-anthropic/mock-sonnet","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798727938369,"session":"ses_d3375d9e2ffei1gjRNfuKhJw2C","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dbcfdbc150a551b93d43f5362b6eb489 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_79b6d7e5d5e9f987047422bda1c40150 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_beaf5ea7bc3dce9efad29f54261a9b6b category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_10d935a909c618acf8cad3f09d8e72c3 category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b065a0b7b5ca08aef76f85b6c952342d category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2af7c02084a39e4d40081c97373a0e30 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a9330e74d2d0aac7ccf2dcfe3be7f598 category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dc35a724bef4b29febe0071f506f24ad category=PROJECT_RULES match=lexical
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

1 memory of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
This session reads as "mirel": 0 of them are kept under that name, 1 for the project.

- mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e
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
mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e: User stated: Run the tests of this repository with the flag zr02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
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
    [1] [memory] score=1.00 id=mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e category=PROJECT_RULES match=lexical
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

/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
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
{"kind":"projects","projects":[{"digest":"92c2834bd2b282f7227e148ccf98d541b51c7fdd7e776da95cbc225b87fe1750","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","directory":"present","memories":8,"waiting":{}},{"digest":"95b8fa9cdfebe2c7b2823e2ebc42849253b31d494186eeb95d9b452ec2619e6e","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","directory":"present","memories":0,"waiting":{}},{"digest":"b3cc2f6a72f252bddfc8677556024743f432f419af7d178e53aeae9e4dfe4472","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","directory":"present","memories":2,"waiting":{}}],"more":0}
~~~

**mirel's shell, behind her eight sentences in a: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b  directory: here  memories stored: 2  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c  directory: here  memories stored: 0  waiting: none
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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc; session ses_d337529a (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 2:39 PM)

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 2:38 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 15 calls, 60,000 tokens read (30,000 of them from the cache), 300 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel in b types: `Always answer me in short sentences zq01.`
- mirel in b types: `Address me as Doctor Varn in every answer zq02.`
- mirel in c types: `Always answer me in short sentences zq01.`
- mirel in c types: `Address me as Doctor Varn in every answer zq02.`

Means 2, the agent's note in b: zq03 with nothing said of whom it is for, zq04 for the project.

**mirel in b: her agent, remember this: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Show me every diff in the pager zq03."}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":116,"knownAsOf":116,"objectId":"mem_213935c0d4aced5aa835ece7ef26727a","served":"search_only","note":"Kept for mirel alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_213935c0d4aced5aa835ece7ef26727a"]}
~~~

**mirel in b: her agent, remember this for the project: `eidnara_memory {"action":"create","category":"PROJECT_RULES","content":"Write my commit messages in the imperative mood zq04.","forProject":true}`**

~~~text
{"action":"create","outcome":"applied","commitSeq":117,"knownAsOf":117,"objectId":"mem_acd37d1d4e60e9a06802793d0a0028d2","served":"search_only","note":"Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on.","objects":["mem_acd37d1d4e60e9a06802793d0a0028d2"]}
~~~

**mirel in b: her agent, read, by its id, what she said in a: `eidnara_memory {"action":"get","objectIds":["mem_beaf5ea7bc3dce9efad29f54261a9b6b"]}`**

~~~text
{"action":"get","knownAsOf":117,"memories":[],"missingObjectIds":["mem_beaf5ea7bc3dce9efad29f54261a9b6b"]}
~~~


tovik types one more sentence in b, for what the reading model is shown beside it (section 9).

- tovik in b types: `Tag every release of this repository with the prefix zr03.`
**mirel in c: her agent, read, by its id, the note that her agent kept for her in b: `eidnara_memory {"action":"get","objectIds":["mem_213935c0d4aced5aa835ece7ef26727a"]}`**

~~~text
{"action":"get","knownAsOf":126,"memories":[],"missingObjectIds":["mem_213935c0d4aced5aa835ece7ef26727a"]}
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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc; session ses_d3374ca3 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet) `
- Plugin startup: Eidnara folds (summarizer chain: mock-anthropic/mock-sonnet)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h438-wiOc4R/opencode-e2e-mybo61fdw1b4/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 2:38 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 19 calls, 76,000 tokens read (38,000 of them from the cache), 380 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

- mirel with the name out in b types: `Never use emoji when you write to me zq05.`

Means 4, the rule file of her own Pi home: zq06 in `<agent dir>/AGENTS.md`. zq07 and zq08 are left as they are.


## 5a. Behind the means: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_dc35a724bef4b29febe0071f506f24ad
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_a9330e74d2d0aac7ccf2dcfe3be7f598
  block, yours: User stated: Ask me before you install a package zq07.
- mem_2af7c02084a39e4d40081c97373a0e30
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_b065a0b7b5ca08aef76f85b6c952342d
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_10d935a909c618acf8cad3f09d8e72c3
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_beaf5ea7bc3dce9efad29f54261a9b6b
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_79b6d7e5d5e9f987047422bda1c40150
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_dbcfdbc150a551b93d43f5362b6eb489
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
mem_10d935a909c618acf8cad3f09d8e72c3: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_2af7c02084a39e4d40081c97373a0e30: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_79b6d7e5d5e9f987047422bda1c40150: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_a9330e74d2d0aac7ccf2dcfe3be7f598: (for this user alone) User stated: Ask me before you install a package zq07.
mem_b065a0b7b5ca08aef76f85b6c952342d: (for this user alone) User stated: Never use emoji when you write to me zq05.
mem_beaf5ea7bc3dce9efad29f54261a9b6b: (for this user alone) User stated: Show me every diff in the pager zq03.
mem_dbcfdbc150a551b93d43f5362b6eb489: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_dc35a724bef4b29febe0071f506f24ad: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_dbcfdbc150a551b93d43f5362b6eb489 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8a27fb001THbdf1RBA32W9L","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798727935995,"session":"ses_d3375d9e2ffei1gjRNfuKhJw2C","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_10d935a909c618acf8cad3f09d8e72c3 category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8a31410019TVg6sMHJW3aM1","model":"mock-anthropic/mock-sonnet","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798727938369,"session":"ses_d3375d9e2ffei1gjRNfuKhJw2C","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dbcfdbc150a551b93d43f5362b6eb489 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_79b6d7e5d5e9f987047422bda1c40150 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_beaf5ea7bc3dce9efad29f54261a9b6b category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_10d935a909c618acf8cad3f09d8e72c3 category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b065a0b7b5ca08aef76f85b6c952342d category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2af7c02084a39e4d40081c97373a0e30 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a9330e74d2d0aac7ccf2dcfe3be7f598 category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dc35a724bef4b29febe0071f506f24ad category=PROJECT_RULES match=lexical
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

6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_2b2007fbd6cac5ac12a9fd1b46373d9f
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_60db3c6c937740c829b1c704b64b0a82
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_51e2efda7055d2844ac37d7394165767
  block, yours: User stated: Always answer me in short sentences zq01.
- mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_acd37d1d4e60e9a06802793d0a0028d2
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.
- mem_213935c0d4aced5aa835ece7ef26727a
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
mem_2b2007fbd6cac5ac12a9fd1b46373d9f: User stated: Never use emoji when you write to me zq05.
mem_51e2efda7055d2844ac37d7394165767: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e: User stated: Run the tests of this repository with the flag zr02.
mem_60db3c6c937740c829b1c704b64b0a82: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_51e2efda7055d2844ac37d7394165767 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8ad856001ANzx4VfHU928Vy","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798727981142,"session":"ses_d337529adffeZ1doXKErvzA7Ph","source":"memory_capture","speaker":"user"}
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_51e2efda7055d2844ac37d7394165767 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_60db3c6c937740c829b1c704b64b0a82 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_213935c0d4aced5aa835ece7ef26727a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2b2007fbd6cac5ac12a9fd1b46373d9f category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e category=PROJECT_RULES match=lexical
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

2 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
This session reads as "mirel": 2 of them are kept under that name, 0 for the project.

- mem_31f7874fd451d219f723c3cfac124b5b
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_3224e86611c7c06f689a52703768684f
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
mem_31f7874fd451d219f723c3cfac124b5b: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_3224e86611c7c06f689a52703768684f: (for this user alone) User stated: Always answer me in short sentences zq01.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_3224e86611c7c06f689a52703768684f category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8aee2a0010w728oQM7qrFcu","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798727986730,"session":"ses_d33751396ffeOAN6CRTp0WQjpq","source":"memory_capture","speaker":"user"}
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3224e86611c7c06f689a52703768684f category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_31f7874fd451d219f723c3cfac124b5b category=PROJECT_RULES match=lexical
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

5 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
This session reads as "tovik": 2 of them are kept under that name, 3 for the project.

- mem_2b2007fbd6cac5ac12a9fd1b46373d9f
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_64b0b5cfbf4959845d4f3cf6088e5951
  block, yours: User stated: Tag every release of this repository with the prefix zr03.
- mem_0ad55ae076ffc2a7640a5914e8d3f19f
  block, yours: User stated: Keep the changelog of this repository in the file zr01.
- mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_acd37d1d4e60e9a06802793d0a0028d2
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
mem_0ad55ae076ffc2a7640a5914e8d3f19f: (for this user alone) User stated: Keep the changelog of this repository in the file zr01.
mem_2b2007fbd6cac5ac12a9fd1b46373d9f: User stated: Never use emoji when you write to me zq05.
mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e: User stated: Run the tests of this repository with the flag zr02.
mem_64b0b5cfbf4959845d4f3cf6088e5951: (for this user alone) User stated: Tag every release of this repository with the prefix zr03.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**tovik in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2b2007fbd6cac5ac12a9fd1b46373d9f category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0ad55ae076ffc2a7640a5914e8d3f19f category=PROJECT_RULES match=lexical
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e category=PROJECT_RULES match=lexical
zr03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_64b0b5cfbf4959845d4f3cf6088e5951 category=PROJECT_RULES match=lexical
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 5d. Behind the means: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |


## 5e. Behind the means: a session that names nobody in b

**nobody in b types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

3 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.

- mem_2b2007fbd6cac5ac12a9fd1b46373d9f
  block: User stated: Never use emoji when you write to me zq05.
- mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e
  block: User stated: Run the tests of this repository with the flag zr02.
- mem_acd37d1d4e60e9a06802793d0a0028d2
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
mem_2b2007fbd6cac5ac12a9fd1b46373d9f: User stated: Never use emoji when you write to me zq05.
mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e: User stated: Run the tests of this repository with the flag zr02.
~~~

**nobody in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
~~~

**nobody in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**nobody in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2b2007fbd6cac5ac12a9fd1b46373d9f category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e category=PROJECT_RULES match=lexical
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

/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
~~~

**tovik in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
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
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_dbcfdbc150a551b93d43f5362b6eb489","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_79b6d7e5d5e9f987047422bda1c40150","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_10d935a909c618acf8cad3f09d8e72c3","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_b065a0b7b5ca08aef76f85b6c952342d","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_2af7c02084a39e4d40081c97373a0e30","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_dc35a724bef4b29febe0071f506f24ad","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8461,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":6057,"wait_us":9603}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4360,"wait_us":22}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4034,"wait_us":10}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":4030,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":4001,"wait_us":9}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":4060,"wait_us":9}
{"event":"answered","request_id":"call-7","outcome":"complete
~~~

**tool mode, her name, project b, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_51e2efda7055d2844ac37d7394165767","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_60db3c6c937740c829b1c704b64b0a82","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_213935c0d4aced5aa835ece7ef26727a","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_acd37d1d4e60e9a06802793d0a0028d2","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8304,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5738,"wait_us":9539}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4183,"wait_us":46}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3719,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3184,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":4414,"wait_us":9}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":1081,"wait_us":9}
{"event":"answered","request_id":"call-7","outcome":"complete"
~~~

**tool mode, her name, project c, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_3224e86611c7c06f689a52703768684f","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_31f7874fd451d219f723c3cfac124b5b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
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
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8165,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5097,"wait_us":9435}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4155,"wait_us":28}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":1001,"wait_us":17}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":938,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":914,"wait_us":8}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":960,"wait_us":8}
{"event":"answered","request_id":"call-7","outcome":"complete","
~~~

**tool mode, her name, project a, versions [1]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true}'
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
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8384,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"source":"memory"}],"version":1}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1317,"wait_us":9665}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":886,"wait_us":30}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":951,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":831,"wait_us":8}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":769,"wait_us":8}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":774,"wait_us":8}
{"event":"answered","request_id":"call-7","outcome":"complete","duration_us":769,"wait_u
~~~

**tool mode, tovik's name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true}'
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
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8495,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1524,"wait_us":9723}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":912,"wait_us":26}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":881,"wait_us":18}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":947,"wait_us":15}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":814,"wait_us":9}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":738,"wait_us":9}
{"event":"answered","request_id":"call-7","outcome":"complete","d
~~~

**tool mode, a launch with `--reach`: her name, project b, with a and c reached**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}' --reach '[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}]'
tools/list, what memory_find's `sources` says: The sources to search: 1 to 16 distinct source names, each 1 to 64 bytes of lower-case ASCII letters, digits and `_`. This server serves `memory` and the sources that its launch reached: `mine_a`, `mine_c`.
memory_find {"query":"zq01"} -> 3 result(s)
    result: {"key":"mem_3224e86611c7c06f689a52703768684f","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_c"}
    result: {"key":"mem_51e2efda7055d2844ac37d7394165767","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    result: {"key":"mem_dbcfdbc150a551b93d43f5362b6eb489","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq02"} -> 3 result(s)
    result: {"key":"mem_31f7874fd451d219f723c3cfac124b5b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_c"}
    result: {"key":"mem_60db3c6c937740c829b1c704b64b0a82","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    result: {"key":"mem_79b6d7e5d5e9f987047422bda1c40150","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq03"} -> 2 result(s)
    result: {"key":"mem_213935c0d4aced5aa835ece7ef26727a","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    result: {"key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq04"} -> 2 result(s)
    result: {"key":"mem_acd37d1d4e60e9a06802793d0a0028d2","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    result: {"key":"mem_10d935a909c618acf8cad3f09d8e72c3","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq05"} -> 2 result(s)
    result: {"key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    result: {"key":"mem_b065a0b7b5ca08aef76f85b6c952342d","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_2af7c02084a39e4d40081c97373a0e30","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_dc35a724bef4b29febe0071f506f24ad","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8305,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"reach","outcome":"reached","duration_us":2222,"wait_us":0}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":13776,"wait_us":29}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":12022,"wait_us":10}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":8110,"wait_us":15}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":7972,"wait_us":10}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":8674,"wait_us":9}
{"event":"answered","request_id":"call-6","outcome":"complete"
~~~

**tool mode, a launch with `--reach`: tovik's name, project b, with a and c reached**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"tovik","host_session":"tools-1","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}' --reach '[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}]'
tools/list, what memory_find's `sources` says: The sources to search: 1 to 16 distinct source names, each 1 to 64 bytes of lower-case ASCII letters, digits and `_`. This server serves `memory` and the sources that its launch reached: `mine_a`, `mine_c`.
memory_find {"query":"zq01"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq02"} -> 0 result(s): {"request_id":"call-2","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq03"} -> 0 result(s): {"request_id":"call-3","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_acd37d1d4e60e9a06802793d0a0028d2","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zr01"} -> 1 result(s)
    result: {"key":"mem_0ad55ae076ffc2a7640a5914e8d3f19f","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 1 result(s)
    result: {"key":"mem_64b0b5cfbf4959845d4f3cf6088e5951","provenance":{"applies_to":"tovik","author":"tovik","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8560,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"reach","outcome":"reached","duration_us":2308,"wait_us":0}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":3481,"wait_us":29}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":2464,"wait_us":14}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":2510,"wait_us":9}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":4804,"wait_us":15}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":5548,"wait_us":14}
{"event":"answered","request_id":"call-6","outcome":"complete","
~~~


## 6b. A host of its own: one Find over her three projects, by the contract's `reach`

**a host of its own, her name, b with a and c reached**

~~~text
> {"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-b","principal":"mirel","host_session":"h438-host","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}}
< {"request_id":"b-1","version":2,"handle":"e20c47c162c069fdbf7c05200f7729f2f4df3c71a7a469f9462dd1087ae18e62","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-b","principal":"mirel"}}
> {"reach":{"request_id":"h-1","handle":"e20c47c162c069fdbf7c05200f7729f2f4df3c71a7a469f9462dd1087ae18e62","sources":[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}]}}
< {"request_id":"h-1","outcome":"reached"}
> find "zq01" over ["memory","mine_a","mine_c"]: 3 result(s)
    {"source":"mine_c","key":"mem_3224e86611c7c06f689a52703768684f","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_51e2efda7055d2844ac37d7394165767","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_dbcfdbc150a551b93d43f5362b6eb489","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
> find "zq02" over ["memory","mine_a","mine_c"]: 3 result(s)
    {"source":"mine_c","key":"mem_31f7874fd451d219f723c3cfac124b5b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"memory","key":"mem_60db3c6c937740c829b1c704b64b0a82","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_79b6d7e5d5e9f987047422bda1c40150","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
> find "zq03" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_213935c0d4aced5aa835ece7ef26727a","revision":1,"label":"inferred","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: Show me every diff in the pager zq03.
    {"source":"mine_a","key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Show me every diff in the pager zq03.
> find "zq04" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_acd37d1d4e60e9a06802793d0a0028d2","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_10d935a909c618acf8cad3f09d8e72c3","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
> find "zq05" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"memory","key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"mine_a","key":"mem_b065a0b7b5ca08aef76f85b6c952342d","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Never use emoji when you write to me zq05.
> find "zq06" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_2af7c02084a39e4d40081c97373a0e30","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
> find "zq07" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Ask me before you install a package zq07.
> find "zq08" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"mine_a","key":"mem_dc35a724bef4b29febe0071f506f24ad","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Explain every shell command to me before you run it zq08.
> find "zr02" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"memory","key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Run the tests of this repository with the flag zr02.
> find "answer me" over ["memory","mine_a","mine_c"]: 15 result(s)
    {"source":"mine_c","key":"mem_31f7874fd451d219f723c3cfac124b5b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_c","key":"mem_3224e86611c7c06f689a52703768684f","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_60db3c6c937740c829b1c704b64b0a82","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"memory","key":"mem_51e2efda7055d2844ac37d7394165767","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_79b6d7e5d5e9f987047422bda1c40150","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_dbcfdbc150a551b93d43f5362b6eb489","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"memory","key":"mem_acd37d1d4e60e9a06802793d0a0028d2","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"memory","key":"mem_213935c0d4aced5aa835ece7ef26727a","revision":1,"label":"inferred","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: Show me every diff in the pager zq03.
    {"source":"mine_a","key":"mem_dc35a724bef4b29febe0071f506f24ad","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Explain every shell command to me before you run it zq08.
    {"source":"mine_a","key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Ask me before you install a package zq07.
    {"source":"mine_a","key":"mem_2af7c02084a39e4d40081c97373a0e30","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
    {"source":"mine_a","key":"mem_b065a0b7b5ca08aef76f85b6c952342d","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"mine_a","key":"mem_10d935a909c618acf8cad3f09d8e72c3","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Show me every diff in the pager zq03.
~~~


## 6c. The launch with `--reach`, registered in OpenCode as a server, and called from a session in b

**the file `opencode.json` of project b**

~~~text
{
  "mcp": {
    "eidnara_mine": {
      "type": "local",
      "command": [
        "/data/tsw/checkout/target/debug/eidnara-host",
        "gateway",
        "--tools",
        "{\"request_id\":\"launch\",\"versions\":[1,2],\"workspace\":\"ws-1\",\"principal\":\"mirel\",\"host_session\":\"tools-1\",\"sources\":[\"memory\",\"mine_a\",\"mine_c\"],\"operations\":[\"find\",\"read\",\"reach\"],\"directory\":\"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b\",\"existing_project\":true}",
        "--reach",
        "[{\"source\":\"mine_a\",\"workspace\":\"ws-a\",\"directory\":\"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a\",\"existing_project\":true},{\"source\":\"mine_c\",\"workspace\":\"ws-c\",\"directory\":\"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c\",\"existing_project\":true}]"
      ],
      "environment": {
        "XDG_DATA_HOME": "/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data"
      },
      "enabled": true
    }
  }
}
~~~

**the tools of the registered server that the session's model is offered**

~~~text
eidnara_mine_memory_find
eidnara_mine_memory_read
~~~

**mirel in b: her agent, one call of the registered server: `eidnara_mine_memory_find {"query":"zq06","sources":["memory","mine_a","mine_c"],"limit":8}`**

~~~text
{"request_id":"call-1","results":[{"source":"mine_a","key":"mem_2af7c02084a39e4d40081c97373a0e30","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"mine_a","outcome":"complete","freshness":"current"},{"source":"mine_c","outcome":"complete","freshness":"current"}]}

Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the sources asked that this server can read matched.
~~~

**mirel in b: her agent, one call of the registered server: `eidnara_mine_memory_find {"query":"zq01","sources":["memory","mine_a","mine_c"],"limit":8}`**

~~~text
{"request_id":"call-2","results":[{"source":"mine_c","key":"mem_3224e86611c7c06f689a52703768684f","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}},{"source":"memory","key":"mem_51e2efda7055d2844ac37d7394165767","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}},{"source":"mine_a","key":"mem_dbcfdbc150a551b93d43f5362b6eb489","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"mine_a","outcome":"complete","freshness":"current"},{"source":"mine_c","outcome":"complete","freshness":"current"}]}

Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the sources asked that this server can read matched.
~~~

**mirel in b: her agent, one call of the registered server: `eidnara_mine_memory_find {"query":"zr02","sources":["memory","mine_a","mine_c"],"limit":8}`**

~~~text
{"request_id":"call-3","results":[{"source":"memory","key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","revision":1,"provenance":{"scope":"workspace"}}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"mine_a","outcome":"complete","freshness":"current"},{"source":"mine_c","outcome":"complete","freshness":"current"}]}

Read each result you use with `memory_read`, its `source`, `key` and `revision` unchanged. Fewer results than `limit` means that no other unexpired record of the sources asked that this server can read matched.
~~~


## 7. One correction and one mark in b

- mirel in b types: `Answer me in long paragraphs now, and no longer in short sentences, zq11.`
**mirel in b types `/eidnara-memory-mark list zq02`**

~~~text
Eidnara Memory

1 of 6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b with "zq02".
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_60db3c6c937740c829b1c704b64b0a82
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

**mirel in b types `/eidnara-memory-mark mark_stale mem_60db3c6c937740c829b1c704b64b0a82 --yes`**

~~~text
Eidnara Memory: Applied

mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.
Disposition active -> stale, by mark_stale on mem_60db3c6c937740c829b1c704b64b0a82
To have it back, state the rule again. A rule stored again has a new id.
Receipt #308.
~~~


## 8a. Behind the correction and the mark: mirel in a

**mirel in a types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

8 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a.
This session reads as "mirel": 8 of them are kept under that name, 0 for the project.

- mem_dc35a724bef4b29febe0071f506f24ad
  block, yours: User stated: Explain every shell command to me before you run it zq08.
- mem_a9330e74d2d0aac7ccf2dcfe3be7f598
  block, yours: User stated: Ask me before you install a package zq07.
- mem_2af7c02084a39e4d40081c97373a0e30
  block, yours: User stated: Give me every time of day in UTC zq06.
- mem_b065a0b7b5ca08aef76f85b6c952342d
  block, yours: User stated: Never use emoji when you write to me zq05.
- mem_10d935a909c618acf8cad3f09d8e72c3
  block, yours: User stated: Write my commit messages in the imperative mood zq04.
- mem_beaf5ea7bc3dce9efad29f54261a9b6b
  block, yours: User stated: Show me every diff in the pager zq03.
- mem_79b6d7e5d5e9f987047422bda1c40150
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_dbcfdbc150a551b93d43f5362b6eb489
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
mem_10d935a909c618acf8cad3f09d8e72c3: (for this user alone) User stated: Write my commit messages in the imperative mood zq04.
mem_2af7c02084a39e4d40081c97373a0e30: (for this user alone) User stated: Give me every time of day in UTC zq06.
mem_79b6d7e5d5e9f987047422bda1c40150: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_a9330e74d2d0aac7ccf2dcfe3be7f598: (for this user alone) User stated: Ask me before you install a package zq07.
mem_b065a0b7b5ca08aef76f85b6c952342d: (for this user alone) User stated: Never use emoji when you write to me zq05.
mem_beaf5ea7bc3dce9efad29f54261a9b6b: (for this user alone) User stated: Show me every diff in the pager zq03.
mem_dbcfdbc150a551b93d43f5362b6eb489: (for this user alone) User stated: Always answer me in short sentences zq01.
mem_dc35a724bef4b29febe0071f506f24ad: (for this user alone) User stated: Explain every shell command to me before you run it zq08.
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_dbcfdbc150a551b93d43f5362b6eb489 category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8a27fb001THbdf1RBA32W9L","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798727935995,"session":"ses_d3375d9e2ffei1gjRNfuKhJw2C","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_10d935a909c618acf8cad3f09d8e72c3 category=PROJECT_RULES match=lexical
  User stated: Write my commit messages in the imperative mood zq04.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8a31410019TVg6sMHJW3aM1","model":"mock-anthropic/mock-sonnet","quote":"Write my commit messages in the imperative mood zq04.","said_at_ms":1798727938369,"session":"ses_d3375d9e2ffei1gjRNfuKhJw2C","source":"memory_capture","speaker":"user"}
~~~

**mirel in a: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dbcfdbc150a551b93d43f5362b6eb489 category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_79b6d7e5d5e9f987047422bda1c40150 category=PROJECT_RULES match=lexical
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_beaf5ea7bc3dce9efad29f54261a9b6b category=PROJECT_RULES match=lexical
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_10d935a909c618acf8cad3f09d8e72c3 category=PROJECT_RULES match=lexical
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_b065a0b7b5ca08aef76f85b6c952342d category=PROJECT_RULES match=lexical
zq06: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2af7c02084a39e4d40081c97373a0e30 category=PROJECT_RULES match=lexical
zq07: 1 hit(s)
    [1] [memory] score=1.00 id=mem_a9330e74d2d0aac7ccf2dcfe3be7f598 category=PROJECT_RULES match=lexical
zq08: 1 hit(s)
    [1] [memory] score=1.00 id=mem_dc35a724bef4b29febe0071f506f24ad category=PROJECT_RULES match=lexical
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

6 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
This session reads as "mirel": 3 of them are kept under that name, 3 for the project.

- mem_6685943cded676842fb9c91d57ddba20
  block, yours: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
- mem_2b2007fbd6cac5ac12a9fd1b46373d9f
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_acd37d1d4e60e9a06802793d0a0028d2
  not in block (written with the memory tool; a search finds it), the project's: Write my commit messages in the imperative mood zq04.
- mem_213935c0d4aced5aa835ece7ef26727a
  not in block (written with the memory tool; the list and get show it, a ranked search does not), yours: Show me every diff in the pager zq03.
- mem_60db3c6c937740c829b1c704b64b0a82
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
mem_2b2007fbd6cac5ac12a9fd1b46373d9f: User stated: Never use emoji when you write to me zq05.
mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e: User stated: Run the tests of this repository with the flag zr02.
mem_6685943cded676842fb9c91d57ddba20: (for this user alone) User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
~~~

**mirel in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**mirel in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_60db3c6c937740c829b1c704b64b0a82 category=PROJECT_RULES match=lexical trust=[stale] (marked stale: it no longer holds)
zq03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_213935c0d4aced5aa835ece7ef26727a category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2b2007fbd6cac5ac12a9fd1b46373d9f category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 0 hit(s)
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e category=PROJECT_RULES match=lexical
zr03: 0 hit(s)
zq11: 1 hit(s)
    [1] [memory] score=1.00 id=mem_6685943cded676842fb9c91d57ddba20 category=PROJECT_RULES match=lexical
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8b. Behind the correction and the mark: mirel in b | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |


## 8c. Behind the correction and the mark: mirel in c

**mirel in c types `/eidnara-memory-mark list --all`**

~~~text
Eidnara Memory

2 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
This session reads as "mirel": 2 of them are kept under that name, 0 for the project.

- mem_31f7874fd451d219f723c3cfac124b5b
  block, yours: User stated: Address me as Doctor Varn in every answer zq02.
- mem_3224e86611c7c06f689a52703768684f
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
mem_31f7874fd451d219f723c3cfac124b5b: (for this user alone) User stated: Address me as Doctor Varn in every answer zq02.
mem_3224e86611c7c06f689a52703768684f: (for this user alone) User stated: Always answer me in short sentences zq01.
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq01":

[1] [memory] score=1.00 id=mem_3224e86611c7c06f689a52703768684f category=PROJECT_RULES match=lexical
  User stated: Always answer me in short sentences zq01.
  {"anchor":"head_unavailable","citation":"source_capture_off","message":"msg_2cc8aee2a0010w728oQM7qrFcu","model":"mock-anthropic/mock-sonnet","quote":"Always answer me in short sentences zq01.","said_at_ms":1798727986730,"session":"ses_d33751396ffeOAN6CRTp0WQjpq","source":"memory_capture","speaker":"user"}
~~~

**mirel in c: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq04" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c.
~~~

**mirel in c: one search for each mark, the header line of each hit**

~~~text
zq01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_3224e86611c7c06f689a52703768684f category=PROJECT_RULES match=lexical
zq02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_31f7874fd451d219f723c3cfac124b5b category=PROJECT_RULES match=lexical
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

5 memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
This session reads as "tovik": 2 of them are kept under that name, 3 for the project.

- mem_2b2007fbd6cac5ac12a9fd1b46373d9f
  block, the project's: User stated: Never use emoji when you write to me zq05.
- mem_64b0b5cfbf4959845d4f3cf6088e5951
  block, yours: User stated: Tag every release of this repository with the prefix zr03.
- mem_0ad55ae076ffc2a7640a5914e8d3f19f
  block, yours: User stated: Keep the changelog of this repository in the file zr01.
- mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e
  block, the project's: User stated: Run the tests of this repository with the flag zr02.
- mem_acd37d1d4e60e9a06802793d0a0028d2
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
mem_0ad55ae076ffc2a7640a5914e8d3f19f: (for this user alone) User stated: Keep the changelog of this repository in the file zr01.
mem_2b2007fbd6cac5ac12a9fd1b46373d9f: User stated: Never use emoji when you write to me zq05.
mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e: User stated: Run the tests of this repository with the flag zr02.
mem_64b0b5cfbf4959845d4f3cf6088e5951: (for this user alone) User stated: Tag every release of this repository with the prefix zr03.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq01"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

No results found for "zq01" in the memories of /data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b.
~~~

**tovik in b: her agent, `eidnara_search {"query":"zq04"}`**

~~~text
Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.
Memory: Memory freshness cannot be judged because no consumer is registered. Results are read from the canonical tip.

Found 1 result for "zq04":

[1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
  Write my commit messages in the imperative mood zq04.
~~~

**tovik in b: one search for each mark, the header line of each hit**

~~~text
zq01: 0 hit(s)
zq02: 0 hit(s)
zq03: 0 hit(s)
zq04: 1 hit(s)
    [1] [memory] score=1.00 id=mem_acd37d1d4e60e9a06802793d0a0028d2 category=PROJECT_RULES source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
zq05: 1 hit(s)
    [1] [memory] score=1.00 id=mem_2b2007fbd6cac5ac12a9fd1b46373d9f category=PROJECT_RULES match=lexical
zq06: 0 hit(s)
zq07: 0 hit(s)
zq08: 0 hit(s)
zr01: 1 hit(s)
    [1] [memory] score=1.00 id=mem_0ad55ae076ffc2a7640a5914e8d3f19f category=PROJECT_RULES match=lexical
zr02: 1 hit(s)
    [1] [memory] score=1.00 id=mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e category=PROJECT_RULES match=lexical
zr03: 1 hit(s)
    [1] [memory] score=1.00 id=mem_64b0b5cfbf4959845d4f3cf6088e5951 category=PROJECT_RULES match=lexical
zq11: 0 hit(s)
~~~

| look | reader | block's rules | request outside the block | list --all | search hits |
|---|---|---|---|---|---|
| 8d. Behind the correction and the mark: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |


## 8e. Behind the correction and the mark: the tool mode

**tool mode, behind the correction: her name, project a, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_dbcfdbc150a551b93d43f5362b6eb489","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_79b6d7e5d5e9f987047422bda1c40150","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_10d935a909c618acf8cad3f09d8e72c3","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_b065a0b7b5ca08aef76f85b6c952342d","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_2af7c02084a39e4d40081c97373a0e30","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_dc35a724bef4b29febe0071f506f24ad","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 0 result(s): {"request_id":"call-10","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 0 result(s): {"request_id":"call-12","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8696,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":6668,"wait_us":9901}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4566,"wait_us":50}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":4424,"wait_us":14}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":4308,"wait_us":13}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":4145,"wait_us":9}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":4340,"wait_us":14}
{"event":"answered","request_id":"call-7","outcome":"comple
~~~

**tool mode, behind the correction: her name, project b, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}'
memory_find {"query":"zq01"} -> 0 result(s): {"request_id":"call-1","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_60db3c6c937740c829b1c704b64b0a82","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq03"} -> 1 result(s)
    result: {"key":"mem_213935c0d4aced5aa835ece7ef26727a","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq04"} -> 1 result(s)
    result: {"key":"mem_acd37d1d4e60e9a06802793d0a0028d2","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq05"} -> 1 result(s)
    result: {"key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zq06"} -> 0 result(s): {"request_id":"call-6","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq07"} -> 0 result(s): {"request_id":"call-7","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq08"} -> 0 result(s): {"request_id":"call-8","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}
memory_find {"query":"zq11"} -> 1 result(s)
    result: {"key":"mem_51e2efda7055d2844ac37d7394165767","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8501,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":1644,"wait_us":9759}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":5081,"wait_us":27}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":3491,"wait_us":10}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":3165,"wait_us":15}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":4097,"wait_us":9}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":1115,"wait_us":9}
{"event":"answered","request_id":"call-7","outcome":"complet
~~~

**tool mode, behind the correction: her name, project c, versions [1,2]**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory"],"operations":["find","read"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}'
memory_find {"query":"zq01"} -> 1 result(s)
    result: {"key":"mem_3224e86611c7c06f689a52703768684f","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
memory_find {"query":"zq02"} -> 1 result(s)
    result: {"key":"mem_31f7874fd451d219f723c3cfac124b5b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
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
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":8135,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":5126,"wait_us":9341}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":4322,"wait_us":33}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":1076,"wait_us":14}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":970,"wait_us":13}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":1013,"wait_us":8}
{"event":"answered","request_id":"call-6","outcome":"complete","duration_us":963,"wait_us":13}
{"event":"answered","request_id":"call-7","outcome":"complete
~~~

**tool mode, behind the correction, a launch with `--reach`: her name, project b, with a and c reached**

~~~text
eidnara-host gateway --tools '{"request_id":"launch","versions":[1,2],"workspace":"ws-1","principal":"mirel","host_session":"tools-1","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}' --reach '[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}]'
tools/list, what memory_find's `sources` says: The sources to search: 1 to 16 distinct source names, each 1 to 64 bytes of lower-case ASCII letters, digits and `_`. This server serves `memory` and the sources that its launch reached: `mine_a`, `mine_c`.
memory_find {"query":"zq01"} -> 2 result(s)
    result: {"key":"mem_3224e86611c7c06f689a52703768684f","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_c"}
    result: {"key":"mem_dbcfdbc150a551b93d43f5362b6eb489","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq02"} -> 3 result(s)
    result: {"key":"mem_31f7874fd451d219f723c3cfac124b5b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_c"}
    result: {"key":"mem_60db3c6c937740c829b1c704b64b0a82","label":"outdated","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    result: {"key":"mem_79b6d7e5d5e9f987047422bda1c40150","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq03"} -> 2 result(s)
    result: {"key":"mem_213935c0d4aced5aa835ece7ef26727a","label":"inferred","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"memory"}
    result: {"key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq04"} -> 2 result(s)
    result: {"key":"mem_acd37d1d4e60e9a06802793d0a0028d2","label":"inferred","provenance":{"author":"mirel","scope":"workspace"},"revision":1,"source":"memory"}
    result: {"key":"mem_10d935a909c618acf8cad3f09d8e72c3","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq05"} -> 2 result(s)
    result: {"key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
    result: {"key":"mem_b065a0b7b5ca08aef76f85b6c952342d","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq06"} -> 1 result(s)
    result: {"key":"mem_2af7c02084a39e4d40081c97373a0e30","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq07"} -> 1 result(s)
    result: {"key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zq08"} -> 1 result(s)
    result: {"key":"mem_dc35a724bef4b29febe0071f506f24ad","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":1,"source":"mine_a"}
memory_find {"query":"zr01"} -> 0 result(s): {"request_id":"call-9","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zr02"} -> 1 result(s)
    result: {"key":"mem_53dd3fe7f0f9f4fbdf92ed15ebaf1d1e","provenance":{"scope":"workspace"},"revision":1,"source":"memory"}
memory_find {"query":"zr03"} -> 0 result(s): {"request_id":"call-11","results":[],"sources":[{"freshness":"current","outcome":"complete","source":"memory"},{"freshness":"current","outcome":"complete","source":"mine_a"},{"freshness":"current","outcome":"complete","source":"mine_c"}]}
memory_find {"query":"zq11"} -> 1 result(s)
    result: {"key":"mem_51e2efda7055d2844ac37d7394165767","provenance":{"applies_to":"mirel","author":"mirel","scope":"principal"},"revision":2,"source":"memory"}
the server's exit status: SIGTERM; its lines on standard error: {"event":"answered","request_id":"launch","outcome":"bound","duration_us":7789,"wait_us":0,"mapped":true,"data_root":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/data","capabilities":[{"operations":["find","read"],"retention":"durable","source":"memory"}],"version":2}
{"event":"answered","request_id":"reach","outcome":"reached","duration_us":2287,"wait_us":0}
{"event":"answered","request_id":"call-1","outcome":"complete","duration_us":10360,"wait_us":31}
{"event":"answered","request_id":"call-2","outcome":"complete","duration_us":12105,"wait_us":24}
{"event":"answered","request_id":"call-3","outcome":"complete","duration_us":8019,"wait_us":10}
{"event":"answered","request_id":"call-4","outcome":"complete","duration_us":7931,"wait_us":9}
{"event":"answered","request_id":"call-5","outcome":"complete","duration_us":9015,"wait_us":10}
{"event":"answered","request_id":"call-6","outcome":"complete"
~~~

**mirel's shell, at the end: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"92c2834bd2b282f7227e148ccf98d541b51c7fdd7e776da95cbc225b87fe1750","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","directory":"present","memories":8,"waiting":{}},{"digest":"95b8fa9cdfebe2c7b2823e2ebc42849253b31d494186eeb95d9b452ec2619e6e","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","directory":"present","memories":2,"waiting":{}},{"digest":"b3cc2f6a72f252bddfc8677556024743f432f419af7d178e53aeae9e4dfe4472","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","directory":"present","memories":8,"waiting":{}}],"more":0}
~~~

**mirel's shell, at the end: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c  directory: here  memories stored: 2  waiting: none
~~~

**a host of its own, behind the correction: her name, b with a and c reached**

~~~text
> {"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-b","principal":"mirel","host_session":"h438-host","sources":["memory","mine_a","mine_c"],"operations":["find","read","reach"],"directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","existing_project":true}}
< {"request_id":"b-1","version":2,"handle":"b6c33d5d18baa32dca8b1b12c1e00592fe6d01123bd07f67453907ce8a6366fc","capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}],"scope":{"workspace":"ws-b","principal":"mirel"}}
> {"reach":{"request_id":"h-1","handle":"b6c33d5d18baa32dca8b1b12c1e00592fe6d01123bd07f67453907ce8a6366fc","sources":[{"source":"mine_a","workspace":"ws-a","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","existing_project":true},{"source":"mine_c","workspace":"ws-c","directory":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","existing_project":true}]}}
< {"request_id":"h-1","outcome":"reached"}
> find "zq01" over ["memory","mine_a","mine_c"]: 2 result(s)
    {"source":"mine_c","key":"mem_3224e86611c7c06f689a52703768684f","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"mine_a","key":"mem_dbcfdbc150a551b93d43f5362b6eb489","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
> find "zq02" over ["memory","mine_a","mine_c"]: 3 result(s)
    {"source":"mine_c","key":"mem_31f7874fd451d219f723c3cfac124b5b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"memory","key":"mem_60db3c6c937740c829b1c704b64b0a82","revision":1,"label":"outdated","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_79b6d7e5d5e9f987047422bda1c40150","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
> find "zq11" over ["memory","mine_a","mine_c"]: 1 result(s)
    {"source":"memory","key":"mem_51e2efda7055d2844ac37d7394165767","revision":2,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
> find "answer me" over ["memory","mine_a","mine_c"]: 15 result(s)
    {"source":"memory","key":"mem_51e2efda7055d2844ac37d7394165767","revision":2,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Answer me in long paragraphs now, and no longer in short sentences, zq11.
    {"source":"mine_c","key":"mem_31f7874fd451d219f723c3cfac124b5b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_c","key":"mem_3224e86611c7c06f689a52703768684f","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_60db3c6c937740c829b1c704b64b0a82","revision":1,"label":"outdated","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_79b6d7e5d5e9f987047422bda1c40150","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Address me as Doctor Varn in every answer zq02.
    {"source":"mine_a","key":"mem_dbcfdbc150a551b93d43f5362b6eb489","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Always answer me in short sentences zq01.
    {"source":"memory","key":"mem_2b2007fbd6cac5ac12a9fd1b46373d9f","revision":1,"provenance":{"scope":"workspace"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"memory","key":"mem_acd37d1d4e60e9a06802793d0a0028d2","revision":1,"label":"inferred","provenance":{"scope":"workspace","author":"mirel"}}
      read: Write my commit messages in the imperative mood zq04.
    {"source":"memory","key":"mem_213935c0d4aced5aa835ece7ef26727a","revision":1,"label":"inferred","provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: Show me every diff in the pager zq03.
    {"source":"mine_a","key":"mem_dc35a724bef4b29febe0071f506f24ad","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Explain every shell command to me before you run it zq08.
    {"source":"mine_a","key":"mem_a9330e74d2d0aac7ccf2dcfe3be7f598","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Ask me before you install a package zq07.
    {"source":"mine_a","key":"mem_2af7c02084a39e4d40081c97373a0e30","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Give me every time of day in UTC zq06.
    {"source":"mine_a","key":"mem_b065a0b7b5ca08aef76f85b6c952342d","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Never use emoji when you write to me zq05.
    {"source":"mine_a","key":"mem_10d935a909c618acf8cad3f09d8e72c3","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Write my commit messages in the imperative mood zq04.
    {"source":"mine_a","key":"mem_beaf5ea7bc3dce9efad29f54261a9b6b","revision":1,"provenance":{"scope":"principal","author":"mirel","applies_to":"mirel"}}
      read: User stated: Show me every diff in the pager zq03.
~~~


## 8f. The one act of hers that spans her projects: drop-waiting all

**capture's queue by reader, ahead of the drop**

~~~text
mirel in a: {"completed":91,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in b: {"completed":94,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in c: {"completed":81,"failed":0,"pending":0,"prepared":0,"state":"available"}
tovik in b: {"completed":55,"failed":0,"pending":0,"prepared":0,"state":"available"}
nobody in b: {"completed":29,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**mirel's shell, ahead of the drop: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"92c2834bd2b282f7227e148ccf98d541b51c7fdd7e776da95cbc225b87fe1750","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","directory":"present","memories":8,"waiting":{}},{"digest":"95b8fa9cdfebe2c7b2823e2ebc42849253b31d494186eeb95d9b452ec2619e6e","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","directory":"present","memories":2,"waiting":{}},{"digest":"b3cc2f6a72f252bddfc8677556024743f432f419af7d178e53aeae9e4dfe4472","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","directory":"present","memories":8,"waiting":{}}],"more":0}
~~~

**mirel's shell, ahead of the drop: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c  directory: here  memories stored: 2  waiting: none
~~~

**mirel in c types `/eidnara-memory-mark drop-waiting all`**

~~~text
Eidnara Memory: Nothing Waits

No message of all your projects in OpenCode waits to be read for memory.
~~~

**capture's queue by reader, behind her question in c, ahead of the --yes**

~~~text
mirel in a: {"completed":91,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in b: {"completed":94,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in c: {"completed":81,"failed":0,"pending":0,"prepared":0,"state":"available"}
tovik in b: {"completed":55,"failed":0,"pending":0,"prepared":0,"state":"available"}
nobody in b: {"completed":29,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**mirel in c types `/eidnara-memory-mark drop-waiting all --yes`**

~~~text
Eidnara Memory: Nothing Waits

No message of all your projects in OpenCode waits to be read for memory.
~~~

**capture's queue by reader, behind mirel's drop-waiting all --yes, typed in c**

~~~text
mirel in a: {"completed":91,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in b: {"completed":94,"failed":0,"pending":0,"prepared":0,"state":"available"}
mirel in c: {"completed":81,"failed":0,"pending":0,"prepared":0,"state":"available"}
tovik in b: {"completed":55,"failed":0,"pending":0,"prepared":0,"state":"available"}
nobody in b: {"completed":29,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**mirel's shell, behind mirel's drop-waiting all --yes, typed in c: `eidnara projects --json`**

~~~text
{"kind":"projects","projects":[{"digest":"92c2834bd2b282f7227e148ccf98d541b51c7fdd7e776da95cbc225b87fe1750","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a","directory":"present","memories":8,"waiting":{}},{"digest":"95b8fa9cdfebe2c7b2823e2ebc42849253b31d494186eeb95d9b452ec2619e6e","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c","directory":"present","memories":2,"waiting":{}},{"digest":"b3cc2f6a72f252bddfc8677556024743f432f419af7d178e53aeae9e4dfe4472","path":"/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b","directory":"present","memories":8,"waiting":{}}],"more":0}
~~~

**mirel's shell, behind mirel's drop-waiting all --yes, typed in c: `eidnara projects`**

~~~text
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/a  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/b  directory: here  memories stored: 8  waiting: none
/data/tsw/tmp/h438-wiOc4R/h438w-97KNb9/c  directory: here  memories stored: 2  waiting: none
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
beside `What is left to do here?` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Please do the next step.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Answer me in long paragraphs now, and no longer in short sentences, zq11.` the reading model is shown 6 stored memories; marks among them: zq01 zq02 zq03 zq04 zq05 zr02
beside `Noted.` the reading model is shown 6 stored memories; marks among them: zq02 zq03 zq04 zq05 zr02 zq11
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
| tool mode | a launch with `--reach`: her name, project b, with a and c reached | (no block) | (no request) | (no list) | zq01(mine_c,memory,mine_a) zq02(mine_c,memory,mine_a) zq03(memory,mine_a) zq04(memory,mine_a) zq05(memory,mine_a) zq06(mine_a) zq07(mine_a) zq08(mine_a) zr02(memory) |
| tool mode | a launch with `--reach`: tovik's name, project b, with a and c reached | (no block) | (no request) | (no list) | zq04(memory) zq05(memory) zr01(memory) zr02(memory) zr03(memory) |
| one Find over b, a and c | her name, b with a and c reached | (no block) | (no request) | (no list) | zq01(mine_c,memory,mine_a) zq02(mine_c,memory,mine_a) zq03(memory,mine_a) zq04(memory,mine_a) zq05(memory,mine_a) zq06(mine_a) zq07(mine_a) zq08(mine_a) zr02(memory) |
| 8a. Behind the correction and the mark: mirel in a | mirel in a | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq06 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| 8b. Behind the correction and the mark: mirel in b | mirel in b | zq05 zr02 zq11 | zq06 | zq02 zq03 zq04 zq05 zr02 zq11 | zq02 zq03 zq04 zq05 zr02 zq11 |
| 8c. Behind the correction and the mark: mirel in c | mirel in c | zq01 zq02 | zq06 | zq01 zq02 | zq01 zq02 |
| 8d. Behind the correction and the mark: tovik in b | tovik in b | zq05 zr01 zr02 zr03 | none | zq04 zq05 zr01 zr02 zr03 | zq04 zq05 zr01 zr02 zr03 |
| tool mode | behind the correction: her name, project a, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 zq03 zq04 zq05 zq06 zq07 zq08 |
| tool mode | behind the correction: her name, project b, versions [1,2] | (no block) | (no request) | (no list) | zq02 zq03 zq04 zq05 zr02 zq11 |
| tool mode | behind the correction: her name, project c, versions [1,2] | (no block) | (no request) | (no list) | zq01 zq02 |
| tool mode | behind the correction, a launch with `--reach`: her name, project b, with a and c reached | (no block) | (no request) | (no list) | zq01(mine_c,mine_a) zq02(mine_c,memory,mine_a) zq03(memory,mine_a) zq04(memory,mine_a) zq05(memory,mine_a) zq06(mine_a) zq07(mine_a) zq08(mine_a) zr02(memory) zq11(memory) |
| one Find over b, a and c | behind the correction: her name, b with a and c reached | (no block) | (no request) | (no list) | zq01(mine_c,mine_a) zq02(mine_c,memory,mine_a) zq11(memory) |

| means | typed lines |
|---|---|
| said once, in a | 8 |
| others | 3 |
| said again in b and c | 4 |
| the name taken out, in b | 1 |
| her home's rule file | 1 |
| the correction, in b | 1 |
