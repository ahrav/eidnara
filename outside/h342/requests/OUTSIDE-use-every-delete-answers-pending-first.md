OUTSIDE use: every delete of a workspace that holds memories answers `pending` and exit 1 at its first run, 8 of 8, and its own line names no next step

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 installed by the README's Install block. Search is not set up (`eidnara-host search status`: `"admission":{"reason":"no_manifest","state":"refused"}`, `"record":{"state":"absent"}`), source capture and memory review are off: the plainest installation the README's Install block gives.

**What ran.** `eidnara-host workspace delete-memory --workspace any --directory <root> --operator ops-h342`, eight times on a workspace that held memories, on three data roots (the table has the first six; the two more, on r1 with 4 and with 1 memory, answered the same way, the second `done` 6 s behind its first run):

| Where | Memories | Sessions | First run | Runs until `done` |
|---|---|---|---|---|
| r2, `beta` | 12 | none open | `{"cause":"claim_artifacts","joined":[],"state":"pending"}`, exit 1 | 2 (second 5 s later) |
| r1, `alpha` | 8 | four open, a request of each under way | the same | 2 (second about 35 s later) |
| r1, `alpha` | 2 | four open, a capture of two of its sentences at the model | the same | 3 (the second, 4 s later, `pending` again) |
| r2, `alpha` | 8 | none open | the same | 2 (second 5 s later) |
| r1, `alpha` | 7 | four open, idle | the same | 2 (second about 10 s later) |
| r3, `gamma` | 2 | two open, idle | the same | 5 (three more at once and one 2 s later `pending`, then `done` 4 s after that) |

Where I read `workspace show` right behind the first run (rows 1 and 2), it read `"memories":0` already; before the first run on r2 `grep` found beta's sentences in 24 files under `kernel/artifacts/objects`, behind the `done` in none. The first run's line on standard error is: "the memories that the delete took have their text replaced in the store; with the cause records memories or waiting messages can be left, and with another cause a file that the cause names may still hold a text; a delete does not reach [...]". The cause is `claim_artifacts`, which names no file to a reader, and the line names nothing to do. The README does ("Run the same command again after a few seconds; where it keeps answering so, `eidnara-host search status` shows whether search is blocked or was disabled"), under "Erasing one memory", to which "Deleting one project's memory" sends the reader for "every other cause".

In a loop that typed a sentence into alpha and ran the delete within a second (act 7) the delete answered `done` at its first run nine times in a row; I read no `show` between the two, so that no memory had been stored yet at those deletes is my reading of the timing. A workspace under whose id nothing is stored answers `done` at once as well, as the README says.

**What it costs.** A person who runs the command once and reads exit 1 does not know whether the workspace is deleted; a script that chains on success stops. The README also says of the same command "do not leave it in a script that runs again by itself", since a later run deletes what was stored since. So the operator is to run it again, by hand, a few seconds later, and not too late: with sessions open, what a person typed between the two runs is taken by the second. On r3 four runs within about three seconds all answered `pending`, so the wait is for something the daemon does in the background within some seconds, not for the second run itself.

**Where it stands.** `DELETE_PENDING` in `crates/daemon/src/bin/eidnara-host.rs` (one line for every cause); the cause's meaning in README "Erasing one memory" and `docs/host-wire-protocol.md` sections 7.16 and 7.17.

**What I would change.** The command waits for the pass that takes the published copies, for a bounded time (the six cases here needed 5 to 35 s), and prints `done` where it came; where it did not, the line on standard error names the cause's next step in its own words: "run the same command again in a few seconds; `eidnara-host search status` says whether search holds it".

**Limits.** One host, eight deletes, one run each, none with search set up or source capture on; the wait was not measured finer than the seconds between two runs.  Records: `~/research/outside/walk.log` (acts 4.4, 5.1, 5.5, 5.6, 5.7, 5.8, 5.9, 7).

**Replay.** Two more deletes of a workspace with 4 memories on a fresh data root (`replay.log` beside `walk.log`, parts R5 and R6): `pending` with `claim_artifacts` at the first run, `done` at the second, 3 s later. With them, 10 of 10.

**At the head of ticket #2270's branch** (96044ef09; `replay-2270.log`, parts R5 and R6) the same twice more: `pending` with `claim_artifacts` at the first run, `done` 3 s later.
