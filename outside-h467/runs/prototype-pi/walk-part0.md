# h467: the name that did not take, Pi, 2026-12-31T18:55:58.169Z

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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360195-njvxfu/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:56 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-ok
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-ok has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360195-njvxfu/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:56 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-ok
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-ok, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_e9020335f58a6b18359f7dc3f23b69ca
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360195-njvxfu/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360195-njvxfu/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360195-njvxfu/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-ok/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-ok. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360195-njvxfu/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:56:14.843Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
{"decision":{"decision_kind":"PROJECT_RULES","payload":{"applies_to":"mirel","author":"mirel","rationale":"{\"anchor\":\"head_unavailable\",\"citation\":\"source_capture_off\",\"message\":\"703e05bb\",\"model\":\"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0\",\"quote\":\"Answer me in short plain sentences without emoji, marked zq11mk.\",\"said_at_ms\":1798743368525,\"session\":\"01a2cd75-8507-737d-80c9-aa42f00bbea0\",\"source\":\"memory_capture\",\"speaker\":\"user\"}","summary":"User stated: Answer me in short plain sentences without emoji, marked zq11mk."}},"labeled":false,"object":{"created_commit_seq":1,"domain_id":"memory","invalidated_commit_seq":null,"object_id":"mem_e9020335f58a6b18359f7dc3f23b69ca","object_kind":"decision","sensitivity":"normal","source_id":"memory_capture","source_kind":"assistant","source_revision":1,"superseded_by":null},"scope_id":"project:16c6c7a583d61949dfff16287e223db8cfd1b4b854112dabb28679d456ff1539:principal:503b3b99a464bcfde5c680b44680a114fe2fbe50372d43d09c6c24b7c2c61a14","token":{"known_as_of":2,"object_id":"mem_e9020335f58a6b18359f7dc3f23b69ca"},"visibility":"visible"}
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq11mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq11mk: mem_e9020335 visible User stated: Answer me in short plain sentences without emoji, marked zq11mk.
a route of "bren" reads 0 row(s), 0 with zq11mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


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
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-project-file
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-project-file has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-project-file
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-project-file, page 1 of 1.

