# h467: the name that did not take, Pi, 2026-12-31T19:31:00.092Z

# Form ok: control: "principal": "mirel" in the user file

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "mirel"
~~~

**shown at the start, before anything is typed**

~~~text
(nothing)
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:31 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-ok
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-ok has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq11mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:31 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-ok
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:31 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-ok, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_e84958a4c47a3458a4480d930d766d60
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq11mk.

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

**Pi's standard error, its end**

~~~text
(empty)
~~~

**the plugin's log, its lines on a name or the configuration**

~~~text
(no such line)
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-ok/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-ok. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745461836-74t0a4/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:31:16.479Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
│
●  INFO Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 7 / WARN 0 / FAIL 0
│
└  Doctor complete


--- standard error ---

--- exit 0
~~~

**one row as the daemon answers it, cut**

~~~text
{"decision":{"decision_kind":"PROJECT_RULES","payload":{"applies_to":"mirel","author":"mirel","rationale":"{\"anchor\":\"head_unavailable\",\"citation\":\"source_capture_off\",\"message\":\"d57c77fa\",\"model\":\"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0\",\"quote\":\"Answer me in short plain sentences without emoji, marked zq11mk.\",\"said_at_ms\":1798745470163,\"session\":\"01a2cd95-9688-758b-b734-5db47d41f7ea\",\"source\":\"memory_capture\",\"speaker\":\"user\"}","summary":"User stated: Answer me in short plain sentences without emoji, marked zq11mk."}},"labeled":false,"object":{"created_commit_seq":1,"domain_id":"memory","invalidated_commit_seq":null,"object_id":"mem_e84958a4c47a3458a4480d930d766d60","object_kind":"decision","sensitivity":"normal","source_id":"memory_capture","source_kind":"assistant","source_revision":1,"superseded_by":null},"scope_id":"project:4110f45398ed83f80fc23f762c4519dbc2d0bf62264919bda3cd33ad216de815:principal:503b3b99a464bcfde5c680b44680a114fe2fbe50372d43d09c6c24b7c2c61a14","token":{"known_as_of":2,"object_id":"mem_e84958a4c47a3458a4480d930d766d60"},"visibility":"visible"}
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq11mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq11mk: mem_e84958a4 visible User stated: Answer me in short plain sentences without emoji, marked zq11mk.
a route of "bren" reads 0 row(s), 0 with zq11mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form none: control: no name written anywhere

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
(nothing)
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-none
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-none has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq12mk.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-none
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:31 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-none, page 1 of 1.

- mem_39d5ffa06a31406bc994412d81e1a937
  block: User stated: Answer me in short plain sentences without emoji, marked zq12mk.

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
(no such line)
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745479160-d0u9xd/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745479160-d0u9xd/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745479160-d0u9xd/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-none/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-none. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: none. A session that starts now keeps what you state for the project.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745479160-d0u9xd/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:31:33.744Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
│
●  INFO Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 7 / WARN 0 / FAIL 0
│
└  Doctor complete


--- standard error ---

--- exit 0
~~~

**the store, read under each name**

~~~text
a route of no name reads 1 row(s), 1 with zq12mk: mem_39d5ffa0 visible User stated: Answer me in short plain sentences without emoji, marked zq12mk.
a route of "mirel" reads 1 row(s), 1 with zq12mk: mem_39d5ffa0 visible User stated: Answer me in short plain sentences without emoji, marked zq12mk.
a route of "bren" reads 1 row(s), 1 with zq12mk: mem_39d5ffa0 visible User stated: Answer me in short plain sentences without emoji, marked zq12mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq12mk: mem_39d5ffa06a31406bc994412d81e1a937: User stated: Answer me in short plain sentences without emoji, marked zq12mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq12mk: mem_39d5ffa06a31406bc994412d81e1a937: User stated: Answer me in short plain sentences without emoji, marked zq12mk.
(block of 485 bytes)
~~~


# Form json-beside-jsonc: the key in eidnara/eidnara.json while an eidnara.jsonc with no name stands beside it

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-json-beside-jsonc
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-json-beside-jsonc has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-json-beside-jsonc
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:31 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-json-beside-jsonc, page 1 of 1.

- mem_5985c9ed695d268cfba5963075d54ec4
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
[2026-12-31T19:31:40.757Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-json-beside-jsonc/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-json-beside-jsonc. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: none. A session that starts now keeps what you state for the project.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745500029-laxbzo/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:31:54.615Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq14mk: mem_5985c9ed visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "mirel" reads 1 row(s), 1 with zq14mk: mem_5985c9ed visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "bren" reads 1 row(s), 1 with zq14mk: mem_5985c9ed visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq14mk: mem_5985c9ed695d268cfba5963075d54ec4: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq14mk: mem_5985c9ed695d268cfba5963075d54ec4: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~


# Form env-space: "principal": "{env:H467_NAME}", the variable two spaces

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{env:H467_NAME}"
~~~

**shown at the start, before anything is typed**

~~~text
(nothing)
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

Name:    (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:32 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-env-space
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-env-space has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "  ".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq28mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as   : {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {env:H467_NAME}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name:    (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:32 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-env-space
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:31 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-env-space, page 1 of 1.
This session reads as "  ": 1 of them are kept under that name, 0 for the project.

- mem_15d6d3b158c6c0d1051569c085f9643e
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq28mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "  ", for the sessions of this project that name it. A mark changes it for them alone.
"the project's": kept for every session of this project, whatever name it has. A mark changes it for all of them.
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
(no such line)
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-env-space/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-E4VXwH/p-env-space. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "  " (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745520906-njlf7y/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:32:15.496Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
│
●  INFO Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 7 / WARN 0 / FAIL 0
│
└  Doctor complete


--- standard error ---

--- exit 0
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq28mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq28mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq28mk: (nothing)
a route of "  " reads 1 row(s), 1 with zq28mk: mem_15d6d3b1 visible User stated: Answer me in short plain sentences without emoji, marked zq28mk.
a route of "{env:H467_NAME}" reads 0 row(s), 0 with zq28mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# done

