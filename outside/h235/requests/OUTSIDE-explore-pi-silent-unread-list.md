OUTSIDE explore: a Pi session says nothing where the list of transient tools cannot be read, and the README says that the session says so once

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h235 (explore, fields), host x86_64. Build: the default branch's tip `ede865e16`, which holds #2123 (`ba46d9455`), built and installed by the README's Install block; Pi 1.12.0 and OpenCode 1.19.6 from npm, Node.js 24.24.0, Bun 1.3.14; a scripted model behind a proxy that answers as Bedrock.

**The sentence.** README, Configuration, lines 1478 to 1481 at `ede865e16`: "Where Eidnara cannot read the list, or cannot read your file whole, it treats every tool's result as transient until you repair the file: no tool result of the session is kept, summarized or captured, and the session and `eidnara doctor` say so once, with the file and the cause."

**The run.** The user's file of the cell (`$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`), with a list that is a string where the schema asks for an array:

```
{ "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "context_researcher": { "disable": true }, "source_capture": { "enabled": true },
  "retention": { "transient_tools": "read" } }
```

1. A Pi session over `pi --mode rpc` in a repository of its own, 13 tool calls (`canary_say` of the seat's own extension, `read`, `bash`, `eidnara_note`, `eidnara_memory`, `eidnara_search`): `bash cell.sh a pi-bad pi bad TE` of the seat's rig. Pi sent three `notify` requests in the whole session, word for word: "This request went out without the project's memory: Eidnara's daemon is not up yet." and the two answers of `/eidnara-status`. `grep -c -i transient` over the session's record: 0. `/eidnara-status` at the end names no list and no tool (Module Cache, Tail Hygiene, Memory Project, "Capture is on").
2. The same file under Pi's own terminal (`pi --model ... -e canary-pi.ts` at a pseudo terminal of 200 columns, one typed "Hello.", then the end): the screen shows Pi's banner, "Hello.", "Noted.", the footer `eidnara: 4.8K (3%) · on`, and no notice. `grep -c -i transient` over the screen: 0.
3. What the product did meanwhile: every one of the 13 tool results of the session has a row with no text (`select count(*), sum(length(source_bytes)=0) from tags where kind='tool_result'` on the cell's `store.db`: `13|13`), the result of `bash` among them, which the person never listed; the control word of that result stands in no file under the data root (the seat's scan of every file and every cell of every table). So the part "treats every tool's result as transient" holds, and no summary of this session will hold a tool's output.
4. Who does say so: the plugin's log, `$TMPDIR/eidnara-1001/pi/eidnara.log`, one line: `[2026-12-29T05:31:57.076Z] [eidnara][pi] WARN config: [user config] <file>: /retention/transient_tools is not an array, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again`; `eidnara doctor --harness pi`, as `▲ WARN [user config] <file>: /retention/transient_tools is not an array, so ...`; and OpenCode's terminal with the same file, as a notice "Eidnara config warning: ... - [user config] <file>: /retention/transient_tools is not an array, so retention.transient_tools cannot be read and every tool's result is transient: ..." (the screen of `opencode` at a pseudo terminal; `grep -c -i transient`: 1). A client of `opencode serve` that is no terminal got no such notice in its event stream (0 in the session's record), which is as the README says of OpenCode's terminal.

So for Pi the sentence is contradicted in its last part: the session does not say so, at its start, at a tool's result, or in `/eidnara-status`. A person who mistypes the list in Pi gets a session whose summaries and captured sources silently hold no tool output at all, until they think of the doctor.

**Where it stands.** `packages/pi-plugin/src/config/index.ts:610` puts the sentence first among the loader's warnings ("First, since the start toast and the doctors show a few warnings alone"). `packages/pi-plugin/src/index.ts`, `logPiConfigLoad` (line 568), writes each warning to the plugin's log with `warn`, and nothing else reads them. The three `session_start` handlers that notify (lines 1104 to 1140) speak of a home directory, of a refused configuration (`admission.status`) and of a project file that is not read; none speaks of `unreadTransientTools`. The tests of #2123 hold the loader (`warnings[0]` in `config/index.test.ts:214`), the two doctors and OpenCode's terminal (`tui/index-config-refusal.test.ts:508`), and no Pi session.

**The failing test.** On my branch `eid-outside/eid-1/outside-h235-fields`: `packages/pi-plugin/src/index-transient-unread.test.ts`, 2 tests on the plugin's own runtime with a `notify` of the test's own. `bun test src/index-transient-unread.test.ts` in `packages/pi-plugin` at `ede865e16`: "1 pass 1 fail": `says once, with the file and the cause, that every tool's result is transient` fails with "Expected length: 1 Received length: 0"; `says nothing of the list where it can be read` passes. `bun run typecheck` and `bun run lint` of the package pass with the file.

**What I would change.** Either of two, the first being the smaller: (a) in the Pi runtime, one more `session_start` handler beside the one for an unread project file, which notifies once a runtime with the loader's own sentence (`loaded.warnings` already holds it; about ten lines), and one line in `/eidnara-status`; or (b) take "the session and" out of the README's sentence for Pi and name the doctor and the log. I would take (a): the state is one in which the product keeps less than the person believes, and the doctor is not where a person looks first.

**Limits.** One run a surface; Pi 1.12.0 alone; the model is a script. The run shows what Pi was told to show, by its RPC requests and by its screen; it does not show a Pi with another extension that turns log lines into notices.

**Added 06:34 UTC, behind the lead's answer of 06:03: the change (a) as a prototype, with the tip beside it.** On my branch, commit `c20f5a091`, 14 lines in two files: the loader hands its sentence on as `unreadTransientTools` (`packages/pi-plugin/src/config/index.ts`), and the runtime notifies it at the first `session_start` with an interface, once a runtime (`packages/pi-plugin/src/index.ts`, beside the handler for an unread project file).

| | the tip `ede865e16` | the prototype |
|---|---|---|
| the test of the branch (`bun test src/index-transient-unread.test.ts`) | 1 pass, 1 fail | 2 pass |
| a Pi session over RPC with the list that is no array (`pi-bad`, `pi-bad2`): `notify` requests of the session | 3, none of the list | 4, one of them "Eidnara config warning: <file>: /retention/transient_tools is not an array, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again" |
| Pi's own terminal with the same file | no notice | "Warning: Eidnara config warning: <file>: /retention/transient_tools is not an array, so ..." |
| `bun test` of `packages/pi-plugin` | | 1454 pass, 0 fail (83 s); `bun run typecheck` and `bun run lint` pass, and `packages/cli` type-checks |

One run each. The prototype was run as the package's built `dist` put in the place of the installed one, on the same daemon build; the installed one was put back. It adds no line to `/eidnara-status`, and it does not tell a session that changes its project with `/cd` a second time, since the user's file is the same one.
