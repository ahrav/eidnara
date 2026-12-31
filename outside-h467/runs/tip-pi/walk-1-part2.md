# h467: the name that did not take, Pi, 2026-12-31T18:18:08.834Z

# Form project-file: the key in the project's .eidnara/eidnara.jsonc: {"principal": "mirel"}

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
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-project-file
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-project-file has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-project-file
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:18 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-project-file, page 1 of 1.

- mem_6b62083026b98b26ab310d93fcc29eac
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
[2026-12-31T18:18:11.637Z] [eidnara][pi] WARN config: [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741090913-os4hwr/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741090913-os4hwr/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741090913-os4hwr/config/eidnara/eidnara.jsonc
│
◆  PASS project eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-project-file/.eidnara/eidnara.jsonc
│
▲  WARN [project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-project-file. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741090913-os4hwr/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:18:25.553Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 1 row(s), 1 with zq13mk: mem_6b620830 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "mirel" reads 1 row(s), 1 with zq13mk: mem_6b620830 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
a route of "bren" reads 1 row(s), 1 with zq13mk: mem_6b620830 visible User stated: Answer me in short plain sentences without emoji, marked zq13mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zq13mk: mem_6b62083026b98b26ab310d93fcc29eac: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~

**a new session with no name, its first request**

~~~text
1 line(s) with zq13mk: mem_6b62083026b98b26ab310d93fcc29eac: User stated: Answer me in short plain sentences without emoji, marked zq13mk.
(block of 485 bytes)
~~~


# Form misspelled: "pricipal": "mirel"

**the user's file, its lines that name a person**

~~~text
  "memory": {
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: Unknown Eidnara configuration key "pricipal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:18:32.548Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "pricipal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-misspelled/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-misspelled. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:18:32.548Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "pricipal" in ~/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: Unknown Eidnara configuration key "pricipal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741111833-x7hxac/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it.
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
[notify warning] Eidnara is off: Unknown Eidnara configuration key "name" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:20:29.107Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "name" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-word-name/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-word-name. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:20:29.107Z] [eidnara][pi] Eidnara is off: Unknown Eidnara configuration key "name" in ~/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Run /reload after fixing the file.

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: Unknown Eidnara configuration key "name" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741228393-sdxzi2/config/eidnara/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it.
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
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:22:25.575Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-empty/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-empty. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:22:25.575Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741344861-2yrjq3/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:24:22.057Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-too-long/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-too-long. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:24:22.057Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741461342-s74s0o/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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

Name:    (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741577894-w6sfyn/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:26 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-env-space
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-env-space has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

Name:    (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741577894-w6sfyn/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:26 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-env-space
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:18 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-env-space, page 1 of 1.
This session reads as "  ": 1 of them are kept under that name, 0 for the project.

- mem_79fb8d9ff8647ec85c5bfdb1999a5869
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741577894-w6sfyn/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741577894-w6sfyn/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741577894-w6sfyn/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-env-space/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-env-space. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741577894-w6sfyn/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:26:32.485Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of "  " reads 1 row(s), 1 with zq28mk: mem_79fb8d9f visible User stated: Answer me in short plain sentences without emoji, marked zq28mk.
a route of "{env:H467_NAME}" reads 0 row(s), 0 with zq28mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.

A session with no name was not opened: a route with no name reads 0 rows with the marker.


# Form file-space: "principal": "{file:<home>/name.txt}", the file one line feed

**the user's file, its lines that name a person**

~~~text
  "memory": {
  "principal": "{file:/data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/name.txt}"
~~~

**shown at the start, before anything is typed**

~~~text
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:26:35.902Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-space/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-space. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:26:35.902Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741595186-kxsm4l/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741711679-29zhm1/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:28 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-relative
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-relative has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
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

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741711679-29zhm1/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:28 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-relative
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:18 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-relative, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_45eccd0e6a3a7e9dcbac3226a28fed6d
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
◆  PASS Pi 1.10.0 detected at /home/tsw/.pi/agent/bin/pi
│
◆  PASS Pi version meets minimum 1.8.0 requirement
│
●  INFO Your host.connection_file names a daemon. No session brings that one the files of this Pi or its Node.js, so doctor did not look at them
│
●  INFO Eidnara for Pi CLI v0.1.0
│
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741711679-29zhm1/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741711679-29zhm1/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741711679-29zhm1/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-relative/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-file-relative. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741711679-29zhm1/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:28:46.273Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of "mirel" reads 1 row(s), 1 with zq34mk: mem_45eccd0e visible User stated: Answer me in short plain sentences without emoji, marked zq34mk.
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
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:28:49.696Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-twice/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-twice. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:28:49.696Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 7 / WARN 0 / FAIL 2
│
└  Doctor found failures


--- standard error ---
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741728978-6ic8o2/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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

Name: $USER (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741845532-0ncinc/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:30 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-dollar-user
- Memories: 0 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
[notify] ## Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-dollar-user has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "$USER".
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
as $USER: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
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

Name: $USER (from /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741845532-0ncinc/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 6:30 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-dollar-user
- Memories: 1 (unavailable:no_required_consumer)

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.

### Model calls of Eidnara since its daemon started, Dec 31, 2026, 6:18 PM
- Reading of messages for memory, as reported by harnesses, for the whole project: 1 call, 10 tokens read, 10 output tokens, with the model's reasoning.
- Not counted: the other calls that your harness makes itself, such as /eidnara-aug. One call here can be more than one request, since a harness tries a failed request again, and a call or a report can be missing, so this is no bill.
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
[notify] ## Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-dollar-user, page 1 of 1.
This session reads as "$USER": 1 of them are kept under that name, 0 for the project.

- mem_8646ddab58acc03d485d446d3055b5a6
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zq40mk.

This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent. /eidnara-memory-mark mark_stale ID takes one out of the block.
"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.
The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule.
"yours": kept under the name "$USER", for the sessions of this project that name it. A mark changes it for them alone.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741845532-0ncinc/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741845532-0ncinc/.pi/agent/extensions/eidnara-pi
│
◆  PASS user eidnara.jsonc is valid JSONC: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741845532-0ncinc/config/eidnara/eidnara.jsonc
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-dollar-user/.eidnara/eidnara.jsonc
│
◆  PASS Pi Eidnara config loads successfully
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-dollar-user. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741845532-0ncinc/eidnara.log (6 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:31:00.121Z] [eidnara][pi-status] /eidnara-memory-mark: listed stored memories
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
a route of no name reads 0 row(s), 0 with zq40mk: (nothing)
a route of "mirel" reads 0 row(s), 0 with zq40mk: (nothing)
a route of "bren" reads 0 row(s), 0 with zq40mk: (nothing)
a route of "$USER" reads 1 row(s), 1 with zq40mk: mem_8646ddab visible User stated: Answer me in short plain sentences without emoji, marked zq40mk.
~~~

**the second person's new session (her file: "principal": "$USER"), its first request**

~~~text
1 line(s) with zq40mk: mem_8646ddab58acc03d485d446d3055b5a6: (for this user alone) User stated: Answer me in short plain sentences without emoji, marked zq40mk.
(block of 507 bytes)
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
[notify warning] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.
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
[2026-12-31T18:31:05.322Z] [eidnara][pi] Eidnara is off: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Run /reload after fixing the file.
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
◆  PASS Pi settings found at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/.pi/agent/settings.json
│
◆  PASS @eidnara/pi is registered at /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/.pi/agent/extensions/eidnara-pi
│
●  INFO No project Eidnara config found at /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-comment-syntax/.eidnara/eidnara.jsonc
│
●  INFO Project: /data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/p-comment-syntax. Memory is kept under this path; another worktree or clone has its own.
│
●  INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.
│
◆  PASS No conflicting Eidnara entries in Pi packages[]
│
●  INFO No other Pi extensions listed in settings.json
│
●  INFO Log file: /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/eidnara.log (0 KB)
│
●  INFO Last plugin log line: [2026-12-31T18:31:05.322Z] [eidnara][pi] Eidnara is off: The "principal" in ~/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correc...

│
│  Summary: PASS 6 / WARN 0 / FAIL 3
│
└  Doctor found failures


--- standard error ---
FAIL user eidnara.jsonc is invalid JSONC: Refusing to overwrite unparseable config /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/config/eidnara/eidnara.jsonc at line 2, column 15: Unexpected token '=', "{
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
    "connection_file": "/data/tsw/tmp/h467.0O8N5U/t/h467-Kxzwkb/data/eidnara/run/connection.json"
  },
  "history_summarizer": {
    "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"
  }
}" is not valid JSON
FAIL Pi Eidnara config does not load: The "principal" in /data/tsw/tmp/h467.0O8N5U/t/pi-e2e-1798741864610-s6jcmv/config/eidnara/eidnara.jsonc cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. Without the name, your statements would be stored as the project's. Correct the file, or take the name out.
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


# done