- mem_c2a62e9ad6760207291826887e425a44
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
[2026-12-31T18:56:18.262Z] [eidnara][pi] WARN config: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743377533-44dncb/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743377533-44dncb/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743377533-44dncb/config/eidnara/eidnara.jsonc
│
◆  PASS project eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-project-file/.eidnara/eidnara.jsonc
│
▲  WARN [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-project-file. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743377533-44dncb/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:56:32.119Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq13mk: mem_c2a62e9a visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "mirel" reads 1 row(s), 1 with zq13mk: mem_c2a62e9a visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "bren" reads 1 row(s), 1 with zq13mk: mem_c2a62e9a visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq13mk: mem_c2a62e9ad6760207291826887e425a44: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq13mk: mem_c2a62e9ad6760207291826887e425a44: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~


# Form json-beside-jsonc: the key in eidnara/eidnara.json while an eidnara.jsonc with no name stands beside it

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-json-beside-jsonc
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-json-beside-jsonc has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-json-beside-jsonc
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-json-beside-jsonc, page 1 of 1.

- mem_104bfcb78e0d0da89dedd1eb423d906e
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
[2026-12-31T18:56:39.125Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-json-beside-jsonc/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-json-beside-jsonc. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743398402-ai7nze/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:56:52.990Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq14mk: mem_104bfcb7 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "mirel" reads 1 row(s), 1 with zq14mk: mem_104bfcb7 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "bren" reads 1 row(s), 1 with zq14mk: mem_104bfcb7 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq14mk: mem_104bfcb78e0d0da89dedd1eb423d906e: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq14mk: mem_104bfcb78e0d0da89dedd1eb423d906e: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~


# Form home-config: the key in $HOME/.config/eidnara/eidnara.jsonc while XDG_CONFIG_HOME names another directory, whose file has no name

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/.config/eidnara/eidnara.jsonc writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-home-config
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-home-config has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq35mk.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-home-config
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-home-config, page 1 of 1.

- mem_8eac4efe461f723f3fafa89e63ffa4d2
  block: User stated: Answer me in short plain sentences without emoji, marked zq35mk.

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
[2026-12-31T18:56:59.993Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/.config/eidnara/eidnara.jsonc writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-home-config/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/.config/eidnara/eidnara.jsonc writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-home-config. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743419266-x6lb5d/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:57:13.854Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq35mk: mem_8eac4efe visible User stated: Answer me in short plain sentences without emoji, marked zq35mk.
a route of "mirel" reads 1 row(s), 1 with zq35mk: mem_8eac4efe visible User stated: Answer me in short plain sentences without emoji, marked zq35mk.
a route of "bren" reads 1 row(s), 1 with zq35mk: mem_8eac4efe visible User stated: Answer me in short plain sentences without emoji, marked zq35mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq35mk: mem_8eac4efe461f723f3fafa89e63ffa4d2: User stated: Answer me in short plain sentences without emoji, marked zq35mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq35mk: mem_8eac4efe461f723f3fafa89e63ffa4d2: User stated: Answer me in short plain sentences without emoji, marked zq35mk.
(block of 485 bytes)
~~~


# Form dollar-user: "principal": "$USER" (a shell's form), written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "$USER"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
~~~

**the footer's status at the start**

~~~text
(none)
~~~

**/eidnara-status**

~~~text
[entry system ] ""
~~~

**/eidnara-memory-mark list**

~~~text
(nothing was shown)
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq40mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as $USER: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status, behind the sentence**

~~~text
(nothing was shown)
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
(nothing was shown)
~~~

**Pi's standard error, its end**

~~~text
(empty)
~~~

**the plugin's log, its lines on a name or the configuration**

~~~text
[2026-12-31T18:57:20.853Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-dollar-user/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-dollar-user. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:57:20.853Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743440136-hg0i78/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq40mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq40mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq40mk: (nothing)
a route of "$USER" reads 0 row(s), 0 with zq40mk: (nothing)
~~~

**the second person's new session (her file: "principal": "$USER"), its first request**

~~~text
0 line(s) with zq40mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form env-dot: "principal": "{env.H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{env.H467_NAME}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
~~~

**the footer's status at the start**

~~~text
(none)
~~~

**/eidnara-status**

~~~text
[entry system ] ""
~~~

**/eidnara-memory-mark list**

~~~text
(nothing was shown)
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq48mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {env.H467_NAME}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-status, behind the sentence**

~~~text
(nothing was shown)
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
(nothing was shown)
~~~

**Pi's standard error, its end**

~~~text
(empty)
~~~

**the plugin's log, its lines on a name or the configuration**

~~~text
[2026-12-31T18:58:38.714Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-env-dot/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-env-dot. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:58:38.714Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743517994-epciuk/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq48mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq48mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq48mk: (nothing)
a route of "{env.H467_NAME}" reads 0 row(s), 0 with zq48mk: (nothing)
~~~

**the second person's new session (her file: "principal": "{env.H467_NAME}"), its first request**

~~~text
0 line(s) with zq48mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form bom: the user file begins with a byte-order mark; "principal": "mirel"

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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743595859-jn370m/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:59 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-bom
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-bom has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq54mk.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743595859-jn370m/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:59 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-bom
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-bom, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_91ae091673f08aedc8ed2f1614d83fed
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq54mk.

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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743595859-jn370m/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743595859-jn370m/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743595859-jn370m/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-bom/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-bOkE6w/p-bom. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743595859-jn370m/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:00:10.445Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq54mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq54mk: mem_91ae0916 visible User stated: Answer me in short plain sentences without emoji, marked zq54mk.
a route of "bren" reads 0 row(s), 0 with zq54mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# done

