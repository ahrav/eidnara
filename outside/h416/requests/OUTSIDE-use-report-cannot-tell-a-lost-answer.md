OUTSIDE use: the issue report tells an answer that the daemon made and stored, and that never arrived, in the words of a request that the daemon never saw

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3, first half: an applied edit is confirmed before history advances), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, the repository's pinned Pi 1.10.0, fixture daemon (`direct_host_fixture`), mock provider. Three runs at the tip (`outside/h416/records/c1`, `c2`, `c3` on `eid-outside/eid-1/outside-h416-ergonomics`), three with the change below (`outside/h416/proto/q1`, `q2`, `q3`).

**What I did.** A real Pi session; behind six plain turns, four turns in which the daemon's process was held (SIGSTOP of the fixture that the rig started) 10, 20, 30 and 40 ms behind the turn's start and let go when the turn was over, each followed by a plain turn; then two turns with the hold at 50 and 60 ms, which comes behind the pass. Ahead of each hold and two seconds behind it the rig asked the daemon for `session.status`. Then `eidnara doctor --issue --harness pi` at a pseudo terminal, on that session.

`cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_NAME=c1 H416_SESSIONS=caught H416_DELAYS=10,20,30,40,50,60 H416_DOCTORS=one bun outside-h416/walk.ts`, and `bun outside-h416/table.ts <dir>/records c1 c2 c3` for the table.

**What I saw.** Of the twelve holds at 10 to 40 ms in three runs, eleven caught a pass inside the daemon and one came ahead of it (`outside/h416/records/table-caught.md`; four rows of it):

| run | held at | the daemon received the pass (`pass_trace.last_received_at_ms` moved) | the daemon completed it | `coverage_ordinal` ahead of the hold, two seconds behind it | `row_version` | the request the model got | the plugin's fact |
| --- | --- | --- | --- | --- | --- | --- | --- |
| c2 | 10 ms | no | no | 6, 6 | 25, 29 | 15 messages, as Pi made them | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5008,"daemon_ms":0,"messages":15}` |
| c2 | 20 ms | yes | yes, 42 ms behind the turn's end | 8, 12 | 31, 41 | 19 messages, as Pi made them | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":19}` |
| c2 | 30 ms | yes | yes, 17 ms behind the turn's end | 14, 16 | 43, 53 | 23 messages, as Pi made them | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5006,"daemon_ms":0,"messages":23}` |
| c2 | 40 ms | yes | yes, 8 ms behind the turn's end | 18, 20 | 55, 61 | 27 messages, as Pi made them | `{"decision":"error","served_from":"raw","applied":false,"elapsed_ms":5005,"daemon_ms":0,"messages":27}` |

In the eleven caught passes the plugin gave up after its five seconds, Pi sent its own array to the model, and the daemon, let go, finished the pass 3 to 53 ms later and moved the session's stored coverage by 2 or 4 with nobody to receive the answer. That is the case the statement names: the history advanced, and no edit had been applied. It is the design (D78: a summary "is in use from the first answer of the daemon that holds it, also where that answer was lost on its way and no request had it"), and the next plain turn got the daemon's output again in each case.

The report on the session, word for word (`c2/doctor-one.eidnara-pi-issue-*.md`, lines 71 to 75), for the request that the daemon never saw, the plain turn behind it, and the first answer that the daemon stored and nobody got:

```
- 2026-12-31 08:36, session 1: error, class HostCallError, code request_deadline
- 2026-12-31 08:36, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5008, daemon_ms 0, messages 15
- 2026-12-31 08:36, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 38, daemon_ms 30, messages 17
- 2026-12-31 08:36, session 1: error, class HostCallError, code request_deadline
- 2026-12-31 08:36, session 1: pass, decision error, served_from raw, applied false, elapsed_ms 5006, daemon_ms 0, messages 19
```

The two read alike but for a count of milliseconds and of messages: 11 of 11 lost answers are told as the 1 request that was never received is. `applied false` is true in all twelve. Three things in the lines lead a reader away from what happened: `decision error` stands where the daemon decided a fold; `daemon_ms 0` stands where the daemon worked on the pass (the plugin writes 0 for "no answer"); and nothing says that the outcome at the daemon is open. Behind a decline of the plugin's own the same holds by construction: `finishPass` writes `decision: "declined"` with the plugin's reason over the daemon's word (`transform-session-client.ts`, `decision = \`declined:${error.reason}\``), though no cell of mine reached one (two Pi processes typed into one session at once, 19 passes, drew none: `records/x1` to `x3`, session `twins`).

**Where it stands in the code.** The fact is written by `finishPass` in `packages/opencode-plugin/src/hooks/context/transform-session-client.ts` from what the plugin holds: `decision`, `served_from`, `applied`, `daemon_ms: moduleElapsedMs`. The error beside it is told by `errorFields` of `packages/opencode-plugin/src/shared/log-facts.ts` as a class and a code. The client's error has a third word that is not told: `HostCallError.kind`, one of `not_sent`, `outcome_unknown`, `terminal` (`packages/opencode-plugin/src/shared/host-client/errors.ts`: "`outcome_unknown`: a frame may have been published and no matching terminal was observed").

**The change, as a prototype.** Commit "Prototype (outside seat h416): the report tells whether a failed call left, in the client's own word" on the branch; as a file, `~/research/outside/h416-call-kind.patch`. The `error` fact gets the member `kind` with the client's own list (exported from `errors.ts`, no second list), read from a `HostCallError` alone; seven added lines and one changed line of code, and in `log-facts.test.ts` two new cases and two changed expectations, which name the wrong implementation (a fact that leaves the kind out). With it the report says, three runs alike, 12 of 12 (`proto/q1/doctor-*.md`):

```
- 2026-12-31 08:40, session 1: error, class HostCallError, code request_deadline, kind outcome_unknown
```

So a maintainer reads in the product's own word that the daemon can have done what the pass asked. It still does not say that it did: only the daemon knows, and the daemon's next answer does not tell the plugin. The seat h406's prototype gives the daemon that knowledge (the request names the answer that was applied, and `session.status` counts the answers that were not); a `pass` fact fed from it would close the rest. Two smaller things I would change beside it and did not build: leave `daemon_ms` out where no answer came, and write the daemon's decision beside the plugin's reason where the plugin declines behind an answer.

Checks with both prototypes of the seat on this host: `bun test src/shared/log-facts.test.ts` 8 pass, 0 fail; `biome check` of the three files clean; the typecheck and the test sets of `packages/opencode-plugin`, `packages/cli` and `packages/pi-plugin`, whose ends stand in `outside/h416/proto/checks-2.txt`.

**Limits.** The lost answer was made by holding the daemon's process for five seconds inside a pass, which a suspended machine or a stopped process does and ordinary work does not; the count 11 of 12 says how often a hold at 10 to 40 ms met a pass on this host, not how often an answer is lost in use. A fixture daemon with a scripted summarizer, a mock provider, Pi alone. The `coverage_ordinal` and `row_version` are the daemon's own `session.status`; no message was lost in any request that I read (the seats h332 and h365 hold that question).
