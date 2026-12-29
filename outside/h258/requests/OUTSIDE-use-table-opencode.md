OUTSIDE use: table of act by release, OpenCode (the harness moved alone under an installed Eidnara)

## What I need

Nothing. This is an outside seat's result table for the lead. The findings behind its column C are filed on their own: `OUTSIDE-use-opencode-2-loads-no-eidnara`, `OUTSIDE-use-opencode-2-way-back`, `OUTSIDE-use-doctor-opencode-2-could-not-be-executed`, `OUTSIDE-use-readme-install-script-gives-opencode-2`, `OUTSIDE-use-opencode-2-tool-mode-works`, `OUTSIDE-use-no-check-asks-the-harness-newest-release`.

## What I have

Seat h258 (use, ergonomics), 29 December, 12:07 to 13:14 UTC, host x86_64. Build: the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, built and installed by the README's Install block (eidnara-host SHA-256 `311d9aeb18e3…`), Node.js 24.24.0, npm 11.21.3. One person with a home of their own; OpenCode from `npm install -g opencode-ai@1.19.6` into the person's npm prefix; `eidnara setup --harness opencode` at a terminal, once, on 1.19.6. The model is scripted (a peer under Amazon Bedrock's name, after seat h253's rig; it refuses a request of more than 800,000 bytes as a 200,000-token model does); every request it got is kept. On 1.x OpenCode is driven over its own server (`opencode serve`, the HTTP API), on 2.7.0 by `opencode run --standalone`. One run a cell.

**The week on OpenCode 1.19.6** (`out/week-o.json`): two sessions, fifteen typed rules, a correction of rule 3, a fold at the seventh long turn, two notes of the agent, a to-do list, a search, a last rule that waited.

**The moves.** Only the harness moved, by its own command where it has one; no step of the README's update section was done.

