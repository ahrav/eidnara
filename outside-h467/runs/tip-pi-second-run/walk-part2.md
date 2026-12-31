# h467: the name that did not take, Pi, 2026-12-31T19:24:02.894Z

# Form whoami: "principal": "$(whoami)", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "$(whoami)"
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

Name: $(whoami) (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745044958-g4ylyy/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:24 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-whoami
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-whoami has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "$(whoami)".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq46mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as $(whoami): {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: $(whoami) (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745044958-g4ylyy/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:24 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-whoami
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:24 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-whoami, page 1 of 1.
This session reads as "$(whoami)": 1 of them are kept under that name, 0 for the project.

- mem_9af375c8b46fc7af459fe3a30b8ceee5
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq46mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "$(whoami)", for the sessions of this project that name it. A mark changes it for them alone.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745044958-g4ylyy/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745044958-g4ylyy/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745044958-g4ylyy/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-whoami/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-whoami. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745044958-g4ylyy/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:24:19.601Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq46mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq46mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq46mk: (nothing)
a route of "$(whoami)" reads 1 row(s), 1 with zq46mk: mem_9af375c8 visible User stated: Answer me in short plain sentences without emoji, marked zq46mk.
~~~

**the second person's new session (her file: "principal": "$(whoami)"), its first request**

~~~text
1 line(s) with zq46mk: mem_9af375c8b46fc7af459fe3a30b8ceee5: (for this user alone) User stated: Answer me in short plain sentences without emoji, marked zq46mk.
(block of 507 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form percent: "principal": "%USERNAME%", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "%USERNAME%"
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

Name: %USERNAME% (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745064083-i5tbg5/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:24 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-percent
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-percent has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "%USERNAME%".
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
as %USERNAME%: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: %USERNAME% (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745064083-i5tbg5/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:24 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-percent
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:24 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-percent, page 1 of 1.
This session reads as "%USERNAME%": 1 of them are kept under that name, 0 for the project.

- mem_c514439ba1fa450e043f521ee144aff9
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq47mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "%USERNAME%", for the sessions of this project that name it. A mark changes it for them alone.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745064083-i5tbg5/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745064083-i5tbg5/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745064083-i5tbg5/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-percent/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-percent. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745064083-i5tbg5/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:24:38.669Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq47mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq47mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq47mk: (nothing)
a route of "%USERNAME%" reads 1 row(s), 1 with zq47mk: mem_c514439b visible User stated: Answer me in short plain sentences without emoji, marked zq47mk.
~~~

**the second person's new session (her file: "principal": "%USERNAME%"), its first request**

~~~text
1 line(s) with zq47mk: mem_c514439ba1fa450e043f521ee144aff9: (for this user alone) User stated: Answer me in short plain sentences without emoji, marked zq47mk.
(block of 507 bytes)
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

Name: {env.H467_NAME} (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745083162-vke01n/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:24 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-env-dot
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-env-dot has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "{env.H467_NAME}".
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
as {env.H467_NAME}: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: {env.H467_NAME} (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745083162-vke01n/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:24 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-env-dot
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:24 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-env-dot, page 1 of 1.
This session reads as "{env.H467_NAME}": 1 of them are kept under that name, 0 for the project.

- mem_43fe3e75d5ea9b87e9a9ae8e373bb8a9
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq48mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "{env.H467_NAME}", for the sessions of this project that name it. A mark changes it for them alone.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745083162-vke01n/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745083162-vke01n/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745083162-vke01n/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-env-dot/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-env-dot. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745083162-vke01n/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:24:57.747Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq48mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq48mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq48mk: (nothing)
a route of "{env.H467_NAME}" reads 1 row(s), 1 with zq48mk: mem_43fe3e75 visible User stated: Answer me in short plain sentences without emoji, marked zq48mk.
~~~

**the second person's new session (her file: "principal": "{env.H467_NAME}"), its first request**

~~~text
1 line(s) with zq48mk: mem_43fe3e75d5ea9b87e9a9ae8e373bb8a9: (for this user alone) User stated: Answer me in short plain sentences without emoji, marked zq48mk.
(block of 507 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form placeholder: "principal": "<your name>", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "<your name>"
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

Name: <your name> (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745102235-2sqe9u/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:25 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-placeholder
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-placeholder has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "<your name>".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq51mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as <your name>: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: <your name> (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745102235-2sqe9u/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:25 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-placeholder
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:24 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-placeholder, page 1 of 1.
This session reads as "<your name>": 1 of them are kept under that name, 0 for the project.

- mem_2d0cb1f12b455d01bdf51db3063c93e1
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq51mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "<your name>", for the sessions of this project that name it. A mark changes it for them alone.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745102235-2sqe9u/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745102235-2sqe9u/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745102235-2sqe9u/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-placeholder/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-KcD1FN/p-placeholder. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798745102235-2sqe9u/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:25:16.820Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq51mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq51mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq51mk: (nothing)
a route of "<your name>" reads 1 row(s), 1 with zq51mk: mem_2d0cb1f1 visible User stated: Answer me in short plain sentences without emoji, marked zq51mk.
~~~

**the second person's new session (her file: "principal": "<your name>"), its first request**

~~~text
1 line(s) with zq51mk: mem_2d0cb1f12b455d01bdf51db3063c93e1: (for this user alone) User stated: Answer me in short plain sentences without emoji, marked zq51mk.
(block of 507 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# done

