OUTSIDE use: table, part 3 of 3: the return's variants on a second project, and the return behind an update of the product

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h210 (use, usability); the build and the form are in `OUTSIDE-use-table-1`. Three small projects beside the large one, each laid on one day that the seat's clock read as 27 September 2026 and opened again on the real clock on 28 December.

**A. Project `kelp`: 2 rules, 6 typed lines waiting (12 messages by the product's count), nine copies of one stopped data root** (the tip `61e637ee4` throughout):

| what a returning person does first | typed | capture requests that left | what came |
|---|---|---|---|
| looks before opening a terminal | `eidnara daemon start`, `eidnara daemon status` | 0 | `Capture queue: waiting 0, leased 0, retrying 12, paused 0, prepared 0; oldest 92 d` |
| drops what waited, from a shell | `pi -p --model … '/eidnara-memory-mark drop-waiting --yes'` | 0 | `12 messages of this project in Pi ("…/kelp") dropped.` exit 0, with a daemon started by hand and with none |
| opens the session and drops as the first line | `pi -c`, then `/eidnara-memory-mark drop-waiting --yes` 6 s later | 7 | `Nothing Waits`; the list holds 8 where it held 2 |
| opens the session while the provider still answers capture with a sentence | `pi -c`, `/eidnara-status`, two typed lines in 95 s | 7, 9, 9 | footer `Memory capture: pending`; status `12 messages wait … the oldest since Sep 27, 2026, 7:49 PM`; no notice unasked |
| opens the session with a key that ran out (another AWS secret) | `pi -c` | 2, refused with 403 | at the open, unasked: `Warning: Eidnara gets no answer from amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0 about what it should make memories of. The oldest message has waited 92 days; after seven it is not kept. Check your key or sign-in for that model, …`; status `12 messages wait … the oldest since Sep 27, 2026`; the 12 stand in the queue |
| retires two rules from a shell | `pi -p … '/eidnara-memory-mark list'`, then a loop of `pi -p … "/eidnara-memory-mark mark_stale $id --yes"` | 0 | a page of five; `Applied … Receipt #31.`, `#32.`, 1 s |
| was away while a timer ran Pi in another project of the same data home | two runs of `pi -p …` in `…/work2/other`, 61 minutes of the seat's clock apart; then, in `kelp`, `pi -c`, `/eidnara-status`, a typed line, the list, `drop-waiting`, `eidnara doctor` | 0 | the second run prints `[eidnara] Eidnara gave up on 12 messages or parts of long ones: … 12 of 12 waited thirty days in another project …`; in `kelp` behind a restart of the daemon: no word in six places, and `eidnara daemon status` counts `given up 12 that the store still holds`; with the daemon still up, the warning shows once at the open (`OUTSIDE-use-timer-gives-up-what-waited-elsewhere`) |
| had dropped what waited before leaving (`pi -p … '/eidnara-memory-mark drop-waiting --yes'` on the day the clock read 27 September) | `pi --session 01a0e469 …`, the session whose 12 messages were dropped | 1, carrying one reply of a later turn | the 12 are not offered again at 92 days; the list holds the 2 rules it held (right: the drop holds past the README's "within 30 days") |
| had typed a rule with a time limit that waited (`Until Friday, skip the slow kelp count.`, on Sunday 27 September) | `pi -c`; a line that names a file; a new session | read at the open | the new session's block: `User stated: Until Friday, skip the slow kelp count. [2026-12-28T20:23Z]` |
| comes back in OpenCode (project `dune`: 3 rules, 4 typed lines waiting, 8 by the count; two copies) | `opencode`; `/eidnara-status`; `/eidnara-memory-mark list dunes-old`; then a first typed line | 0 until the typed line, then 7 | the status, before anything is sent: `8 messages wait to be read for memory, the oldest since Sep 27, 2026, 8:29 PM.`; the search: `1 of 3 memories …`; the first request: 3 rule lines, the one that names the renamed `dunes-old` among them, 0 dated; behind it the list holds 7, `Until Friday, leave the north dune closed.` on top |
| drops first in OpenCode | `opencode`; `/eidnara-memory-mark drop-waiting --yes` as the first act | 0 | `8 messages of this project in OpenCode ("…/dune") dropped.` So OpenCode lets a person look and drop before anything is sent; Pi's terminal does not. |

**B. Project `reef`, behind an update: laid with the release `eidnara-2026.12.27` (`9bf1e8da9`, built, packed and installed by the same Install steps), opened again after the README's steps "To update Eidnara, Pi or OpenCode" to the tip `61e637ee4`** (1,491 commits on). Laid: 6 rules (one corrected; two name `old-maps/` and `./lint.sh`), one rejected approach, one note, a to-do list of three, 4 typed lines waiting, source capture on. While away: one commit of a colleague moved `old-maps` and replaced `./lint.sh` by `make lint`.

| step | typed | what came |
|---|---|---|
| the README's steps 3 to 6 | `eidnara daemon stop`; `rm -rf node_modules package-lock.json`; `npm install`; `eidnara daemon stop`; `pi install "$PWD/node_modules/@eidnara/pi"`; `eidnara doctor --harness pi --force`; `eidnara setup --harness pi` with four Enters: 7 lines | each as the README says: `stopped (already_stopped)`; the payload manifest's sum changed (`a578b504…` to `05fa94f5…`); `Repair attempted; 0 item(s) changed`; setup offered `Keep the existing summarizer chain (amazon-bedrock/amazon.nova-lite-v1:0) (recommended)`. Dead ends 0. |
| open the old session | `pi -c` | the store that the release of 27 December wrote opened; 7 capture requests left at once, waiting 8 → 0; no word of the update, of the gap or of the read |
| the status, the list | `/eidnara-status`, `/eidnara-memory-mark list` | `memories 10` (it was 7: six rules and the rejected approach; now six and four from what waited) |
| the list of the session | `/todos` | `No todos yet.` |
| the rejected approach, 92 days old | `Search your memory for: reef chart slow to draw` | `Found 9 results`, nine rules, no warning |
| the note | `Show your notes.` | `- **#1**: The reef survey of old-maps is half done; Friday 2 October is the hand-over.` no date |
| a new session | `pi`, a first line | 10 rule lines, the two that name gone things among them (`Run ./lint.sh before every push.`, `Keep every old reef map under the directory old-maps.`), 0 dated |
| the doctor | `eidnara doctor --harness pi` | `PASS 10 / WARN 0 / FAIL 0` |

So the update itself lost nothing and the README's steps held, in one walk. Behind it every finding of the large project showed again: what waited was read at the open with no word (8 messages, 4 rules), the rules that name gone things were given undated (2 of 2), the rejected approach was gone from search at 92 days, the note had no day, Pi's list was gone. One thing to know and nothing wrong: between the update and a later start the data home held both builds' payloads (1.6 GB: two generations of 665 and 669 MB); a start by hand afterwards removed the old one (957 MB), in line with the README's "about 1 GB".

**Limits.** One update, of Pi alone, from the oldest release tag to the default branch's tip in one step; not two updates in a row, not OpenCode, not the way back. The older build's setup asked its questions in another order than the tip's, so my keys chose `amazon-bedrock/amazon.nova-lite-v1:0` as its summarizer; the scripted provider answers for every model id. Each cell once.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `runs/lab2-*.txt`, `shots/lab2-*.txt`, `runs/labX-*.txt`, `shots/labX-*.txt`, `runs/lab3-update-steps.txt`, `runs/lab3-update-setup.txt`, `shots/lab3-*.txt`, `runs/lab3-return-new-block.txt`, `runs/lab3-return-doctor.txt`, `rig/env3.sh`.
