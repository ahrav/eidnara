OUTSIDE use: what waited three months is read the moment Pi opens, becomes 35 rules dated today, and nothing says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run and its clock are described in `OUTSIDE-use-gone-paths-given-as-current`.

**Before I left** (the product's clock read 27 September 2026): on the last day the scripted provider answered capture with a sentence in place of JSON, so what I typed waited: 30 typed lines in Pi (`Keep the station ZQ01 in the northern group.` to `ZQ30`) and 7 in OpenCode. Pi's `/eidnara-status` said, word for word: `60 messages wait to be read for memory, the oldest since Sep 27, 2026, 7:05 PM. A long one counts as several.` The store held 74 waiting rows (`memory_capture_jobs`, 37 of `user`, 37 of `assistant`). I closed the terminals and ran `eidnara daemon stop`.

**When I came back** (real clock, 28 December 2026, 92 days later; the provider well again):

| step | typed | what the product did | what any surface said |
|---|---|---|---|
| 1 | `eidnara doctor --harness pi` in the project, daemon stopped | nothing | `Summary: PASS 9 / WARN 0 / FAIL 0`, no word of 74 rows that wait |
| 2 | `pi -c` at 19:09:46 | the daemon started at 19:09:47; between 19:09:48.5 and 19:09:49.3 eight capture requests carrying 60 messages (30 typed lines, 30 replies) left for the model, before I typed anything; waiting 74 → 14 | nothing on the screen; footer `eidnara: 3K (2%)` |
| 3 | `/eidnara-status` | | `Counts: 0 history_segments · memories 90` (it had said `memories 65, 5 by search alone`); no line about waiting any more |
| 4 | `opencode -s ses_f1bb…`, then a first typed line at 19:14:15 | seven capture requests carrying 16 messages, 19:14:17 to 19:14:19; waiting 14 → 0 | nothing; sidebar `Memories 91, 1 by search alone` |
| 5 | `eidnara daemon status` | | `Capture queue: waiting 0, leased 0, retrying 0, paused 0, prepared 0`, `since the daemon started, stored 82` |

So the count of what waited fell from 74 to 0 and 35 statements of 27 September became rules, with not one word on any of five surfaces. (They were not lost: the README's sentence "When you come back to a project and a model is set, what still waits there is read" held, at 92 days. In Pi it was read at the open and not "behind your next message". Where a timer ran Pi in another project of the same data home meanwhile, the outcome is the opposite one: `OUTSIDE-use-timer-gives-up-what-waited-elsewhere`.)

**What that does to memory.**

1. The 35 are the newest rows of the project. `/eidnara-memory-mark list` opens with them: `96 memories of …/saltmarsh, page 1 of 20.` and pages 1 to 7 are `block: User stated: Keep the station ZQ35 in the northern group.` and so on. The first request of the next new Pi session (seq 324) held 90 rule lines, these 30 among them; OpenCode's five followed.
2. Where the block dates its lines (it does once a named file is listed), they carry the minute of the reading, not of the typing: `User stated: Keep the station ZQ01 in the northern group. [2026-12-28T19:09Z]`, under the block's own note "A User stated line below that ends with a time in square brackets was recorded then, at or after the user made it. A statement made after a file's last change is newer than that file". The same block listed `README.md (… last changed 2026-12-05T10:00Z)`. So the agent is told that sentences I typed on 27 September are newer than a file a colleague committed on 5 December. The queue's own row held the typing time (`created_at_ms`, 27 September) until the read. The plainest case, on a copy of the second project: I typed `Until Friday, skip the slow kelp count.` on the Sunday the clock read 27 September (the Friday meant is 2 October); it waited; on Monday 28 December the block of a new session gave the agent `User stated: Until Friday, skip the slow kelp count. [2026-12-28T20:23Z]` beside `User stated: Keep the kelp beds on the eastern map. [2026-09-27T19:49Z]`, a rule that had been read on its day (`runs/lab2-h-return-new-block.txt`). By the block's own note the Friday is now 1 January 2027.
3. They take the room of older rules. In that dated block (seq 404, `runs/t5-pi-block-with-named-file.txt`) 71 of 92 rule lines were listed and 21 left out under `ALSO_IN_MEMORY … further statements of the user`: all 9 live rules of 31 July, all 10 of 2 August and 2 of 4 August. The 50 lines dated 28 December (35 that had waited, 15 I restated that day) stood; rules that had been given to every session for two months did not.
4. A person cannot look first from inside Pi. The count is in `/eidnara-status`, and `drop-waiting` is `/eidnara-memory-mark drop-waiting`; both are typed inside a session, and opening the session is what sends the text. The README's advice "Look at that count before you change a key or a sign-in" cannot be followed there: after three months the 60 messages went to whatever provider and key the returning session had, in the first two seconds. A second small project showed where the ways are (next section). OpenCode is otherwise: on a fourth small project its `/eidnara-status` said `8 messages wait to be read for memory, the oldest since Sep 27, 2026, 8:29 PM.` with nothing sent, and `/eidnara-memory-mark drop-waiting --yes` as the first act dropped the 8 unread (`shots/lab4-return-status.txt`, `shots/lab4b-return-drop.txt`).

**A second project, four copies of one data root, each with 12 messages (6 typed lines) that waited since 27 September** (`runs/lab2-*.txt`, `shots/lab2-*.txt`; the `context` directory copied while stopped, as the README says for another data home):

| copy | typed on 28 December | capture requests that left | what it said |
|---|---|---|---|
| a | `eidnara daemon start`, `eidnara daemon status` (no terminal opened) | 0 | `Capture queue: waiting 0, leased 0, retrying 12, paused 0, prepared 0; oldest 92 d; sampled 6 s ago`. The way to look first exists; the word a person looks for, "waiting", stands at 0. `eidnara doctor --harness pi` beside it: `PASS 10 / WARN 0`, no word. |
| a, b | `pi -p --model … '/eidnara-memory-mark drop-waiting --yes'` (beside the daemon started by hand, and with no daemon) | 0 | `## Eidnara Memory: Dropped` / `12 messages of this project in Pi ("…/work2/kelp") dropped. …`, exit 0. Print mode does not read at its start, so this one line drops them unread. |
| d | `pi -c`, and as the first typed line, six seconds later, `/eidnara-memory-mark drop-waiting --yes` | 7 | `## Eidnara Memory: Nothing Waits` / `No message of this project in Pi ("…/work2/kelp") waits to be read for memory.` The list then held 8 memories where it had held 2. |
| c | the provider still answers capture with a sentence; `pi -c`, `/eidnara-status`, two typed lines, 95 s | 7 at the open, 9 at each of the two typed turns (25 in 95 s) | footer `eidnara: 3K (2%) · on Memory capture: pending`; status `12 messages wait to be read for memory, the oldest since Sep 27, 2026, 7:49 PM.`; `eidnara daemon status`: `retrying 4, paused 12 (next pause ends 5 h after the sample) …; oldest 92 d`. No notice came unasked (the README: "OpenCode and Pi with a UI say it unasked, once per process, when the oldest has waited four days"), and the plugin's log holds no such line; the queue's rows read `extraction_failed`, 3 to 5 failures each. |

So two ways stand, each one typed line, and no document sends a returning person to either: the README names `/eidnara-status` for the count and the command inside a session for the drop.

**Where it stands.** The opening poll of `packages/pi-plugin/src/index.ts` (README: "Pi also tries eligible text already queued when a TUI or RPC session opens"); the recorded minute is the commit's (`commits_recorded_at`, `crates/daemon/src/canonical_memory.rs:1208`), and capture's commit is made at the read; the newest-first cut is the block's budget rule.

**What I would change.** (1) Say it once where the person is: `35 messages that waited since Sep 27 were read for memory; 35 rules were stored. /eidnara-memory-mark list shows them.` (2) Give a statement the time its message was typed (the queue row has it) or both (`typed 2026-09-27, read 2026-12-28`), so that the note's rule about files holds. (3) Ahead of reading what waited longer than the README's seven days, ask, or wait for the first typed line in Pi as OpenCode does, so that `/eidnara-status` and `drop-waiting` can come first; and name in the README the two lines that work today (`eidnara daemon start` with `eidnara daemon status`; `pi -p '/eidnara-memory-mark drop-waiting --yes'`). (4) `eidnara doctor` could count what waits, from the store's file when the daemon is stopped and from the daemon's status when it runs, where today it says nothing in either case.

**Limits.** One run of the large project and one of each copy of the small one. In copy c the scripted provider's fault is an answer that is no JSON; a refused key or a slow model, which the README's sentence on the notice names, was not run, so that row shows the notice missing for this fault alone. The model is a script that quotes every such sentence; a real model may store fewer than 35.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `shots/d92-p5-status3.txt`, `runs/t0-doctor-pi-in-project.txt`, `shots/t1-pi-old-open.txt`, `shots/t1-pi-old-status.txt`, `runs/t2-daemon-status.txt`, `runs/t3-pi-list-1.txt`, `runs/t5-pi-block-with-named-file.txt`, `proxy/model-requests.digest.jsonl` (seq 314 to 321, 330 to 336), `runs/snap-d92-before-leaving.txt`, `runs/snap-d0-after-first-sessions.txt`.
