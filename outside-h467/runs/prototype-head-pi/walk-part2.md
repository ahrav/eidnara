# h467: the name that did not take, Pi, 2026-12-31T19:46:02.877Z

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
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-file
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-file has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-file
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-file, page 1 of 1.

- mem_56ba621404965b3385b2460834b1e1b2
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
[2026-12-31T19:46:05.705Z] [eidnara][pi] WARN config: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364995-5r7t70/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364995-5r7t70/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364995-5r7t70/config/eidnara/eidnara.jsonc
│
◆  PASS project eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-file/.eidnara/eidnara.jsonc
│
▲  WARN [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-file. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: none. A session that starts now keeps what you state for the project.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746364995-5r7t70/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:46:19.625Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq13mk: mem_56ba6214 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "mirel" reads 1 row(s), 1 with zq13mk: mem_56ba6214 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "bren" reads 1 row(s), 1 with zq13mk: mem_56ba6214 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq13mk: mem_56ba621404965b3385b2460834b1e1b2: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq13mk: mem_56ba621404965b3385b2460834b1e1b2: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~


# Form misspelled: "pricipal": "mirel"

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: Unknown Eidnara configuration key "pricipal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq16mk.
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
[2026-12-31T19:46:26.604Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "pricipal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-misspelled/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-misspelled. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:46:26.604Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "pricipal" in ~/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: Unknown Eidnara configuration key "pricipal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746385896-zd7gyl/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq16mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq16mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq16mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form word-name: "name": "mirel"

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "name": "mirel"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: Unknown Eidnara configuration key "name" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq19mk.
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
[2026-12-31T19:47:42.753Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "name" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-word-name/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-word-name. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:47:42.753Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "name" in ~/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: Unknown Eidnara configuration key "name" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746462032-rlexhu/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq19mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq19mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq19mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form empty: "principal": ""

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": ""
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq22mk.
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
[2026-12-31T19:48:58.880Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-empty/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-empty. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:48:58.880Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746538164-7vgyuf/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq22mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq22mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq22mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form too-long: "principal": a name of 257 bytes

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq25mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm: {"refused":"HostCallError: identity.principal exceeds 256 bytes"}
as mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:50:15.019Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-too-long/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-too-long. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:50:15.019Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746614304-f2jw5m/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq25mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq25mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq25mk: (nothing)
a route of "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm" reads 1 row(s), 0 with zq25mk: (refused: HostCallError: identity.principal exceeds 256 bytes)
a route of "mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm" reads 0 row(s), 0 with zq25mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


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

Name:    (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:51 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-space
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-space has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

Name:    (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:51 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-space
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-space, page 1 of 1.
This session reads as "  ": 1 of them are kept under that name, 0 for the project.

- mem_2863ad77c719b180c537c5bcf812f01c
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
◆  PASS Pi 1.10.0 detected at /home/tsw/.local/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-space/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-space. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "  " (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746690507-mwvunb/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:51:45.098Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of "  " reads 1 row(s), 1 with zq28mk: mem_2863ad77 visible User stated: Answer me in short plain sentences without emoji, marked zq28mk.
a route of "{env:H467_NAME}" reads 0 row(s), 0 with zq28mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form file-space: "principal": "{file:<home>/name.txt}", the file one line feed

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{file:/data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/name.txt}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq31mk.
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
[2026-12-31T19:51:48.525Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-space/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-space. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:51:48.525Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746707810-rchy9f/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq31mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq31mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq31mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form file-relative: "principal": "{file:name.txt}", the file beside the user file holds mirel

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{file:name.txt}"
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:53 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-relative
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-relative has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq34mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {file:name.txt}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:53 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-relative
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-relative, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_fd8e4798be650f9bd8de76dcf97f2b7b
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq34mk.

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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-relative/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-relative. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746783940-o6bazb/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:53:18.526Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq34mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq34mk: mem_fd8e4798 visible User stated: Answer me in short plain sentences without emoji, marked zq34mk.
a route of "bren" reads 0 row(s), 0 with zq34mk: (nothing)
a route of "{file:name.txt}" reads 0 row(s), 0 with zq34mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form twice: the key written twice: "principal": "mirel" at the top and "principal": "" at the end

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "mirel",
  "principal": ""
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq37mk.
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
[2026-12-31T19:53:21.942Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-twice/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-twice. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:53:21.942Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746801226-vbgkkl/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq37mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq37mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq37mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form dollar-user: "principal": "$USER" (a shell's form), written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "$USER"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T19:54:38.066Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-dollar-user/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-dollar-user. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:54:38.066Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746877352-cn7iki/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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


# Form comment-syntax: a line "principal" = "mirel" (an equals sign), so the file is no JSON

**the user's file, its lines that name a person**

~~~text
  "principal" = "mirel",
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq43mk.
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
[2026-12-31T19:55:55.920Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/.pi/agent/extensions/eidnara-pi
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-comment-syntax/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-comment-syntax. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:55:55.920Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 6 / WARN 0 / FAIL 3
│
└  Doctor found failures


--- standard error ---
FAIL user eidnara.jsonc is invalid JSONC: Refusing to overwrite unparseable config /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/config/eidnara/eidnara.jsonc at line 2, column 15: Unexpected token '=', "{
  "principal" = "mirel",
  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  "enabled": true,
  "protected_tags": 1,
  "execute_threshold_percentage": 25,
  "history_budget_percentage": 0.15,
  "memory": {
    "enabled": true,
    "auto_capture": true,
    "auto_search": {
      "enabled": false
    },
    "git_commit_indexing": {
      "enabled": false
    }
  },
  "context_researcher": {
    "disable": true
  },
  "host": {
    "connection_file": "/data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/data/eidnara/run/connection.json"
  },
  "history_summarizer": {
    "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"
  }
}" is not valid JSON
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798746955207-6ha5ur/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq43mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq43mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq43mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form whoami: "principal": "$(whoami)", written by both people

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "$(whoami)"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T19:57:12.042Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-whoami/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-whoami. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/eidnara.log (1 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:57:12.042Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747031326-k62xmv/config/eidnara/eidnara.jsonc is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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


# Form env-double: "principal": "{{env:H467_NAME}}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{{env:H467_NAME}}"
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

Name: {mirel} (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:58 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-double
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-double has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "{mirel}".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq49mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {{env:H467_NAME}}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {mirel}: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: {mirel} (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:58 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-double
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-double, page 1 of 1.
This session reads as "{mirel}": 1 of them are kept under that name, 0 for the project.

- mem_c334dd11f8d99014b1ff0e9746b15087
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq49mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "{mirel}", for the sessions of this project that name it. A mark changes it for them alone.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-double/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-env-double. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "{mirel}" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747109185-4ka2nj/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:58:43.772Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq49mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq49mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq49mk: (nothing)
a route of "{{env:H467_NAME}}" reads 0 row(s), 0 with zq49mk: (nothing)
a route of "{mirel}" reads 1 row(s), 1 with zq49mk: mem_c334dd11 visible User stated: Answer me in short plain sentences without emoji, marked zq49mk.
~~~

**the second person's new session (her file: "principal": "{{env:H467_NAME}}"), its first request**

~~~text
0 line(s) with zq49mk: (none)
(block of 0 bytes)
~~~

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form file-home-var: "principal": "{file:$HOME/name.txt}", the file holds mirel

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{file:$HOME/name.txt}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
Answer me in short plain sentences without emoji, marked zq52mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as {file:$HOME/name.txt}: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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
[2026-12-31T19:58:48.980Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-home-var/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-file-home-var. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T19:58:48.980Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747128259-zf8i2k/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
FAIL The daemon package that the plugin needs is missing or damaged (unsupported_install_layout), so no daemon can start. Remediation: use_supported_install_layout.

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zq52mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq52mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq52mk: (nothing)
a route of "{file:$HOME/name.txt}" reads 0 row(s), 0 with zq52mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form project-over-user: the user file says "principal": "mirel" and the project's file says "principal": "team"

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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 8:00 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-over-user
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-over-user has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zq55mk.
notices while it was typed and answered: (no notice)
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as team: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 8:00 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-over-user
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 7:46 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-over-user, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_b19f08c0e960d2a17fc0dc26decc201e
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq55mk.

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
[2026-12-31T20:00:05.236Z] [eidnara][pi] WARN config: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/config/eidnara/eidnara.jsonc
│
◆  PASS project eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-over-user/.eidnara/eidnara.jsonc
│
▲  WARN [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-7hKojv/p-project-over-user. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798747204504-415izy/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T20:00:19.094Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq55mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zq55mk: mem_b19f08c0 visible User stated: Answer me in short plain sentences without emoji, marked zq55mk.
a route of "bren" reads 0 row(s), 0 with zq55mk: (nothing)
a route of "team" reads 0 row(s), 0 with zq55mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# done

