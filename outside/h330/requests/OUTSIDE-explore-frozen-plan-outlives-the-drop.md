OUTSIDE explore: a waiting message whose plan is frozen is out of reach of the user's drop, and a later yes stores it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**The door.** Capture's queue is the one door of the store that accepts first and judges later (table 1, rows 1 and 2): `memory.capture` answers `accepted` once the redacted text is durable in `memory_capture_jobs.text`, and what is kept of it is decided when a harness's model hands its work back (`memory.capture.submit`). The documents say so, and they name three ends for text that waits: the work's hand-back, the user's drop (`/eidnara-memory-mark drop-waiting`, on the wire `memory.capture.drop`) and the age (30 days, or seven). I ran each state of that door on the default branch at `e35d9790b` (debug build of the direct-host fixture under strace, the rig's own client on the Context route). Two things came out that a reader of the README would not expect.

**1. A no that comes later leaves what was accepted, as the README says; the drop takes it (run).** Arms `flip`, `flipmem`, `flipwork`, two cells each: the user's file turns `memory.auto_capture` (or memory) off behind two accepted messages, or between the work's lease and its hand-back. A message typed behind the no is refused with 0 write calls. The two accepted rows keep their text at rest, behind SIGKILL, behind a restart under the no (`memory.capture.next` answers `{"state":"disabled"}`) and behind the stop; a hand-back behind the no answers `{"state":"disabled"}` and stores nothing. The drop answers `{"count":2,"elsewhere":0,"since":0,"state":"dropped"}`, the rows read `dropped_by_user`, and the store's file holds neither word any more. So far the documents and the build agree.

**2. Between the hand-back and the Kernel's commit the work is frozen on disk, and from there the user's drop no longer reaches it (run).** A hand-back is stored first as a plan (`memory_capture_jobs.prepared_json`, which holds the model's memory and the quoted sentence) and committed to the Kernel next. With the daemon ended by SIGKILL 15, 20, 25 or 30 ms behind the send of the hand-back (arm `plan`, 8 cells; in the arm `on`, one cell a delay from 5 to 100 ms: at 5 and 10 ms no plan stands yet, from 15 to 40 ms the plan stands and the Kernel holds nothing, from 50 ms the Kernel holds the memory, with the caller answered or not), then the user's file turned to `"auto_capture": false`, in 8 cells of 8:

```
memory.capture.next              {"state":"disabled"}
memory.capture.drop (a count)    {"count":1,"elsewhere":0,"state":"waiting","through":"2-..."}
memory.capture.drop (the drop)   {"count":1,"elsewhere":0,"since":0,"state":"dropped"}
queue behind the drop            user: text + plan    assistant: empty (dropped_by_user)
session.status behind the drop   "capture":"off", and no member waiting_messages
```

The count and the drop take the assistant's row alone. The user's typed sentence and the memory that a model wrote from it stay in `memory_capture_jobs.text` and `.prepared_json`: the drop passes over a source with a frozen plan (`docs/host-wire-protocol.md:2325`, "the pending sources that hold no frozen plan"), its age does not end it (README, "One whose memories a model has written and that are not saved yet is not dropped by its age"), under the no nothing commits it, and the status names no waiting message: under the no it holds no member `waiting_messages` at all, and by the wire's document (`docs/host-wire-protocol.md:2326`) that member counts the sources without a plan alone. Then, in the arm `planyes` (3 cells of 4; in the fourth the kill fell ahead of the plan, the drop took both rows and nothing was stored later), the user's file says yes again and the next `memory.capture.next` answers `{"completed":1,"failed":0,"pending":0,"state":"ready"}`: the memory now stands in `kernel/kernel.sqlite:decisions.decision_payload`. The person dropped what waited, was told `dropped`, and a later yes stored a memory of a sentence from before the drop.

What does end it (run in the same 8 cells): `eidnara-host workspace delete-memory` of the project (exit 0, `{"joined":[],"state":"done"}`: text and plan gone, and the store's file holds the word no more) and `session.delete` (`{"deleted_rows":2,"ok":true}`).

**How a person gets there.** Not only by a kill in a 15 to 30 ms window. A plan stays frozen wherever the hand-back is taken and the commit does not follow: a daemon that stops or is replaced by an update at that moment, a Kernel store that cannot be written when the hand-back comes. I ran the kill alone.

**The run.** Branch `eid-outside/eid-1/outside-h330-system`:

```sh
outside/h330/rig/run-cell.sh "$S" "$S/out" wire rf0116 plan racews:20
jq -r '.doors[] | select(.code|test("^(ws|wp|pv|pp|st|sx)$")) | "\(.code) \(.answer[0:160])"' "$S/out/wire-plan-racews20-rf0116.json"
jq -c '.queue[] | select(.at|startswith("plan"))' "$S/out/wire-plan-racews20-rf0116.json"
```

The table of the hand-back's kills is `outside/h330/tables/plan.md`.

**What I would change.** The smallest thing: `memory.capture.drop` takes a source with a frozen plan too (the user asked for what waits to go, and a plan that waits is of what waits), or, if a frozen plan must be kept for the sake of a commit that may already be under way, the count says so: a second number for the messages that the drop cannot take, and `waiting_messages` counts them. And the README's sentence "What was queued before stays stored until you turn it on again, drop it or delete the project's memory" then holds again. I wrote no code for it: which of the two the product wants is the lead's.

**Limits.** Debug build, the fixture daemon, the rig's client in the plugin's place (a real plugin's own retry of a hand-back was not in the run), kills by SIGKILL alone, this host's timing (the window's edges are of this host under strace), two cells a delay in the arms `plan` and `planyes` and one in the arm `on`, run beside about a hundred other cells. The 30 days and the seven were not run: no test moves this host's clock.
