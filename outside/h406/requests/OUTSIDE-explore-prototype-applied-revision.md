OUTSIDE explore: a prototype in three parts: every request names the answer that was applied, the daemon counts what no request named, and an answer can ask for an acknowledgement; what each part closes, costs and leaves open

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h406 (explore, system; O5.3). Host x86_64, 96 cores. Branch `eid-outside/eid-1/outside-h406-system`, cut from the default branch at `abd710e55c`; the prototype's commits begin at `f98358eaa7` (part 1), `f031eadae1` (parts 2 and 3) and `2a51bcc2c2` (the switch's two values). No part of a tree that lands; it opens no pull request.

**The idea.** The findings `OUTSIDE-explore-confirmation-already-sent` and `OUTSIDE-explore-two-receipts-one-answer` say what the system holds already: the next request names the applied answer in most cases, and notes have a receipt. The prototype takes both one step on and measures them.

**Part 1: the member and the count** (`f98358eaa7`; 231 lines of code without comments: 157 in the new `crates/daemon/src/edit_confirmation.rs`, 74 in `lib.rs`, `transform.rs` and the pass client; the three parts together are 445).

- The pass client keeps the revision of the newest answer that it applied for a session (`state.appliedRevision`, set in the publication block) and sends it in every request as `applied_output_revision`, also where it no longer holds that output. `previous_output_revision` stays as it is.
- The daemon holds, for each session in its memory, the revision it issued last against what the next served request names, counts, and writes one line for each answer. No pass is served differently: over a scripted session of 40 passes the daemon of the tip and this one gave the same actions, boundaries and window sizes (the digest of the list is `b1ad4c8c152f4e13` in two runs of each).
- `session.status` gains `edit_confirmation`. For the raw consumer of seat h365's case c02 (six turns, nothing applied, nothing named), word for word:

```
{"acked":0,"answers":6,"boundary_moves":5,"confirmed":0,"followed":5,"last_issued":"13216-18f641b49bb08d4a-6","last_issued_moved":true,"moves_acked":0,"moves_confirmed":0,"moves_named_by_previous":0,"moves_unconfirmed":4,"named_another":0,"named_by_previous":0,"named_none":5}
```

  and its line for the third answer: `eidnara-edit-confirmation session=h406-raw-nothing-applied answer=3 action=SOFT issued=13216-18f641b49bb08d4a-3 boundary=m128#0 moved=true before=13216-18f641b49bb08d4a-2 before_moved=true applied_named=- previous_named=- verdict=named_none observe_us=19`; and, from the shipped client behind a lost answer, `eidnara-edit-confirmation session=h406-lost-answer answer=4 action=SOFT issued=13254-18f641b4fb894521-4 boundary=m182#0 moved=true before=13254-18f641b4fb894521-3 before_moved=true applied_named=13254-18f641b4fb894521-2 previous_named=13254-18f641b4fb894521-2 verdict=named_another observe_us=18`. The five advances that h365 found unconfirmed and unseen are counted: four as `moves_unconfirmed` when the next request came, the fifth as `last_issued_moved` with no request behind it yet.

What the member closes, in the scripted sessions of the shipped client (11 followed answers each; the misses are applied answers that the next request did not name):

| case | misses of `previous_output_revision` | misses of `applied_output_revision` | answers not applied, named by either |
|---|---|---|---|
| plain | 0 | 0 | 0 |
| answer lost, publication refused, message changed in place (3 not applied in each) | 0 | 0 | 0 |
| the newest message grown in place ahead of the pass | 4 | 0 | 0 |
| the client may retain nothing | 11 | 0 | 0 |
| 70 sessions in one process, the second request of each (70 followed answers) | 70 | 0 | 0 |
| the same in a real OpenCode server (`real-oc-many.ts`, 70 sessions, 140 passes applied) | 70 | 0 | 0 |
| requests that go out in pages (`paged`: two pages for each of the first two) | 0 | 0 | 0 |
| the process begun anew ahead of every third pass | 4 | 4 | 0 |

In the real sessions both members name 31 of 31 (Pi, OpenCode), 65 of 65 with tool calls, 28 of 31 with three restarts. So the member closes two of the three kinds of miss and leaves the process begun anew, which holds no record of what the process before it applied.

**Part 2: something waits for the word** (`f031eadae1`). To show a use of the word, the daemon can hold the use-outcome serve of a memory block until a request names an answer which carried the block (`EIDNARA_H406_SERVE_AT_CONFIRMATION=next`). The serve count then says 4 where 5 sessions were given the memory and the tip says 8 (`OUTSIDE-explore-serve-counted-for-unapplied-answer`): the next request's word never covers a session's last answer.

**Part 3: the answer asks, and the client acknowledges** (`f031eadae1`, `2a51bcc2c2`). Where a serve waits or the answer moves the boundary, the answer carries `confirm_wanted: true`; the client sends `transform.ack` with the answer's `output_revision` behind its publication, in the place where it acknowledges its notes; the daemon's handler of note acknowledgements takes it (`EIDNARA_H406_SERVE_AT_CONFIRMATION` with any other value).

