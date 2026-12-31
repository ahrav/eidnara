# h467: the name that did not take, Pi, 2026-12-31T19:19:09.203Z

# Form project-file: the key in the project's .eidnara/eidnara.jsonc: {"principal": "mirel"}

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person). No name is in force, so what you state is stored as the project's.
~~~

**the footer's status at the start**

~~~text
[setStatus] {"statusKey":"eidnara-capture"}
[setStatus] {"statusKey":"eidnara-capture"}
~~~

**/eidnara-status**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

Name: none

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq13mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status, behind the sentence**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 0.0% · 0 / 15 tok
- Reasoning is excluded from both terms.

Name: none

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:19 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file, page 1 of 1.

- mem_631ca33d1f300a56330075807cf487a7
  block: User stated: Answer me in short plain sentences without emoji, marked zq13mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule, and `eidnara_search` returns them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
~~~

**Pi's standard error, its end**

~~~text
(empty)
~~~

**the plugin's log, its lines on a name or the configuration**

~~~text
[2026-12-31T19:19:11.658Z] [eidnara][pi] WARN config: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.pi/agent/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744750925-8ab8uu/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744750925-8ab8uu/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744750925-8ab8uu/config/eidnara/eidnara.jsonc
│
◆  PASS project eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file/.eidnara/eidnara.jsonc
│
▲  WARN [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744750925-8ab8uu/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:19:25.566Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
│
●  INFO Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 7 / WARN 1 / FAIL 0
│
└  Nothing failed, but 1 warning stands above. Look for WARN.


--- standard error ---

--- exit 0
~~~

**the store, read under each name**

~~~text
a route of no name reads 1 row(s), 1 with zq13mk: mem_631ca33d visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "mirel" reads 1 row(s), 1 with zq13mk: mem_631ca33d visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "bren" reads 1 row(s), 1 with zq13mk: mem_631ca33d visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq13mk: mem_631ca33d1f300a56330075807cf487a7: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq13mk: mem_631ca33d1f300a56330075807cf487a7: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~


## The way back for project-file

**act 1 and 2: the name written into the user's file, Pi started anew; shown at the start**

~~~text
(nothing)
~~~

**act 3: /eidnara-status, its line on a name**

~~~text
Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744750925-8ab8uu/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:19 PM) / **Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 2 messages from sessions here with no name set ("principal" in your eidnara.jsonc) still wait to be read for memory, the oldest since Dec 31, 2026, 7:19 PM. A long one counts as several. A session with a name does not read them. To have them read, take the name out, restart and open a session here; what comes of them is kept for the project.
~~~

**act 4: /eidnara-memory-mark list**

~~~text
1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file, page 1 of 1. / This session reads as "mirel": 0 of them are kept under that name, 1 for the project. / block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**act 5: /eidnara-memory-mark mark_stale mem_631ca33d1f300a56330075807cf487a7**

~~~text
[confirm] The memory, as the list shows it:
- mem_631ca33d1f300a56330075807cf487a7
  block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq13mk.

mark_stale on mem_631ca33d1f300a56330075807cf487a7 changes what is served (active -> stale):
- auto_inject: visible -> hidden
- auto_search: visible -> hidden
- explicit_search: visible -> labeled
This memory is kept for the project and not under the name "mirel": a mark on it holds for every session of this project, whatever name it has.
~~~

**act 6: /eidnara-memory-mark mark_stale mem_631ca33d1f300a56330075807cf487a7 --yes**

~~~text
(nothing was shown)
~~~

**act 7: the sentence typed once more; the capture queue of the session, read as mirel**

