OUTSIDE use: on an installed build an erase and a delete answer at the daemon's next five-second pass, so the same line takes 0.2 to 5.0 seconds on an idle daemon and once answered `pending` with exit 1

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. Release build of the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f, installed by the README's Install block (`eidnara-host --version`: `sha256: 8e3b9013a4280825619f03c939216f13fd5b4e3d93eb837c9c8fe23c7a9b9811`); one daemon under a data root of the seat's own, idle but for the seat's lines; no harness; memories by the README's seeding statement. This is the operator's side of what seat h418 measured from inside (how fast a deletion reaches captured sources); I read no result of that seat, only its branch's subjects.

**Correction of 14:33 UTC, behind the lead's answer; what stands below is as it was filed.** The title says more than the runs carry. A lone erase is not held to the pass as a rule: four erases, each behind 150 s in which the seat typed nothing on that data root (`rig/idle.sh`, `out/acts-idle.log`), answered `done` in 220, 52, 48 and 5,051 ms. So of four lone erases on a quiet daemon three were answered at once and one waited 5 s; the lines typed within seconds of another write (a seed or an erase) are the ones that each ended at the next pass, 24 of 24 in the two rows of twelve. With these four the count is 33 erases, 32 `done` and 1 `pending`. What decides whether a lone erase waits I did not find; the average of 2.5 s below holds for a line in a row, not for a lone one.

**What I did.** `eidnara-host workspace erase-record --workspace <id> --key <key> --operator opr-h439`, each on a memory of its own that was seeded a moment before, 29 times, and `workspace delete-memory` 5 times, with the wall time of each line (`out/acts-race.log`, `out/acts-time.log`, `out/acts.log`, `out/acts-b.log`).

**What I saw.**

- Twelve erases at starts spread over the cycle (race-1 to race-12): each printed `{"joined":[],"state":"done"}`, exit 0, in 198, 394, 600, 1,504, 1,703, 2,591, 2,798, 2,996, 3,633, 3,896, 4,101 and 4,300 ms. Start plus wall time gives the ends 14:15:51.71, :56.71, 14:16:01.72, :06.72, :11.74, :16.74, :21.75, :26.75, :31.77, :36.77, :41.78, :46.79: one answer each 5.006 s, whatever the start.
- Twelve erases typed back to back (race-13 to race-24): the first 3,155 ms, the other eleven 4,996 to 5,004 ms each, all `done`, exit 0. So a script that erases n memories takes 5 s for each.
- Three erases and two deletes back to back behind nine seeds (T-erase-1 to T-delete-3): the first erase printed `{"cause":"claim_artifacts","joined":[],"state":"pending"}`, exit 1, after 4,803 ms; the same line typed again 5 minutes later printed `done` in 28 ms. The other four took 4,994 to 5,006 ms, `done`.
- `delete-memory` of a workspace with one or three memories: 3,067, 3,474, 5,001, 5,006 and 4,994 ms, each `done`; of an id that holds nothing: 22 ms.
- The first erase behind the daemon's start took 213 ms, and the erase of a corrected memory 2,856 ms (`acts.log`, E04, E22).
- Over the fixture daemon (debug build, `out/roads.log` R05): `delete-memory` of a project with one memory and two waiting messages answered `done` in under 50 ms.

So of 29 erases on an idle installed daemon 28 answered `done` and 1 `pending` with exit 1, and the wait of each is the time to the next pass of a five-second cycle: 2.5 s on average for a line typed at any moment, 5 s for each line of a row.

**What the documents say.** README, line 1707: "With `"state":"pending"` it exits 1", and of the cause `claim_artifacts`: "the daemon had yet to finish its work behind the erase when its wait ended … Run the same command again after a few seconds". That held: the second run said `done`. No sentence says that an erase waits for a pass of the daemon, how long that is, or that `pending` can come on a daemon with nothing else to do. A script that takes exit 1 as a failure, which the README's "exits 0 for `"state":"done"` alone" invites, fails about once in thirty erases here.

**Where it stands in the code, as far as I read it.** `await_consumer` in `crates/daemon/src/kernel_routes/erase.rs` (line 332) waits for the claim consumer to pass the erase's commit until what is left of the request's budget is the default deadline; `left_outside` (line 270) names `claim_artifacts` where it has not. The consumer is moved by the pass of `run` in `crates/daemon/src/memory_reviewer/lifecycle.rs` (line 646), which sleeps `SAMPLE_RETRY_INTERVAL`, 5 s, behind a pass that advanced something or did not sample, and `SAMPLE_INTERVAL`, 30 s, behind an idle one that did (lines 21 to 23, 707 to 711). On this root every pass came 5 s behind the last (`eidnara review status`: `Host health: degraded`, `Activation … : missing`). I did not see a root on which the 30 s hold; if an erase waits for that pass too, its wait would end first and `pending` would be the rule there. That is a question for the lead, not a measurement.

**For O3.1.** For the statement: each erase and delete that said `done` had reached what it names (the tables). The cost is in the reading: the line's exit status depends on the phase of a background pass.

**What I would change.** The erase wakes the pass that it waits for (or asks the consumer to pass its commit) instead of waiting for the next one, so that an idle daemon answers in the 28 to 213 ms that it takes where no wait is needed; and until then one README sentence that an erase can take up to 5 s and that `pending` with `claim_artifacts` on a quiet daemon means "once more".

**Limits.** One host, one build, one data root, 34 lines in all; the daemon idle; the pass's cadence read from the ends of the lines and from the source, not from a trace of the daemon. Records on the seat's branch `eid-outside/eid-1/outside-h439-ergonomics` under `outside/h439/out/`.

**Added at 14:47 UTC: what decides the wait, by one more row.** On a fresh data root d of the same installed build (`rig/busy.sh`, `out/acts-busy.log`): eight times, 60 s of quiet, then one seed into another workspace, and one second behind it the erase of a memory that was seeded at the start. The eight erases answered `done`, exit 0, in 737, 4,008, 4,008, 4,013, 4,009, 4,003, 4,014 and 4,002 ms. So an erase one second behind another write ends five seconds behind that write, seven times of eight to within 15 ms, where a lone erase behind 150 s of quiet answered in 48 to 220 ms three times of four. The operator's rule that the runs carry: an erase or a delete typed within five seconds of any other write to the store, a seed's here, waits out the rest of those five seconds, and one that comes right behind it can reach the end of its own wait first and answer `pending` with `claim_artifacts` (1 of 41 erases in all, 40 `done`). Whether a memory that a session's capture stores counts as such a write I did not run; if it does, a person who erases while an agent works meets the wait as the rule.
