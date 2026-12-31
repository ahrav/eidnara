# h467: the name that did not take, Pi, 2026-12-31T19:46:02.875Z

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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:46 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-ok
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-ok has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:46 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-ok
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-ok, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_a60e71173eb35420c4782f0f4a10fb33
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
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-ok/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-ok. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364938-4dy2qt/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:46:19.575Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
{"decision":{"decision_kind":"PROJECT_RULES","payload":{"applies_to":"mirel","author":"mirel","rationale":"{\"anchor\":\"head_unavailable\",\"citation\":\"source_capture_off\",\"message\":\"dcb2edc8\",\"model\":\"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0\",\"quote\":\"Answer me in short plain sentences without emoji, marked zq11mk.\",\"said_at_ms\":1798746373267,\"session\":\"01a2cda3-5e48-7311-9cc9-bff544eb4825\",\"source\":\"memory_capture\",\"speaker\":\"user\"}","summary":"User stated: Answer me in short plain sentences without emoji, marked zq11mk."}},"labeled":false,"object":{"created_commit_seq":1,"domain_id":"memory","invalidated_commit_seq":null,"object_id":"mem_a60e71173eb35420c4782f0f4a10fb33","object_kind":"decision","sensitivity":"normal","source_id":"memory_capture","source_kind":"assistant","source_revision":1,"superseded_by":null},"scope_id":"project:053fcdfb4d4a0312fa4471fdd6e4ae91d35bc54e6aa352b44c09d7275682ede5:principal:503b3b99a464bcfde5c680b44680a114fe2fbe50372d43d09c6c24b7c2c61a14","token":{"known_as_of":2,"object_id":"mem_a60e71173eb35420c4782f0f4a10fb33"},"visibility":"visible"}
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq11mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq11mk: mem_a60e7117 visible User stated: Answer me in short plain sentences without emoji, marked zq11mk.
a route of "bren" reads 0 row(s), 0 with zq11mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form json-beside-jsonc: the key in eidnara/eidnara.json while an eidnara.jsonc with no name stands beside it

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-beside-jsonc
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-beside-jsonc has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-beside-jsonc
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-beside-jsonc, page 1 of 1.