| Column | Release | How it got there | The daemon |
|---|---|---|---|
| A | 1.19.6 | the install (the README's release, and `opencode-ai`'s tag `latest` on npm) | up since the week, holds its copy of OpenCode 1.19.6 |
| B | 1.19.5 | `opencode upgrade 1.19.5` (6 s) | left up; its calls go out as `opencode/1.19.6` |
| C | 2.7.0 | `opencode upgrade --major` (8 s), the command that 1.19.6 names at every `opencode upgrade` and that `/update` on its home screen runs; published 08:51 UTC today | left up; nothing of OpenCode 2 reaches it |
| D | 1.19.6 | back from C: `opencode uninstall --force`, then `npm install -g opencode-ai@1.19.6` (the README's line alone fails with `EEXIST`, `opencode upgrade 1.19.6` with `notarget`) | left up |
| E | 1.18.35 | `opencode upgrade 1.18.35` | stopped first with `eidnara daemon stop`, as a restart of the machine leaves it; the 1.18.35 session starts it; `opencode/1.19.6`, the copy from before |

**Act by release.** "=" is "worked as in column A". The figures are those of the cell.

| Act | A 1.19.6 | B 1.19.5 | C 2.7.0 | D 1.19.6, back | E 1.18.35, daemon restarted |
|---|---|---|---|---|---|
| Open the old (folded) session, type a line | answered; the request holds the block, 5 tools, 7 marks of a summary | = (16 marks) | **failed with a word**, OpenCode's: `Error: Input is too long for requested model.`, exit 1; the request is the whole unfolded history, 1,398,657 bytes | = (27) | = (36) |
| State a rule | read for memory in 3 s; given to the next new session | = | old session: the same error. New session: answered "Noted.", **failed without a word**: no capture call, nothing stored | = | = |
| Correct one | the new word is given to the next session, the old rule is not | = | as the rule: **failed without a word**; the old rule is still given on D | = | = |
| Fold (long turns until the request is shortened) | summarizer asked 3 times; request from 31 to 11 messages | = (33 to 11) | **failed with a word**, OpenCode's: 4 of 4 long turns refused with the same error; 0 summarizer calls | = (33 to 11) | = (33 to 9) |
| OpenCode's own compaction, once | `POST /session/ID/summarize` answers `200 true`; OpenCode sends its own whole history (854,319 bytes), the model refuses it, no word; the session goes on with Eidnara's summaries | = (1,305,295 bytes) | not run as such; `/compact` typed to `opencode run` went out as a message and met the same error | = (1,903,833) | = (2,502,481) |
| A typed line behind it | answered, with block, tools and summaries | = | **failed with a word**: the same error | = | = |
| Search (`eidnara_search`) | "Found 10 results" | = | old: the error. New: **failed with a word**, the agent's: `NO SUCH TOOL eidnara_search; tools: edit, glob, grep, question, read, shell, skill, subagent, websearch, write, execute` | = | = |
| Mark a memory (`/eidnara-memory-mark …`) | "Eidnara Memory: Applied mark_stale: it no longer holds…"; listed as "stale, not in block"; not given later | = | **failed without a word**: the line went to the model as a user's text, which answered "Noted." | = | = |
| `/eidnara-status` | the status text | = | **failed without a word** by `opencode run`: sent to the model as text. In OpenCode 2's terminal the line shows `No matching commands` and is not sent | = | = |
| To-do list (`todowrite`, OpenCode's own tool) | answered; the list stands in the next request | = | **failed with a word**: old session, the same error; OpenCode 2 offers no `todowrite` | = | = |
| A new session, type a line | block with the rules in force, 5 tools | = | **failed without a word** in `opencode run`: answered, with no block, no tool of Eidnara's, the string "eidnara" 0 times. OpenCode 2's terminal has a word of its own at start: `Plugin failed: /…/@eidnara/opencode` / `Run /plugins to view details.` | = | = |
| New session: a note of the agent | "Saved session note #3." | = | **failed with a word**, the agent's: `NO SUCH TOOL eidnara_note; …` | = | = |
| The waiting message of the week | stored once the model answered; listed with `block:` and given | = | cannot be asked | = | = |
| Close | no line on stderr; 0 lines at WARN or ERROR in OpenCode's log that name Eidnara | = | one line `level=WARN message="failed to load plugin" target=/…/@eidnara/opencode` at each start of a server | = | = |
| `eidnara doctor --harness opencode` | exit 0, `PASS 11 / WARN 0 / FAIL 0` | exit 0, `PASS 11`, with "This is OpenCode 1.19.5. The daemon makes its own OpenCode model calls with its copy of OpenCode 1.19.6 from before." | exit 1, `PASS 8 / FAIL 1`: "OpenCode CLI was found at … but could not be executed" | exit 0, `PASS 11` | exit 0, `PASS 10` before the session, `PASS 11` behind, with the sentence of B for 1.18.35 |

In four classes, over the 14 acts (the doctor's row is no act): columns B, D and E, worked as before 42 of 42 cells; column C, worked as before 0; failed with a word 6 (four times the error of OpenCode's, twice the scripted agent's "NO SUCH TOOL"; none a word of Eidnara's); failed without one 5 (a rule, a correction, a mark, the status, the new session's request); not run or not askable 2; and the close, which worked and left its line in OpenCode's log.

Two more runs on 2.7.0 stand in the findings and not in the table. A new session that grows by long turns ends at its 17th turn under the `compaction` key that Eidnara's setup wrote (0 requests of OpenCode's own compaction among 21), and with the key out OpenCode 2 starts its own compaction at the 9th. And the README's tool mode, registered with `opencode mcp add`, answers Find and Read there (5 of 5 calls), which is what a person on OpenCode 2 can have today.

One thing of the rig's, the same in B, D and E: the first line typed in the old session there is answered by the scripted agent with the to-do list's last result, which stands last in that request; it is no change between releases.

**The four counts.**

1. Requests to the model in which the block, the tools or the fold's summary were missing. On 1.19.6, 1.19.5 and 1.18.35: 0 of 110 conversation requests of 12 sessions lacked the block, 0 lacked a tool of Eidnara's or `todowrite`, 0 of the 78 requests of the old session lacked the summaries. On 2.7.0: 8 of 8 requests of the new session lacked the block, every tool of Eidnara's and `todowrite`; 13 of 13 requests of the old session were the whole history without a summary, and each was refused.
2. Errors in the harness's own log that name Eidnara (`~/.local/share/opencode/log/opencode.log`, kept as `out/opencode-own-log-o.log`): 78 lines at WARN by 13:14 UTC, all from 2.7.0: 76 `failed to load plugin`, one at each start of a server, and 2 of the tool mode's server while the daemon was stopped (`mcp transport error`, `mcp reconnect failed`); 0 from the 1.x releases. (37 more lines at WARN or ERROR name no Eidnara: 22 `Failed to drain Session`, 5 `background compaction failed`, 4 `stream error`, 4 `process`, 2 `update check failed`.)
3. Names, events and files of the harness that the plugin, the CLI or the README read, and a release changed. Between 1.18.35, 1.19.5 and 1.19.6: 0; the `Hooks` interface of `@opencode-ai/plugin` is the same 322 lines in all three, and the 8 hooks the plugin sets (`chat.message`, `chat.params`, `command.execute.before`, `experimental.chat.messages.transform`, `experimental.chat.system.transform`, `experimental.session.compacting`, `experimental.text.complete`, `tool.execute.after`) beside `config`, `tool`, `event` and `dispose` stand in each. In 2.7.0: 8.
   - the plugin module's form (a default export with `id` and `effect` or `setup`), so the plugin is refused whole;
   - the package (`opencode-ai` to `@opencode/cli`, whose `bin/opencode` keeps `npm install -g opencode-ai@1.19.6` from installing);
   - what `opencode --version` prints (`1.19.6` to `opencode v2.7.0`), which the doctor and setup read;
   - the session store: OpenCode 2 keeps its own line of each session from its first start, in the same `opencode.db`, and neither program sees what was typed in the other;
   - the HTTP API that `opencode serve` gives ("Start the v2 API and web server");
   - `opencode run --command`, which the README names twice for Eidnara's commands, is no flag of 2.7.0's `run`;
   - `opencode export`, which the README names for a memory's time, is `opencode session export`;
   - `opencode attach`, which the README names four times, is no command of 2.7.0 (`out/opencode-270-names.txt`).
4. Sentences of the README or the doctor that name a release which is no longer the one in use, on 2.7.0: 5.
   - README table: "OpenCode 1.19.6 | `@eidnara/opencode` | supported", and no sentence anywhere on OpenCode 2.
   - README: "For OpenCode, install release 1.19.6: with npm (…), with OpenCode's own install script, or from its release archive for Linux x64. All three hold the same program." The script gives 2.7.0.
   - README: "A daemon that it starts goes on with the copy from before, where there is one, so an upgrade of OpenCode does not stop the folding by itself." This upgrade stops it.
   - README: "`eidnara doctor --harness opencode` names another release by its version". Not for 2.7.0.
   - The doctor: "OpenCode CLI was found at … but could not be executed".
   On 1.19.5 and 1.18.35: 0; the doctor's sentence there names both releases rightly.

**What I expected and did not find.** Within 1.x nothing broke: 1.19.5 and 1.18.35 with the daemon up, and 1.18.35 with the daemon restarted, did every act as 1.19.6 did, the fold included, with the daemon's copy of 1.19.6. The release did not move by itself while `opencode serve` ran (1.18.35 before and behind the acts).

**Limits.** One person, one run a cell; 2.7.0 alone of the 2.x line, by `opencode run --standalone` and one look at its terminal's start screen; the old session's refusal on 2.7.0 rests on the scripted model's bound, which stands for a 200,000-token window; the person's data root always held a copy of OpenCode 1.19.6 from the week.
