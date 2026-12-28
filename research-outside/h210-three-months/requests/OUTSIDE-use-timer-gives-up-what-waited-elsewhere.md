OUTSIDE use: a timer's run of Pi in another project gives up what waited here, says so in the timer's output, and after a restart the returning person is told nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, x86_64. This is the other outcome for what waits. In the large project nothing ran while I was away, and the 74 waiting messages were read into 35 rules at the return (`OUTSIDE-use-waited-three-months-read-at-open`). Here something did run: a timer, in another project of the same data home.

**The run** (project `kelp`: 2 rules, 6 typed lines that wait since the seat's clock read 27 September, 12 messages by the product's count; two copies, e and f, of the stopped data root; every process under the seat's clock, which read the real time of 28 December for the first run and 61 minutes more for the second, moved while the daemon ran):

```
$ cd …/work2/other && pi -p --model … 'Say what this folder holds.'      # 20:16 by the clock
Understood. (scripted answer 43)
$ pi -p --model … 'Say what changed in this folder.'                     # 21:17 by the clock
Understood. (scripted answer 44)
[eidnara] Eidnara gave up on 12 messages or parts of long ones: saving memories from them failed nine times, or they waited for more than seven days. 12 of 12 waited thirty days in another project or for the other harness. What still waits there is read once you open that project in that harness and send a message. Capture saved no memory from them.
```

The daemon's log: `memory-store: 12 captured turns waited more than seven days for extraction; their text is dropped`. The queue then held 12 rows of `kelp` given up, with empty text, and 0 waiting there. No model request left for them. This is what the README says a timer's run can do ("It can drop what waits in your other projects while you are away. It says so in its output or in the log of the plugin, and a terminal that you open later says it too, unless the daemon was started anew before that one asked").

**What the returning person is told, in `kelp`.**

| | copy e: the daemon still up since the timer's run | copy f: `eidnara daemon stop` first (a restart of the machine) |
|---|---|---|
| `pi -c` | `Warning: Eidnara gave up on 12 messages or parts of long ones: … 12 of 12 waited thirty days in another project or for the other harness. What still waits there is read once you open that project in that harness and send a message. Capture saved no memory from them.` | nothing |
| `/eidnara-status` | `memories 2`, no line of it | `memories 2`, no line of it |
| a first typed line | | nothing |
| `/eidnara-memory-mark list` | `2 memories of …/kelp, page 1 of 1.` | `2 memories of …/kelp, page 1 of 1.` |
| `/eidnara-memory-mark drop-waiting` | | `Nothing Waits` / `No message of this project in Pi ("…/kelp") waits to be read for memory.` |
| `eidnara doctor --harness pi` | | `PASS 10 / WARN 0 / FAIL 0` |
| `eidnara daemon status` | | `Capture outcomes: given up 12 that the store still holds; …` |

After a restart, which three months hold for certain, 0 of 6 places in the project say that six typed lines were given up; one line of `eidnara daemon status` counts 12 with no project, no day and no word of what they were. The notice itself went to the output of a timer's run, which nobody reads, and to the plugin's log.

**The notice's words, where it does show (copy e).** Read in `kelp`, the project whose messages they were: "12 of 12 waited thirty days in another project" names this project as another one, and gives no path. "What still waits there is read once you open that project in that harness and send a message" follows a sentence that says all 12 were given up: nothing still waits (`Nothing Waits`), and I am in that project. Seat h187 met the same last sentence over rows a turn had just emptied.

**The two outcomes side by side.** Six typed lines of 27 September, 92 days old on the return: with no other use of the data home they become rules dated the day of the return, unasked and unsaid; with a timer in another project they are dropped unread, and said to a log. Which of the two a person gets depends on something that has nothing to do with the project, and neither is told in the project.

**Where it stands.** `docs/DECISIONS.md` D108 chose the 30 days for another project's queue and records the silence as a known limit: "Both counts are in its memory as well: where it is started anew before a terminal asks, that output or log alone has the number. No notice comes ahead of the 30 days." What this run adds to that line: at a return it is 0 of 6 places in the project; the rows a notice needs are still in the store behind the restart (`eidnara daemon status` counts them, and `memory_capture_jobs` holds 12 rows with `abandoned_at_ms`, the project and the day they were typed), so the limit is one of where "told" is kept, not of what is known; and the notice is worded for the other project. Code: `packages/opencode-plugin/src/shared/memory-capture.ts:1184` (the notice's sentence on thirty days), `crates/memory-store/src/memory_capture.rs` (the prune and its log line).

**What I would change.** (1) Keep "given up, not yet told in its own project" in the store and not in the process: the first terminal of that project says it, restart or not, with the project's path, the count and the day they were typed, and then clears it. (2) Word the notice from where it is read: in the project itself, `12 messages typed here on Sep 27 were given up on Dec 28: a run in …/other found them older than 30 days. Capture saved no memory from them.` and no sentence about what still waits where nothing does. (3) `/eidnara-status` and `eidnara doctor` in that project name the count that `eidnara daemon status` holds. (4) Before giving up what a person typed, a timer's run could leave it for a terminal of that project to decide, since the README's own sentence for a return ("what still waits there is read") is the opposite promise.

**Limits.** One run of each copy. The 61 minutes between the timer's two runs were a step of the seat's clock (my preload, moved by 3,660 s while the daemon ran), not lived minutes; the product's guard against a moved clock did not speak, and the drop is the one the README describes. Print mode alone; no OpenCode; the provider's fault while the lines were laid was an answer that is no JSON.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `runs/labX-e-timer-runs.txt`, `runs/labX-f-timer-runs.txt`, `shots/labX-e-kelp-open.txt`, `shots/labX-f-kelp-open.txt`, `shots/labX-f-kelp-status.txt`, `shots/labX-f-kelp-drop.txt`, `runs/labX-f-after.txt`.
