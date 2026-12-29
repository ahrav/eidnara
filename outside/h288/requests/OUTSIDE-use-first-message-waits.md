OUTSIDE use: the first sentence typed into Pi behind a fresh start can wait unread for as long as the session stays open, and the surfaces that are pointed to do not say why

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h288 (use, usability), host x86_64 (96 cores, the data roots on tmpfs), 29 December 2026. The release `eidnara-2026.12.28.4` (a932e6fb7) and the default branch's tip 64398ec5b, each installed by the README's Install block; Pi 1.12.0; a scripted model that answers in about 100 ms. Records: `~/research/outside/out/PO-plain-H-tip-stale.json`, `PO-plain-H-tip-sg.json` with `PO-plain-H-tip-sg-logs/`, `s1-parallel/`, `s1-serial-e.log`; branch `eid-outside/eid-1/outside-h288-usability`, `outside/h288/out/`.

**What I saw.** The story's first act is one sentence typed into a harness that has just started the daemon: `We deploy from the release branch only.` In most tellings the sentence is read for memory within 4 s and `/eidnara-memory-mark list` shows it. In some it is not read at all while the session is open:

- Pi's status line: `Memory capture: pending`.
- `/eidnara-memory-mark list`: `.../plain has no memory to list yet: 2 messages wait to be read for memory, the oldest since Dec 29, 2026, 9:19 PM. /eidnara-status says why.`
- `/eidnara-status`, which was to say why: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. 2 messages wait to be read for memory, the oldest since Dec 29, 2026, 9:19 PM. A long one counts as several. One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.` No cause and no act.
- `eidnara daemon status`: `Capture queue: waiting 2, leased 0, retrying 0, paused 0, prepared 0; oldest 1 min; sampled 10 s ago`.
- The daemon's log, whole: five lines, one of them `2026-12-29T21:19:40Z daemon: native memory capture preparation failed: kernel_unavailable`.
- Nothing read the two messages in the 90 s that the session stayed open and idle behind them, and nothing in the 100 s after it was closed. The second harness did not read them either: OpenCode, opened in the same folder, answered `No results found for "Which branch do we deploy from?"`, and its list and its status said nothing of a waiting sentence. They were read when Pi was opened again, three minutes later, and by then replaced the correction (finding `OUTSIDE-use-late-decision-replaces-correction`).

So the source's second act (the decision retrieved in a second harness) fails, with no word in the second harness, whenever the first act's sentence was the one that met the daemon's start.

**How often, on this host.** The fault needs the first turn to end before the daemon's Kernel store is up, so it goes with the load:

| What ran at once | Tellings with Pi first | First sentence not read while the session was open |
| --- | --- | --- |
| one telling alone (`s1-serial-e.log`; tip; 12 in a checkout, 12 in a plain folder) | 24 | 0 |
| four tellings at once (the walk's lanes; release and tip) | 40 | 2 (`PO-plain-H-tip-stale`, `PO-plain-H-tip-sg`) |
| eight at once (`s1-parallel/`; 40 each of tip plain, release plain, tip checkout, release checkout) | 160 | 29 (5, 8, 7, 9) |

Each of the 29 has the log line `native memory capture preparation failed: kernel_unavailable`, and none of the 131 that were read has it. A person's model answers in seconds and not in 100 ms, which makes the race rarer for a person and does not close it: the start of the daemon on a slow volume takes longer too (seat h166's ground), and a first message that is a short statement is the README's own advice ("state the rule in a message of its own").

**Where it stands.** `crates/daemon/src/memory_capture/native.rs` near line 1498 (64398ec5b): `Err(code) => { reportln!("daemon: native memory capture preparation failed: {code}"); NextStep::Done(json!({"state": if code == "store_failed" { "store_failed" } else { "pending" }})) }`. `packages/pi-plugin/src/index.ts` near line 2076: a drain that settles `pending` sets the status line `Memory capture: pending` and asks nothing again until the next turn's end or the next opening of Pi. The list's sentence `/eidnara-status says why` stands in the tip alone; the release's list in the like state reads `has no memory to list. ... The daemon may read memory as off for this project.`

**What I would change.** (1) A drain that ended `pending` for a cause that passes by itself (`kernel_unavailable` at a start) comes back once the daemon reports the Kernel store ready, or after a few seconds, while the session is open. (2) `/eidnara-status` says the cause it knows and the act: "it is read behind your next message here, or when Pi is next opened in this folder". (3) The other harness's list and status say that N messages of another harness wait, since its session will not read them and its search finds nothing of them.

**Limits.** One host; the rate is this host's under this load, with a model that answers at once. I did not find out why the Kernel store was late in those starts beyond the log line. OpenCode as the first harness has the same fault with the same log line: 1 of 24 walk tellings (`OP-hplain-K-rel`: `has no memory to list. ... The daemon may read memory as off for this project.`, the status `Daemon: fold authority unadopted ... surface inactive`), and 10 of 80 under the load of eight (`out/s1-parallel/s1oc-*.log`: 3 of 40 in a checkout, 7 of 40 in a plain folder). There the sentence was not read at OpenCode's next opening either: in `OP-hplain-K-rel` the first harness's next session listed the correction alone, so the decision never became a memory.

**Added 22:22 UTC: a ticket in work is written for the cause.** I looked at the names of the open branches only behind the runs. `eid/eid-1/2188-first-request` is not in the default branch at 64398ec5b; the subjects of its two own commits read "Hold a decision typed in the first Pi session of a new data root through that session's end" (0092766fe) and "Read a first message that met the Kernel store while it was opening, once the store is open" (706e020ed, 12:38 UTC today). I read those subjects alone, none of the code, and ran nothing of that branch, since a ticket in work is no target of a seat. So the cause in this request is known. What the request gives that ticket: the rate on this host at three loads for Pi and at two for OpenCode (the ticket's first subject names Pi; OpenCode as the first harness lost the sentence for good in `OP-hplain-K-rel`); the words of the surfaces that the list points to, which name no cause and no act; that the second harness and `eidnara doctor` say nothing of the waiting sentence, and that `eidnara daemon status` showed a sample from before it (`waiting 0 ... sampled 22 s ago`, `sampled 29 s ago`); and what follows in the source's story (finding 1). `rig/s1only.ts` with `rig/s1lane.sh` is the run that counts it.