~~~text
{"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**her list behind it**

~~~text
2 memories of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file, page 1 of 1. / This session reads as "mirel": 1 of them are kept under that name, 1 for the project. / block, yours: User stated: Answer me in short plain sentences without emoji, marked zq13mk. / stale, not in block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**behind the mark and the sentence said again: the store, read under each name**

~~~text
a route of no name reads 1 row(s) with zq13mk: mem_631ca33d labeled User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of mirel reads 2 row(s) with zq13mk: mem_24d5d475 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk. | mem_631ca33d labeled User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of bren reads 1 row(s) with zq13mk: mem_631ca33d labeled User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**behind the mark and the sentence said again: the second person, a new session's first request and its list**

~~~text
0 line(s) with zq13mk: (none)
(block of 0 bytes)
its list: 1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file, page 1 of 1. / This session reads as "bren": 0 of them are kept under that name, 1 for the project. / stale, not in block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**behind the mark and the sentence said again: a session with no name, a new session's first request and its list**

~~~text
0 line(s) with zq13mk: (none)
(block of 0 bytes)
its list: 1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file, page 1 of 1. / stale, not in block: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**act 8: /eidnara-memory-mark explicit_reject mem_631ca33d1f300a56330075807cf487a7 --yes**

~~~text
(nothing was shown)
~~~

**her list behind it**

~~~text
1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file, page 1 of 1. / This session reads as "mirel": 1 of them are kept under that name, 0 for the project. / block, yours: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**behind the reject: the store, read under each name**

~~~text
a route of no name reads 0 row(s) with zq13mk: (none)
a route of mirel reads 1 row(s) with zq13mk: mem_24d5d475 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of bren reads 0 row(s) with zq13mk: (none)
~~~

**behind the reject: the second person, a new session's first request and its list**

~~~text
0 line(s) with zq13mk: (none)
(block of 0 bytes)
its list: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here. / This session reads as "bren".
~~~

**behind the reject: a session with no name, a new session's first request and its list**

~~~text
0 line(s) with zq13mk: (none)
(block of 0 bytes)
its list: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-project-file has no memory to list yet: 1 message waits to be read for memory, the oldest since Dec 31, 2026, 7:20 PM. /eidnara-status says why. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
~~~


# Form json-beside-jsonc: the key in eidnara/eidnara.json while an eidnara.jsonc with no name stands beside it

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
~~~

**the footer's status at the start**

~~~text
[setStatus] {"statusKey":"eidnara-capture"}
[setStatus] {"statusKey":"eidnara-capture"}
~~~

**/eidnara-status**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

Name: none

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq14mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status, behind the sentence**

~~~text
[notify] ## Eidnara Status

### Module Cache
- Usage: 0 tokens
- Boundary: absent
- Coverage ordinal: none
- HistorySegments: 0
- AWS credentials: unknown
- Context: 0 / 22.5k usable (0.0%) — window 30k − 7.5k output reserve [shared_upfront]

### Tail Hygiene
- Reclaimable / eligible: 0.0% · 0 / 15 tok
- Reasoning is excluded from both terms.

Name: none

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:19 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc, page 1 of 1.

- mem_2675538bbb241aed51271f5cf9cdc884
  block: User stated: Answer me in short plain sentences without emoji, marked zq14mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule, and `eidnara_search` returns them.
Find one by words of its text or by its id:
/eidnara-memory-mark list WORDS
Take one out of the block. You confirm it first, and it stays listed here:
/eidnara-memory-mark mark_stale ID
Hide one from every list and every search. Its text stays in the store; the README's section "Erasing one memory" says how to take the text out:
/eidnara-memory-mark explicit_reject ID
~~~

**Pi's standard error, its end**

~~~text
(empty)
~~~

**the plugin's log, its lines on a name or the configuration**

~~~text
[2026-12-31T19:20:24.845Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.pi/agent/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:20:38.704Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
│
●  INFO Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 6 / WARN 1 / FAIL 0
│
└  Nothing failed, but 1 warning stands above. Look for WARN.


--- standard error ---

--- exit 0
~~~

**the store, read under each name**

~~~text
a route of no name reads 1 row(s), 1 with zq14mk: mem_2675538b visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "mirel" reads 1 row(s), 1 with zq14mk: mem_2675538b visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "bren" reads 1 row(s), 1 with zq14mk: mem_2675538b visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq14mk: mem_2675538bbb241aed51271f5cf9cdc884: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq14mk: mem_2675538bbb241aed51271f5cf9cdc884: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~


## The way back for json-beside-jsonc

**act 1 and 2: the name written into the user's file, Pi started anew; shown at the start**

~~~text
(nothing)
~~~

**act 3: /eidnara-status, its line on a name**

~~~text
Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798744824118-0kqar6/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:20 PM) / **Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 2 messages from sessions here with no name set ("principal" in your eidnara.jsonc) still wait to be read for memory, the oldest since Dec 31, 2026, 7:20 PM. A long one counts as several. A session with a name does not read them. To have them read, take the name out, restart and open a session here; what comes of them is kept for the project.
~~~

**act 4: /eidnara-memory-mark list**

~~~text
1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc, page 1 of 1. / This session reads as "mirel": 0 of them are kept under that name, 1 for the project. / block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**act 5: /eidnara-memory-mark mark_stale mem_2675538bbb241aed51271f5cf9cdc884**

~~~text
[confirm] The memory, as the list shows it:
- mem_2675538bbb241aed51271f5cf9cdc884
  block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq14mk.

mark_stale on mem_2675538bbb241aed51271f5cf9cdc884 changes what is served (active -> stale):
- auto_inject: visible -> hidden
- auto_search: visible -> hidden
- explicit_search: visible -> labeled
This memory is kept for the project and not under the name "mirel": a mark on it holds for every session of this project, whatever name it has.
~~~

**act 6: /eidnara-memory-mark mark_stale mem_2675538bbb241aed51271f5cf9cdc884 --yes**

~~~text
(nothing was shown)
~~~

**act 7: the sentence typed once more; the capture queue of the session, read as mirel**

~~~text
{"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**her list behind it**

~~~text
2 memories of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc, page 1 of 1. / This session reads as "mirel": 1 of them are kept under that name, 1 for the project. / block, yours: User stated: Answer me in short plain sentences without emoji, marked zq14mk. / stale, not in block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**behind the mark and the sentence said again: the store, read under each name**

~~~text
a route of no name reads 1 row(s) with zq14mk: mem_2675538b labeled User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of mirel reads 2 row(s) with zq14mk: mem_a58338a2 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk. | mem_2675538b labeled User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of bren reads 1 row(s) with zq14mk: mem_2675538b labeled User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**behind the mark and the sentence said again: the second person, a new session's first request and its list**

~~~text
0 line(s) with zq14mk: (none)
(block of 0 bytes)
its list: 1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc, page 1 of 1. / This session reads as "bren": 0 of them are kept under that name, 1 for the project. / stale, not in block, the project's: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**behind the mark and the sentence said again: a session with no name, a new session's first request and its list**

~~~text
0 line(s) with zq14mk: (none)
(block of 0 bytes)
its list: 1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc, page 1 of 1. / stale, not in block: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**act 8: /eidnara-memory-mark explicit_reject mem_2675538bbb241aed51271f5cf9cdc884 --yes**

~~~text
(nothing was shown)
~~~

**her list behind it**

~~~text
1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc, page 1 of 1. / This session reads as "mirel": 1 of them are kept under that name, 0 for the project. / block, yours: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**behind the reject: the store, read under each name**

~~~text
a route of no name reads 0 row(s) with zq14mk: (none)
a route of mirel reads 1 row(s) with zq14mk: mem_a58338a2 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of bren reads 0 row(s) with zq14mk: (none)
~~~

**behind the reject: the second person, a new session's first request and its list**

~~~text
0 line(s) with zq14mk: (none)
(block of 0 bytes)
its list: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc has no memory to list yet: 1 message waits to be read for memory, the oldest since Dec 31, 2026, 7:21 PM. /eidnara-status says why. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here. / This session reads as "bren".
~~~

**behind the reject: a session with no name, a new session's first request and its list**

~~~text
0 line(s) with zq14mk: (none)
(block of 0 bytes)
its list: /data/tsw/tmp/h467.0O8N5U/t/h467-tgttvX/p-json-beside-jsonc has no memory to list yet: 1 message waits to be read for memory, the oldest since Dec 31, 2026, 7:21 PM. /eidnara-status says why. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
~~~


# done

