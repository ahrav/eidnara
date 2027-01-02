OUTSIDE use: in OpenCode a provider's fault on the reading is counted once in 66 seconds, twice in an idle session and never in a short one, so the third failure that the notice waits for does not come, and her next session is given the old rule

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h713 (use, usability; for the source's statement O5.5). Host x86_64, default branch at `41390cbc6598192a1b0969810e7de421b24ae880`, the same build and rig as my finding `OUTSIDE-use-unusable-answer-rests-unsaid` (debug build of the tip, OpenCode 1.19.6, the repository's scripted Bedrock peer on the loopback; no real model). From `packages/e2e-tests` of my branch `eid-outside/eid-1/outside-h713-usability`:

    TMPDIR=<a short directory> READING_OUT=<a directory> bun scripts/reading-fails.ts Term:fault:obs=200 Term:denied:obs=40 Term:denied:more=3:gap=6:obs=15 OpenCode:fault:obs=330 OpenCode:fault:back:obs=10:rounds=9 Pi:fault

A `Term` cell runs OpenCode with its own terminal from session 2 on (`opencode <folder> --port … --model …` at a pseudo terminal), so that the plugin takes the process as attended and its toasts come; the walk types through that terminal's server and hears its `tui.toast.show` events, and keeps the lines that the terminal drew and that name Eidnara. An `OpenCode` cell is the server alone, where no toast can come (`packages/opencode-plugin/src/hooks/context/hook.ts:529`), and shows the counts. Records: `outside/h713/records-terminal/Term-*.json` and `outside/h713/records/*.json` on the branch.

The README's words (line 984): "When a call for memory fails, Pi with a UI says so at the first one and OpenCode at a project's third, each once per process".

**The walk.** Session 1 stores "Name every temporary file with the prefix zq17." In session 2 she types the correction "Name every temporary file with the prefix kw83." while the provider answers each reading for memory with `500 InternalServerException`; the conversation itself is served, as where the summarizer model is of another provider or account than the session's model. She leaves the session open and types nothing more.

**What I saw at OpenCode's terminal, `Term:fault:obs=200` (seconds from the typing).**

| s | what |
|---|---|
| 0.6, 3.2, 7.6, 16.0, 33.5, 65.6 | six requests of ONE reading: OpenCode asks the provider again by itself |
| 66.5 | the daemon's count `failed` rises for the first time; that reading held her question, and the correction goes out with the second |
| 65.7 to 133.0 | a second reading, six requests again; `failed` rises again at 135.7 (row of the correction: `attempts 1, failures 0, last_error provider_unavailable`) |
| 133.0 to 202.4 | no further request; she closes the session. 0 toasts, and the terminal drew no line that names Eidnara. Two failed calls stand behind this process; the third never came |
| 204.8 | session 3, a new process. Its first request holds `User stated: Name every temporary file with the prefix zq17.` and no `kw83`; the search gives zq17 alone |
| 209.4 to 241.9 | one reading, five requests; she closes at 253.2 before OpenCode's own asking ends: 0 failed calls counted in this process, 0 toasts |
| 254.5 | session 4: first request zq17 alone; 0 toasts |

The server-only cell `OpenCode:fault:obs=330` shows the same counts over a longer wait: failed calls at 69.4 and 138.6 s, then no request for 194 s although the row's next try was 69 s overdue. `/eidnara-status`, asked in sessions 2 and 3, says: "4 messages wait to be read for memory, the oldest since Jan 2, 2027, 12:54 PM" (then 7), with no word that a call failed. `eidnara projects`: `memories stored: 1  waiting: 4 (OpenCode)`.

**That the toast can come in this rig** shows `Term:denied:more=3:gap=6:obs=15` (a refused key, which OpenCode does not ask again): failed calls at 0.9, 2.2 and 6.3 s, and at 6.3 s the toast "Eidnara memory capture: Eidnara could not read your last messages for memory: the provider refused the key. What still waits is tried again. `/eidnara-status` says how many." Where she types the correction and nothing more (`Term:denied:obs=40`): two failed calls (0.9, 2.2 s), 0 toasts in 42 s; the toast comes in session 3, 9.5 s behind its opening, at that process's third failed call, behind her question and her search, which were both given zq17 alone.

**Pi in the same walk** (`Pi:fault`): three requests of one reading in 0.1 s, then at 0.1 s the notice "Eidnara could not read your last messages for memory: the model's provider gave no answer. What still waits is tried again. `/eidnara-status` says how many." and the status line `Memory capture: unconfirmed`; the same notice 0.3 s behind the opening of session 3 and of session 4.

**Ten short sessions, `OpenCode:fault:back:obs=10:rounds=9`.** She closes each session 10 to 13 s behind its turn, while OpenCode still waits to ask the provider again. No process counted a failed call. The store's row of the correction went from `attempts 1` to `attempts 7` with `failures 0` and no `last_error`, and its next try moved out by the doubling delay, to 63 s. When the provider served again (165 s), session 3 read 18 other messages and not the correction, whose try was 11 s ahead at that opening; session 4 read it (217.8 s).

**Against the statement.** With a provider's fault on the summarizer model, a person at OpenCode's terminal types a correction, and for as long as she does not type two more turns that each outlast OpenCode's 66 s of asking, her waiting is not told to her: the count behind the only notice is 2, then 0, then 0. Her next sessions are given the rule that she corrected. Asked, the status gives a number of waiting messages and no cause.

**Where it stands in the code.** `packages/opencode-plugin/src/hooks/context/hook.ts:624` (`FAILED_EXTRACTIONS_TOLD = 3`), `:748-749` (`failed.count += 1; if (failed.count < FAILED_EXTRACTIONS_TOLD …) return;`), a map of the process (`:623`); the drain is scheduled by a turn's end and a session's opening alone. The words for the time between two askings are in the README's lines 2911 to 2913 ("while it waits to ask a provider again, and such an end costs the message a try").

**What I would change, small.** (1) Where the failure is the provider's (`provider_unavailable`, a refused key), tell at the first counted one in OpenCode as in Pi; the count of three can stay for answers of the model. (2) The daemon already answers `failed` in `memory.capture.status`; at a session's opening, where the project's queue holds messages with an earlier error, say once that readings failed and that messages of earlier sessions wait. (3) State in the status whether the last call failed and why, as the notice does.

The `Term` cells ran on the daemon of my first prototype (`e76579e149`), whose one change acts on an answer that the daemon refuses; no answer was refused in these cells, and the server-only cells on the tip's build show the same counts.

Not shown: OpenCode's own retry schedule on a real provider (these six requests in 66 s are its answer to the scripted peer's 500); a fault that also stops the conversation (then OpenCode's own error says it); one run of each cell.