| session | answers | answers that moved the boundary | acknowledged behind the publication | named by the next request |
|---|---|---|---|---|
| real Pi, 32 prompts | 32 | 28 | 28 | 27 of the 27 followed |
| real OpenCode, 32 prompts | 32 | 30 | 30 | 29 of the 29 followed |
| scripted, plain | 12 | 11 | 11 | 10 of 10 |
| scripted, every third answer lost | 12 | 11 | 7 (the applied ones) | 7 |
| scripted, every third publication refused | 12 | 11 | 7 | 7 |
| scripted, the process begun anew ahead of every third pass | 12 | 11 | 11 | 6 |
| scripted, nothing applied | 6 | 5 | 0 | 0 |

The acknowledgement closes the process begun anew as well (11 of 11), since the process that applied the answer says so before it ends, and it covers a session's last answer. The serve count comes to 6 with it in Pi, the five sessions that were given the memory and the one in which another extension undid the plugin's array, and to 4 of 4 in OpenCode.

**What it costs, on this host.**

- The member: 52 to 55 bytes a request (`,"applied_output_revision":"`, a revision of 23 to 26 bytes, and a quote).
- The count: 18 microseconds an answer at the median, 26 at the most, over 120 answers (the line's own `observe_us`, debug build). Against a pass of about 29 milliseconds in the daemon that is 0.06 percent. End to end, 39 passes a run, three runs of each build, alternating: the client's transport time has medians of 31.18, 31.53 and 31.65 ms with the tip's daemon and 31.37, 31.55 and 31.86 ms with the branch's; the same build differs from itself by 1.5 percent, and the two builds by less.
- The acknowledgement: one call more for each answer that asks. The wall time of the client's `run`, which a harness waits for, has medians of 34.65, 34.77 and 35.08 ms without and 36.00, 36.39 and 36.56 ms with it (39 passes a run, each of which asked): about 1.5 ms a pass that asks, above the spread of 1.2 to 1.5 percent. In these sessions nearly every answer moved the boundary, because the count told to the daemon is 86 percent of the window at every request. Where the mock provider counts each request at its size (`H406_USAGE=size`, 72 prompts, a window of 70,000 tokens), 10 of 72 answers of a Pi session and 6 of 72 of an OpenCode session moved the boundary, and each of those was acknowledged: one call more in about every seventh to twelfth pass.

**What was checked.** `cargo test -p daemon --lib --locked -- edit_confirmation use_outcome note_delivery transform_ack`: 46 passed, 0 failed. The whole library set, `cargo test -p daemon --lib --locked`: 4,967 passed, 13 failed, 19 ignored in 126.7 s; the 13 (11 of them under `tests::blocking_unit_tests`) passed when run alone (`-- --exact` with their 13 names: 13 passed), as seat h365 saw 14 fail under the load of the whole run at an earlier tip. The whole test sets of the two plugins with the member and the acknowledgement in (`bun test` in `packages/opencode-plugin` and in `packages/pi-plugin`): 7,619 pass, 2 skip, 0 fail in 238 files, and 1,779 pass, 0 fail in 59 files. `cargo fmt` and `biome check` on the changed files are clean, `bun run typecheck` passes with all three parts in, and `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` is clean. Not run: the end-to-end suite of `packages/e2e-tests/tests`, the tests of the other packages and crates, a tip run of the daemon's whole library set on this host.

**What it leaves open.**

1. The client's word is the measure. An array that another extension or the harness throws away behind the publication is acknowledged all the same (the "undone" session: counted by every variant). Only a hook at the provider request could see it.
2. The count and the held serve stand in the daemon's memory. A daemon that ends forgets them: the count starts anew with `first`, and a serve that waited is never written.
3. With the count taken from `previous_output_revision` alone, a server of more than 64 sessions would read as never confirmed: 0 of 70 named, 140 of 140 applied. The member is what makes the count right there.
4. A consumer that sends no member reads as `named_none` at every request, which is also what a process begun anew sends once. The count keeps the two apart only by how often.
5. What else the daemon advances with an answer (frozen reductions, agent drops, the to-do pair, the notes' own ledger) I did not follow; the serve is one example.

**What I would change, as a ticket could take it.** Each with its measured comparison above. (a) The member and the count together, on `session.status` and in the log: the count from `previous_output_revision` alone needs no change of the wire and is right in a plain session, and it is wrong wherever the client holds no output (0 of 70 named in a server of 70 sessions, 3 of 31 missed behind restarts), so I would not ship it without the member. (b) The acknowledgement asked by the answer, where something is to wait for the word, first the serve record; it also covers a restart and a session's last answer, which the member cannot.

**To run it again.** As in the two findings named above; the three ways of part 2 and 3 are chosen by the value of `H406_SERVE_AT_CONFIRMATION` (none, `next`, `ack`) for `outside-h406/serves.ts`, `scripted.ts`, `real-pi.ts` and `real-oc.ts`. The times: `H406_FIXTURE_BIN=<a fixture built from the tip's crates/daemon> H406_SUFFIX=-tip-1 bun outside-h406/scripted.ts plain-40`, then the same without `H406_FIXTURE_BIN`. Records: `outside/h406/out/` on the branch (`times/`, `ack-times/`, `ack/`, `second/`).
