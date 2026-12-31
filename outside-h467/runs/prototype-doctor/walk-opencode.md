# h467: the name that did not take, OpenCode, 2026-12-31T19:31:00.448Z

# Form ok: control: "principal": "mirel" in the user file

**toasts at the start, before anything is typed**

~~~text
(none)
~~~

**/eidnara-status**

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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/data/fixture-config/eidnara/eidnara.jsonc; session ses_d326a5e0 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0) `
- Plugin startup: Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: mirel (from /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/eidnara/eidnara.jsonc, read at Dec 31, 2026, 7:31 PM)

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-ok

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-ok has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
This session reads as "mirel".
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zr11mk.

toasts while it was typed and answered: [toast info] Eidnara Memory: /eidnara-memory-mark was answered, but its text could not be shown in a terminal. The next terminal that opens its session shows it. To check Eidnara's plugin, run:
eidnara doctor
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-ok, page 1 of 1.
This session reads as "mirel": 1 of them are kept under that name, 0 for the project.

- mem_19ef6211f70d9705e6f43ced11f19e66
  block, yours: User stated: Answer me in short plain sentences without emoji, marked zr11mk.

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

**the plugin's log, its lines on a name or the configuration**

~~~text
(no such line)
~~~

**eidnara doctor --harness opencode, run in the person's shell**

~~~text
│
◇  Running doctor for OpenCode…
┌  Eidnara Doctor
│
◆  PASS OpenCode 1.19.6 installed
│
◆  PASS OpenCode version meets minimum 1.15.0 requirement
│
◆  PASS OpenCode reports version 1.19.6, the release the daemon's harness closure pins
│
●  Eidnara CLI v0.1.0
│
◆  PASS OpenCode config: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/opencode.json
│
◆  PASS Eidnara user config: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/eidnara/eidnara.jsonc
│
◆  PASS Eidnara user eidnara.jsonc parses as valid JSONC
│
◆  PASS Eidnara config loads successfully
│
◆  PASS Plugin registered in /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/opencode.json (file:///data/tsw/checkout/packages/opencode-plugin/dist/index.js)
│
●  Project: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-ok. Memory is kept under this path; another worktree or clone has its own.
│
●  Name: "mirel" (from /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/eidnara/eidnara.jsonc). A session that starts now keeps what you state under it; /eidnara-status says the name of an open session.
│
●  Fold authority: Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0)
│
●  A running Eidnara daemon applies a changed fold authority at a session's next quiescent bind; while another OpenCode instance holds the session, restart other OpenCode instances. If an OpenCode instance started the daemon from a different configuration root, run `eidnara daemon restart`.
│
●  Compaction check: file-based; the running server's resolved config may differ — `opencode debug config` is authoritative
│
◆  PASS No conflicts detected (compaction, DCP, OMO hooks)
│
●  Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
■  FAIL TUI sidebar plugin @eidnara/opencode is not registered (no tui.json at /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/opencode/tui.jsonc or /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/config/tui.jsonc)
│
●    Run 'setup' to register the TUI sidebar plugin
│
●  Log file: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybylt97gg9c/plugin.log (5 KB)
│
●  Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 9 / WARN 0 / FAIL 1
│
└  Found 1 issue(s) that need manual attention.


--- standard error ---

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 0 row(s), 0 with zr11mk: (nothing)
a route of "mirel" reads 1 row(s), 1 with zr11mk: mem_19ef6211 visible author="mirel" applies_to="mirel" User stated: Answer me in short plain sentences without emoji, marked zr11mk.
a route of "bren" reads 0 row(s), 0 with zr11mk: (nothing)
~~~

The second person's session was not opened: a route of her name reads 0 rows with the marker.


# Form none: control: no name written anywhere

**toasts at the start, before anything is typed**

~~~text
(none)
~~~

**/eidnara-status**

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
- Daemon: fold authority unadopted (intent eidnara); user config encoded:/data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/data/fixture-config/eidnara/eidnara.jsonc; session ses_d326a2d6 (last active unknown): 0 history_segments, coverage ordinal none, boundary absent, 0 pending drops, 0 tags, pending m1 delta false, last history_summarizer: none, publish failures: 0, surface inactive

### Fold Authority
- On disk: ` Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0) `
- Plugin startup: Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0)
- Daemon applied (session.status): not adopted yet; the session's first committed pass adopts it
- User config: daemon /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/data/fixture-config/eidnara/eidnara.jsonc, plugin /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/eidnara/eidnara.jsonc
- ⚠ configuration root mismatch: the daemon reads /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/data/fixture-config/eidnara/eidnara.jsonc and this plugin reads /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/eidnara/eidnara.jsonc; run `eidnara daemon restart`.

### Compaction Timing
- Firings 0, published 0, superseded before activation 0
- Best effort: validation rejected 0, invalidated 0, connect failed 0

Name: none

### Memory Project
- /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-none

**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.
~~~

**/eidnara-memory-mark list**

~~~text
Eidnara Memory

/data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-none has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.
~~~

**typed the sentence**

~~~text
Answer me in short plain sentences without emoji, marked zr12mk.

toasts while it was typed and answered: [toast info] Eidnara Memory: /eidnara-memory-mark was answered, but its text could not be shown in a terminal. The next terminal that opens its session shows it. To check Eidnara's plugin, run:
eidnara doctor
block of its request: (no block)
~~~

**the capture queue of the session, asked under each name**

~~~text
as no name: {"completed":2,"failed":0,"pending":0,"prepared":0,"state":"available"}
as mirel: {"completed":0,"failed":0,"pending":0,"prepared":0,"state":"available"}
~~~

**/eidnara-memory-mark list, behind the sentence**

~~~text
Eidnara Memory

1 memory of /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-none, page 1 of 1.

- mem_d97d47ce8b8feca3bc81b0fd66f89246
  block: User stated: Answer me in short plain sentences without emoji, marked zr12mk.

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

**the plugin's log, its lines on a name or the configuration**

~~~text
(no such line)
~~~

**eidnara doctor --harness opencode, run in the person's shell**

~~~text
│
◇  Running doctor for OpenCode…
┌  Eidnara Doctor
│
◆  PASS OpenCode 1.19.6 installed
│
◆  PASS OpenCode version meets minimum 1.15.0 requirement
│
◆  PASS OpenCode reports version 1.19.6, the release the daemon's harness closure pins
│
●  Eidnara CLI v0.1.0
│
◆  PASS OpenCode config: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/opencode.json
│
◆  PASS Eidnara user config: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/eidnara/eidnara.jsonc
│
◆  PASS Eidnara user eidnara.jsonc parses as valid JSONC
│
◆  PASS Eidnara config loads successfully
│
◆  PASS Plugin registered in /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/opencode.json (file:///data/tsw/checkout/packages/opencode-plugin/dist/index.js)
│
●  Project: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/d/p-none. Memory is kept under this path; another worktree or clone has its own.
│
●  Name: none. A session that starts now keeps what you state for the project.
│
●  Fold authority: Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0)
│
●  A running Eidnara daemon applies a changed fold authority at a session's next quiescent bind; while another OpenCode instance holds the session, restart other OpenCode instances. If an OpenCode instance started the daemon from a different configuration root, run `eidnara daemon restart`.
│
●  Compaction check: file-based; the running server's resolved config may differ — `opencode debug config` is authoritative
│
◆  PASS No conflicts detected (compaction, DCP, OMO hooks)
│
●  Pasted blocks, by the files that doctor reads: no new one is kept. With memory.pasted_text.enabled: true in your user configuration, fenced blocks of new messages can be kept for search. One that was kept before stays.
│
■  FAIL TUI sidebar plugin @eidnara/opencode is not registered (no tui.json at /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/opencode/tui.jsonc or /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/config/tui.jsonc)
│
●    Run 'setup' to register the TUI sidebar plugin
│
●  Log file: /data/tsw/tmp/h467.0O8N5U/t/os-bNOOfD/opencode-e2e-mybym2vnmzsz/plugin.log (5 KB)
│
●  Daemon storage is not checked for an explicit connection (host.connection_file).

│
│  Summary: PASS 9 / WARN 0 / FAIL 1
│
└  Found 1 issue(s) that need manual attention.


--- standard error ---

--- exit 1
~~~

**the store, read under each name**

~~~text
a route of no name reads 1 row(s), 1 with zr12mk: mem_d97d47ce visible author=null applies_to=null User stated: Answer me in short plain sentences without emoji, marked zr12mk.
a route of "mirel" reads 1 row(s), 1 with zr12mk: mem_d97d47ce visible author=null applies_to=null User stated: Answer me in short plain sentences without emoji, marked zr12mk.
a route of "bren" reads 1 row(s), 1 with zr12mk: mem_d97d47ce visible author=null applies_to=null User stated: Answer me in short plain sentences without emoji, marked zr12mk.
~~~

**the second person's new session (her file: "principal": "bren"), its first request**

~~~text
1 line(s) with zr12mk: mem_d97d47ce8b8feca3bc81b0fd66f89246: User stated: Answer me in short plain sentences without emoji, marked zr12mk.
(block of 485 bytes)
~~~


# done

