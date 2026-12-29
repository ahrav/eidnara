OUTSIDE use: a list that cannot be read makes every tool transient, and in Pi the session never says so (the README says it does)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build origin/main d8ffb485e installed by the README's Install block, host x86_64, Pi 1.10.0, OpenCode 1.19.6, a scripted model, a tool server `crm` and the shell. A made-up word that each tool prints is looked for in every file under `$XDG_DATA_HOME/eidnara`.

**The sentence.** README, Configuration, lines 1566 to 1569: "Where Eidnara cannot read the list, or cannot read your file whole, it treats every tool's result as transient until you repair the file: no tool result of the session is kept, summarized or captured, and the session and `eidnara doctor` say so once, with the file and the cause."

**What I saw.** The first half holds on every run. The second half holds for `eidnara doctor` and for OpenCode's terminal, and not for a Pi session nor for OpenCode without its terminal.

How a person gets there: the task "the shell alone, when it runs one command". The README names no way to say it, so the person tries what other harnesses take. The list `["customer_lookup", "issue_token", "bash(printf *)", "bash:printf", "bash printf*"]` (run 06):

```
== p06 said (notices, errors, and status lines that name the list):
tool calls run: 3
  zqp06c  eidnara: NONE  | tmp: none | harness-store files: 1
  zqp06t  eidnara: NONE  | tmp: none | harness-store files: 1
  zqp06b  eidnara: NONE  | tmp: none | harness-store files: 1
```

The shell's output is gone from the store, so the person's own test ("run the command, look for its output") passes and `bash(printf *)` looks like the right spelling. In truth entry 2 made the whole list unreadable, and the results of every tool of every session started from then on are left out of the history, the summaries and capture: I ran the two `crm` tools and the shell, and the doctor's line says every tool, so `read`, `grep` and the rest as well. Nothing a later fold or memory would have taken from a tool's output is there, until somebody runs the doctor. The same holds for a value that is one name and no list (`"transient_tools": "mcp__crm__customer_lookup"`, run 09), and by the doctor's words for an entry that stands twice, as a pasted line does (`["bash", "mcp__crm__*", "bash"]`: "entry 2 of /retention/transient_tools repeats an earlier one, so retention.transient_tools cannot be read and every tool's result is transient"; doctor alone, no session run).

What each surface said of it, word for word or not at all:

| Surface | Said |
|---|---|
| Pi, RPC mode (every `notify` of the session, run 06 and run 09) | nothing of the list |
| Pi, the real terminal under a pty: at its start, behind a typed message, in `/eidnara-status` (`run/p18.typescript`, `run/p18b.typescript`) | the word "transient" stands 0 times on the screen |
| OpenCode, `opencode serve` (every toast of the session) | nothing |
| OpenCode, the real terminal under a pty (`run/o18.typescript`) | a notice at its start: "[user config] …/eidnara.jsonc: entry 1 of /retention/transient_tools is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, … so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, sum…" |
| `/eidnara-status`, both harnesses | nothing of the list |
| `eidnara doctor`, both harnesses | `WARN [user config] …: entry 2 of /retention/transient_tools is not a tool name of 1 to 256 bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again` |
| the plugin's log (`$TMPDIR/eidnara-<uid>/pi/eidnara.log`, `…/opencode/eidnara.log`) and the daemon's (`$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, as `daemon: config warning: …`) | the same line |

The other three spellings of "one command" are the opposite case: `["bash:printf", "bash printf*", "bash printf %s … | rev"]` (run 22) is a readable list that matches nothing, the shell's output is kept (`context/store.db-wal`), and the doctor says `PASS 9 / WARN 0 / FAIL 0`. So of four spellings a person tries for one task, three keep the text without a word and one drops every tool's text without a word in the session.

**Where it stands.** Pi: `packages/pi-plugin/src/index.ts`, `logPiConfigLoad` hands each configuration warning to `warn()`, which writes the log and nothing else (the `unreadTransientTools` warning is put first in `packages/pi-plugin/src/config/index.ts`). Pi does show another class at its start: the unparseable file of run 08 brought `notify(warning): "Eidnara config warning: configuration unresolved. …"`, so the road exists. OpenCode: the warning list is shown by `showConfigWarningsOnMount` in `packages/opencode-plugin/src/tui/index.tsx` alone, so a client without the terminal plugin gets none: `opencode serve` (every toast) and `opencode run "Good morning."` (77 bytes of output, exit 0, `run/o31.run.out`) said nothing; the web client I did not run. Pi's print mode said nothing either (`pi -p`, 12 bytes, `run/p31.print.out`). The daemon's side: `crates/daemon/src/config.rs`, `TierConfig::lists_tools_in`, sets `TransientTools::every()` and adds the warning to its own.

**What I would change.** (1) Pi: a `notify(warning)` once at the start of a session whose list is unreadable, as the unresolved-configuration notice already is. (2) OpenCode: the same text as a toast from the server plugin, as "This request went out without the project's memory" is, so that a client without the terminal plugin gets it. (3) `/eidnara-status` in both: "Transient tools: every tool, because the list cannot be read (<cause>)". (4) The cause for an entry with a command in brackets could name what the person wanted: "an entry names a tool and no command; `bash` makes every result of the shell transient"; an entry with a space or a colon in it, which is readable today and matches no tool, could get a WARN of the doctor in the same words. (5) Until then the README's sentence should read "`eidnara doctor` and OpenCode's terminal say so", and the paragraph should say that a tool cannot be listed for one command.
