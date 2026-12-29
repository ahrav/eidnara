OUTSIDE use: table of act by release, Pi (the harness moved alone under an installed Eidnara)

## What I need

Nothing. This is an outside seat's result table for the lead. It found no break for Pi.

## What I have

Seat h258 (use, ergonomics), 29 December, 12:07 to 12:59 UTC, host x86_64. Build: the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, built and installed by the README's Install block (eidnara-host SHA-256 `311d9aeb18e3…`), Node.js 24.24.0, npm 11.21.3. One person with a home of their own; Pi from `npm install -g --ignore-scripts @earendil-works/pi-coding-agent@1.10.0` into the person's npm prefix; `pi install`, `eidnara doctor --harness pi --force` and `eidnara setup --harness pi` at a terminal, as the README has them, once, on 1.10.0, and never again. The model is scripted (a peer under Amazon Bedrock's name that answers the conversation, the extractor, the reader of statements and the summarizer, after seat h253's rig); every request it got is kept. Pi is driven over its RPC mode. One run a cell.

**The week on Pi 1.10.0** (`out/week-p.json`): two sessions, fifteen typed rules, a correction of rule 3, a fold at the sixth long turn, two notes of the agent, a to-do list, a search, a last rule whose reading the model held back so that it waited.

**The moves.** Only the harness moved; no step of the README's update section was done (no `eidnara daemon stop`, no second `pi install`, no `doctor --force`, no setup).