- mem_63bbe12692cca1d9654a9e5f8eae2c34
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
[2026-12-31T19:46:22.986Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-beside-jsonc/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.json writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-beside-jsonc. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: none. A session that starts now keeps what you state for the project.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746382260-0firs4/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:46:36.844Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq14mk: mem_63bbe126 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "mirel" reads 1 row(s), 1 with zq14mk: mem_63bbe126 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
a route of "bren" reads 1 row(s), 1 with zq14mk: mem_63bbe126 visible User stated: Answer me in short plain sentences without emoji, marked zq14mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq14mk: mem_63bbe12692cca1d9654a9e5f8eae2c34: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq14mk: mem_63bbe12692cca1d9654a9e5f8eae2c34: User stated: Answer me in short plain sentences without emoji, marked zq14mk.
(block of 485 bytes)
~~~


# Form capital: "Principal": "mirel"

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "Principal": "mirel"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: Unknown Eidnara configuration key "Principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq17mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:46:43.846Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "Principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-capital/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-capital. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:46:43.846Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "Principal" in ~/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: Unknown Eidnara configuration key "Principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746403128-vrev2w/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq17mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq17mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq17mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form number: "principal": 7

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": 7
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq20mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:47:59.993Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-number/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-number. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:47:59.993Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746479277-pxngv8/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq20mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq20mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq20mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form list: "principal": ["mirel"]

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": [
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq23mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:49:16.137Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-list/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-list. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:49:16.137Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746555423-h83yat/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq23mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq23mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq23mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form env-unset: "principal": "{env:H467_NAME}", the variable unset

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{env:H467_NAME}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq26mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {env:H467_NAME}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:50:32.283Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-unset/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-unset. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:50:32.283Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746631563-vgpkjq/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq26mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq26mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq26mk: (nothing)
a route of "{env:H467_NAME}" reads 0 row(s), 0 with zq26mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form file-missing: "principal": "{file:<home>/name.txt}", no such file

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{file:/data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/name.txt}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq29mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {file:name.txt}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:51:48.427Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-file-missing/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-file-missing. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:51:48.427Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707712-swawfu/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq29mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq29mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq29mk: (nothing)
a route of "{file:name.txt}" reads 0 row(s), 0 with zq29mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form file-dir: "principal": "{file:<home>/name.txt}", a directory of that name

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{file:/data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/name.txt}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq32mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:53:04.593Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-file-dir/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-file-dir. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:53:04.593Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783878-nnr4df/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq32mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq32mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq32mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form home-config: the key in $HOME/.config/eidnara/eidnara.jsonc while XDG_CONFIG_HOME names another directory, whose file has no name

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara config warning: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/.config/eidnara/eidnara.jsonc writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-home-config
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-home-config has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-home-config
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-home-config, page 1 of 1.

- mem_8b5d28625e1950cb8396a255a49499dd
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
[2026-12-31T19:54:20.832Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/.config/eidnara/eidnara.jsonc writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-home-config/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/.config/eidnara/eidnara.jsonc writes a "principal", and that file is not read: Eidnara goes by /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/config/eidnara/eidnara.jsonc. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-home-config. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: none. A session that starts now keeps what you state for the project.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746860103-uq7knn/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:54:34.688Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq35mk: mem_8b5d2862 visible User stated: Answer me in short plain sentences without emoji, marked zq35mk.
a route of "mirel" reads 1 row(s), 1 with zq35mk: mem_8b5d2862 visible User stated: Answer me in short plain sentences without emoji, marked zq35mk.
a route of "bren" reads 1 row(s), 1 with zq35mk: mem_8b5d2862 visible User stated: Answer me in short plain sentences without emoji, marked zq35mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq35mk: mem_8b5d28625e1950cb8396a255a49499dd: User stated: Answer me in short plain sentences without emoji, marked zq35mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq35mk: mem_8b5d28625e1950cb8396a255a49499dd: User stated: Answer me in short plain sentences without emoji, marked zq35mk.
(block of 485 bytes)
~~~


# Form twice-names: the key written twice: "principal": "mirel" at the top and "principal": "team" at the end

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "mirel",
  "principal": "team"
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

Name: team (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:54 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-twice-names
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-twice-names has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "team".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq38mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as team: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: team (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:54 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-twice-names
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-twice-names, page 1 of 1.
This session reads as "team": 1 of them are kept under that name, 0 for the project.

- mem_0d0c3276069d75a0a7500395ef200b66
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq38mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "team", for the sessions of this project that name it. A mark changes it for them alone.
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
[2026-12-31T19:54:41.697Z] [eidnara][pi] WARN config: [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/config/eidnara/eidnara.jsonc: principal stands more than once. Only the last one counts, and nothing of the others does.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-twice-names/.eidnara/eidnara.jsonc
│
▲  WARN [user config] /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/config/eidnara/eidnara.jsonc: principal stands more than once. Only the last one counts, and nothing of the others does.
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-twice-names. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "team" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746880970-1ta3rn/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:54:55.556Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq38mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq38mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq38mk: (nothing)
a route of "team" reads 1 row(s), 1 with zq38mk: mem_0d0c3276 visible User stated: Answer me in short plain sentences without emoji, marked zq38mk.
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form env-spaced: "principal": "{env: H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{env: H467_NAME}"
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:54 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-spaced
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-spaced has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq41mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {env: H467_NAME}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as  H467_NAME: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:54 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-spaced
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-spaced, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_f004718948e4b90862b10aceca73bac2
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq41mk.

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
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-spaced/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-spaced. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746898255-d2v4py/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:55:12.844Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq41mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq41mk: mem_f0047189 visible User stated: Answer me in short plain sentences without emoji, marked zq41mk.
a route of "bren" reads 0 row(s), 0 with zq41mk: (nothing)
a route of "{env: H467_NAME}" reads 0 row(s), 0 with zq41mk: (nothing)
a route of " H467_NAME" reads 0 row(s), 0 with zq41mk: (nothing)
~~~

**the second person's new session (her file: "principal": "{env: H467_NAME}"), its first request**

~~~text
0 line(s) with zq41mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form single-quotes: 'principal': 'mirel' in single quotes

**the user's file, its lines that name a person**

~~~text
  'principal': 'mirel',
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq44mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:55:18.061Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/.pi/agent/extensions/eidnara-pi
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-single-quotes/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-single-quotes. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:55:18.061Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 6 / WARN 0 / FAIL 3
│
└  Doctor found failures


--- standard error ---
FAIL user eidnara.jsonc is invalid JSONC: Refusing to overwrite unparseable config /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/config/eidnara/eidnara.jsonc at line 1, column 1: JSON Parse error: Single quotes (') are not allowed in JSON
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746917345-y7zyft/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq44mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq44mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq44mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form percent: "principal": "%USERNAME%", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "%USERNAME%"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq47mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as %USERNAME%: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:56:34.187Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-percent/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-percent. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:56:34.187Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746993474-5uz9oz/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq47mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq47mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq47mk: (nothing)
a route of "%USERNAME%" reads 0 row(s), 0 with zq47mk: (nothing)
~~~

**the second person's new session (her file: "principal": "%USERNAME%"), its first request**

~~~text
0 line(s) with zq47mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form env-unclosed: "principal": "{env:H467_NAME" (no closing brace) with H467_NAME=mirel

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{env:H467_NAME"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq50mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {env:H467_NAME: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:57:52.050Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
~~~

**eidnara doctor --harness pi, run in the person's shell**

~~~text
│
◇  Running doctor for Pi…
┌  Eidnara for Pi Doctor
│
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
◆  PASS Pi 1.10.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-unclosed/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-env-unclosed. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:57:52.050Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747071331-1ar1l0/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq50mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq50mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq50mk: (nothing)
a route of "{env:H467_NAME" reads 0 row(s), 0 with zq50mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form json-alone: control: the key in eidnara/eidnara.json and no eidnara.jsonc beside it

**the user's file, its lines that name a person**

~~~text
(none)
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/config/eidnara/eidnara.json, read at Dec 31, 2026, 7:59 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-alone
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-alone has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq53mk.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/config/eidnara/eidnara.json, read at Dec 31, 2026, 7:59 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-alone
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-alone, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_84e06dc2aa80325d9e7e5e2bb1b8a350
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq53mk.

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
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.json is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/config/eidnara/eidnara.json
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-alone/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-fDAQOj/p-json-alone. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/config/eidnara/eidnara.json). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747147487-lglg25/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:59:22.077Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq53mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq53mk: mem_84e06dc2 visible User stated: Answer me in short plain sentences without emoji, marked zq53mk.
a route of "bren" reads 0 row(s), 0 with zq53mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# done

