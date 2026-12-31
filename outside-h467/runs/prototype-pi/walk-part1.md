# h467: the name that did not take, Pi, 2026-12-31T18:55:58.169Z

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
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-none
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-none has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-none
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-none, page 1 of 1.

- mem_cb082ced5938809b0406ccb5142d078a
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360250-j4v5sy/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360250-j4v5sy/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360250-j4v5sy/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-none/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-none. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743360250-j4v5sy/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:56:14.888Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq12mk: mem_cb082ced visible User stated: Answer me in short plain sentences without emoji, marked zq12mk.
a route of "mirel" reads 1 row(s), 1 with zq12mk: mem_cb082ced visible User stated: Answer me in short plain sentences without emoji, marked zq12mk.
a route of "bren" reads 1 row(s), 1 with zq12mk: mem_cb082ced visible User stated: Answer me in short plain sentences without emoji, marked zq12mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq12mk: mem_cb082ced5938809b0406ccb5142d078a: User stated: Answer me in short plain sentences without emoji, marked zq12mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq12mk: mem_cb082ced5938809b0406ccb5142d078a: User stated: Answer me in short plain sentences without emoji, marked zq12mk.
(block of 485 bytes)
~~~


# Form env-var: EIDNARA_PRINCIPAL=mirel in the shell, no key in the file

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
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-var
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-var has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq36mk.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-var
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-var, page 1 of 1.

- mem_76b42642638b0123113a46e78bc29ca8
  block: User stated: Answer me in short plain sentences without emoji, marked zq36mk.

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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743381166-asot3m/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743381166-asot3m/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743381166-asot3m/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-var/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-var. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743381166-asot3m/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:56:35.751Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq36mk: mem_76b42642 visible User stated: Answer me in short plain sentences without emoji, marked zq36mk.
a route of "mirel" reads 1 row(s), 1 with zq36mk: mem_76b42642 visible User stated: Answer me in short plain sentences without emoji, marked zq36mk.
a route of "bren" reads 1 row(s), 1 with zq36mk: mem_76b42642 visible User stated: Answer me in short plain sentences without emoji, marked zq36mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq36mk: mem_76b42642638b0123113a46e78bc29ca8: User stated: Answer me in short plain sentences without emoji, marked zq36mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq36mk: mem_76b42642638b0123113a46e78bc29ca8: User stated: Answer me in short plain sentences without emoji, marked zq36mk.
(block of 485 bytes)
~~~


# Form pi-settings: the key in Pi's own settings.json: "principal": "mirel" and "eidnara": {"principal": "mirel"}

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
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-pi-settings
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-pi-settings has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq39mk.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-pi-settings
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-pi-settings, page 1 of 1.

- mem_8c1e9454d379fc558c689f4517d39742
  block: User stated: Answer me in short plain sentences without emoji, marked zq39mk.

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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743402035-v8ct0b/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743402035-v8ct0b/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743402035-v8ct0b/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-pi-settings/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-pi-settings. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743402035-v8ct0b/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:56:56.622Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq39mk: mem_8c1e9454 visible User stated: Answer me in short plain sentences without emoji, marked zq39mk.
a route of "mirel" reads 1 row(s), 1 with zq39mk: mem_8c1e9454 visible User stated: Answer me in short plain sentences without emoji, marked zq39mk.
a route of "bren" reads 1 row(s), 1 with zq39mk: mem_8c1e9454 visible User stated: Answer me in short plain sentences without emoji, marked zq39mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq39mk: mem_8c1e9454d379fc558c689f4517d39742: User stated: Answer me in short plain sentences without emoji, marked zq39mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq39mk: mem_8c1e9454d379fc558c689f4517d39742: User stated: Answer me in short plain sentences without emoji, marked zq39mk.
(block of 485 bytes)
~~~


# Form env-upper: "principal": "{ENV:H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{ENV:H467_NAME}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq42mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {ENV:H467_NAME}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T18:57:03.617Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-upper/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-env-upper. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:57:03.617Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743422898-awac9c/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq42mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq42mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq42mk: (nothing)
a route of "{ENV:H467_NAME}" reads 0 row(s), 0 with zq42mk: (nothing)
~~~

**the second person's new session (her file: "principal": "{ENV:H467_NAME}"), its first request**

~~~text
0 line(s) with zq42mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form dollar-brace: "principal": "${USER}", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "${USER}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq45mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as ${USER}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T18:58:21.577Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-dollar-brace/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-dollar-brace. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:58:21.577Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743500855-38og7b/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq45mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq45mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq45mk: (nothing)
a route of "${USER}" reads 0 row(s), 0 with zq45mk: (nothing)
~~~

**the second person's new session (her file: "principal": "${USER}"), its first request**

~~~text
0 line(s) with zq45mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form whoami: "principal": "$(whoami)", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "$(whoami)"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq46mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as $(whoami): {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T18:59:39.491Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-whoami/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-whoami. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:59:39.491Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743578775-nnshns/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq46mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq46mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq46mk: (nothing)
a route of "$(whoami)" reads 0 row(s), 0 with zq46mk: (nothing)
~~~

**the second person's new session (her file: "principal": "$(whoami)"), its first request**

~~~text
0 line(s) with zq46mk: (none)
(block of 0 bytes)
~~~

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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743656621-nd4gju/config/eidnara/eidnara.json, read at Dec 31, 2026, 7:00 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-json-alone
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-json-alone has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743656621-nd4gju/config/eidnara/eidnara.json, read at Dec 31, 2026, 7:00 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-json-alone
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:56 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-json-alone, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_356cf14f4f5795e403c48f079be398e9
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
◆  PASS Pi 1.10.0 detected at /home/tsw/.pi/agent/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743656621-nd4gju/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743656621-nd4gju/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.json is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743656621-nd4gju/config/eidnara/eidnara.json
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-json-alone/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-XJYxHM/p-json-alone. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798743656621-nd4gju/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:01:11.205Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of "mirel" reads 1 row(s), 1 with zq53mk: mem_356cf14f visible User stated: Answer me in short plain sentences without emoji, marked zq53mk.
a route of "bren" reads 0 row(s), 0 with zq53mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# done