| Column | Release | How it got there | The daemon |
|---|---|---|---|
| A | 1.10.0 | the install (README: "CI tests 1.10.0") | up since the week, holds its copy of Pi 1.10.0 |
| B | 1.12.0 | `pi update` (Pi's own command, 4 s: "Updated pi from 1.10.0 to 1.12.0") | left up; its calls go out as `pi/1.10.0` |
| C | 1.7.0 | `npm install -g --ignore-scripts …@1.7.0` (Pi has no command to go back) | left up; `pi/1.10.0` |
| D | 1.7.0 | as C | stopped first with `eidnara daemon stop`, as a restart of the machine leaves it; the 1.7.0 session starts it; `pi/1.10.0`, the copy from before |
| E | 1.12.0 | `pi update` from 1.7.0 | stopped first; the 1.12.0 session starts it; `pi/1.12.0` |
| F | 1.10.0 to 1.12.0 | `pi update` in a second shell while the old session was open and had answered once | up; the open session went on |
| G | 1.12.0 | `pi update`, then `eidnara setup --harness pi` with a summarizer that only 1.12.0's list has (`amazon-bedrock/us.anthropic.claude-sonnet-5-6`) | up on its copy of 1.10.0 |

1.12.0 is the newest release on the registry today and 1.7.0 is the one below the README's floor ("Pi 1.8.0 or a later 1.x").

**Act by release.** "=" is "worked as in column A". The figures are those of the cell.

| Act | A 1.10.0 | B 1.12.0 | C 1.7.0 | D 1.7.0, daemon restarted | E 1.12.0, daemon restarted |
|---|---|---|---|---|---|
| Open the old (folded) session, type a line | answered; the request holds the block, 5 tools, 7 marks of a summary | = (15 marks) | = (23) | = (31) | = (39) |
| State a rule | read for memory in 3 s; given to the next new session | = | = | = | = |
| Correct one | the new word is given to the next session, the old rule is not | = | = | = | = |
| Fold (long turns until the request is shortened) | summarizer asked 5 times; request from 35 to 7 messages | = (37 to 9) | = (37 to 9) | = (37 to 9) | = (37 to 9) |
| Pi's own compaction, once (RPC `compact`) | `{"success":false,"error":"Compaction cancelled"}`, no notice | = | = | = | = |
| A typed line behind it | answered, with block, tools and summaries | = | = | = | = |
| Search (`eidnara_search`) | "Found 10 results" | = | = | = | = |
| Mark a memory (`/eidnara-memory-mark mark_stale ID --yes`) | listed as "stale, not in block"; not given to the next session | = | = | = | = |
| To-do list (`todowrite`) | answered; the list stands in the next request | = | = | = | = |
| A new session, type a line | block with the rules in force, 5 tools | = | = | = | = |
| New session: a rule, a correction, a search, a note, a mark | each as in the old session | = | = | = | = |
| The waiting message of the week | stored once the model answered; listed with `block:` and given | = | = | = | = |
| Close | no line on stderr, 0 `extension_error` events | = | = | = | = |
| `eidnara doctor --harness pi` | exit 0, `PASS 9 / WARN 0 / FAIL 0` | exit 0, `PASS 9` | exit 1, `PASS 7 / FAIL 1` | exit 1, `PASS 6 / FAIL 1` before the session, `PASS 7 / FAIL 1` behind | exit 0, `PASS 8` before, `PASS 9` behind |

Column F (`out/acts-p-r1100open.json`): the open session answered the line typed behind the move, then a rule, a correction, a fold (summarizer asked 5 times, as `pi/1.12.0`), a search and a mark, each as in column A; 15 of 15 requests with block, tools and summaries; 0 `extension_error` events.

Column G (`out/say-p-nm-old.json`, `out/setup-p-newmodel.txt`): the fold worked; 5 summarizer calls went to `us.anthropic.claude-sonnet-5-6` by the daemon's copy `pi/1.10.0`, whose own list does not hold that model (`out/pi-models-1.10.0.txt` against `out/pi-models-1.12.0.txt`); 11 capture calls went to the same model by the session's `pi/1.12.0`.

Pi's terminal interface, at a pseudo terminal, once on each of 1.12.0, 1.10.0 and 1.7.0 (`out/tui-p-r1120b.txt`, `tui-p-r1100b.txt`, `tui-p-r170c.txt`): a typed line, `/eidnara-status`, `/eidnara-memory-mark list zarquon07`, `/todos`, `/quit`. On each release the line was answered, the footer showed `eidnara: 0 (0%) · on` and then the session's size, the status dialog opened (`⚡ Eidnara Status v0.1.0`, `Context …`), the list showed "1 of 29 memories … with \"zarquon07\"" and its row, Pi ended with exit 0, and the word "error" stands 0 times in the three records.

One cell of these three is a failure with a word, and the word is right. The looks at 1.10.0 and 1.7.0 came behind column G, so the user's file named a summarizer that only 1.12.0 lists; there the footer reads `eidnara: 0 (0%) · on Memory capture: Pi has no model amazon-bedrock/us.anthropic.claude-sonnet-5-6` from the first request on, as the README says it would ("says in the session and in `/eidnara-status` which name Pi does not have"). A person who goes back a release behind choosing a model of the newer one loses capture until the name is changed, and is told so on the line under the editor.

In four classes, over the 13 acts of the table (the doctor's row is no act): worked as before 65 of 65 cells, and every act of F and G; worked otherwise 0; failed with a word 0; failed without one 0.

**The four counts.**

1. Requests to the model in which the block, the tools or the fold's summary were missing: 0 of 149 conversation requests of the 18 sessions behind a move lacked the block; 0 of 149 lacked a tool of Eidnara's or `todowrite`; 0 of the 108 requests of the old session lacked the summaries. (The block is told from Eidnara's guidance text by its lines "User stated: …": in the 64 requests short enough to be kept whole, the mark count of 3 and that line went together 64 times of 64.)
2. Errors in the harness's own record that name Eidnara: 0 `extension_error` events in 20 session records; stderr empty at each open and each close.
3. Names, events and files of the harness that the plugin reads and a release changed: 0. The plugin hears 18 events and calls 6 methods of Pi's extension interface (`rg 'pi\.on\("' packages/pi-plugin/src`); each is declared in `dist/core/extensions/types.d.ts` of 1.7.0, 1.8.0, 1.10.0 and 1.12.0, and the 41 declared events are the same set in all four. The session file that 1.12.0 wrote was opened by 1.7.0 and back, 4 moves of 4.
4. Sentences of the README or the doctor that name a release which is no longer the one in use: 2, both small.
   - Columns B and G, the doctor: "PASS Pi 1.12.0 and the Node.js that runs it are, file by file, what the daemon's own Pi calls need. A session on it gives the daemon a copy". The daemon that was up made its calls as `pi/1.10.0` (5 of 5 summarizer calls in B, 5 of 5 in G). The README has the sentence for it ("Behind an upgrade of Pi alone the daemon goes on with the release that it holds, until it is stopped and a Pi session starts it"); the doctor for Pi names no release that the daemon holds, where the doctor for OpenCode does in the same case ("This is OpenCode 1.18.35. The daemon makes its own OpenCode model calls with its copy of OpenCode 1.19.6 from before.").
   - Columns C and D, the doctor: "FAIL Pi 1.7.0 is older than required 1.8.0, the floor of the `@earendil-works/pi-coding-agent` range @eidnara/pi declares; older hosts may not load the extension. Run `pi update` (or `npm install -g @earendil-works/pi-coding-agent@latest`).", exit 1, on a Pi that loaded the extension in 6 sessions of 6 and sent 48 of 48 requests with block and tools. The warning is the cautious side and its cure is right; the session itself, `/eidnara-status` and `eidnara daemon status` say nothing of the release.

**What I expected and did not find.** My bet named the fold as the likeliest act to fail on another release, since the daemon makes its own Pi calls with a pinned copy. It did not fail: the daemon keeps a verified copy of the release it last ran, takes it again behind a restart under a Pi it has no closure for (column D), and takes a new copy from a Pi it knows (column E). On 1.7.0 I expected a refusal or a silence; the extension loaded and worked.

**Limits.** One person, one run a cell, the acts in RPC mode and one short look at Pi's terminal interface on three releases, npm installs alone (not Pi's own installer, which pins dependencies), Linux x64, a scripted model. The person's data root always held a copy of Pi 1.10.0 from the week; a person whose first session was on 1.7.0, or on a release newer than 1.12.0, is another case that this table does not cover. No release newer than the closures exists today, so the move a week from now is not established by it.
