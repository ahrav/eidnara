OUTSIDE use: the issue report says `applied true` for thirteen of thirteen requests that the model got as Pi made them

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h416 (use, ergonomics; O5.3, first half: an applied edit is confirmed before history advances), build `origin/main` at `3081c94d76841f24ae4b29fe88f2b1def6593ce0`, host x86_64, the repository's pinned Pi 1.10.0, the fixture daemon (`direct_host_fixture`), the repository's mock provider. Run three times with the same counts (records `outside/h416/records/u1`, `u2`, `u3` on `eid-outside/eid-1/outside-h416-ergonomics`; twice more ahead of them with the package given by a flag).

**The report is the one published record with a word for "applied".** `eidnara doctor --issue` writes a file for a public issue. Of the log it tells the `pass` facts of `packages/opencode-plugin/src/shared/log-facts.ts`, whose comment reads "One request of the harness: what the daemon decided, or why the plugin declined, and what went out", with the members `decision`, `served_from`, `applied` and `messages`. A maintainer who gets the file has no other word on whether an edit of the history reached the model.

**What I did.** A person's Pi with two packages in `settings.json`: Eidnara's, and a second one of seven lines whose `context` handler gives Pi's own messages back (any package that rewrites the request behind Eidnara's does the same to it). Pi was started by its settings and with no flag, a rule and twelve turns were typed (window 70,000 tokens, the provider's count 60,200), and then `eidnara doctor --issue --harness pi` ran at a pseudo terminal with the newest session picked.

`cd packages/e2e-tests && H416_SCRATCH=<dir> TMPDIR=<dir>/t H416_NAME=u1 H416_TURNS=12 H416_SESSIONS=plain,undone H416_DOCTORS=one,all bun outside-h416/walk.ts`

**What I saw.**

| | session `plain` (Eidnara's package alone) | session `undone` (a second package behind it) |
| --- | --- | --- |
| requests the mock provider received | 13 | 13 |
| of them with the daemon's output (`<session-history>` in the body) | 13 | 0 |
| messages in the requests | 3, 5, 7, then 9 in each | 1, 3, 5, ... 25: Pi's own array |
| `pass` facts in the plugin's log with `"applied":true` | 13 | 13 |
| lines of the report that say `applied true` | 13 | 13 |
| said applied, sent as the harness made it | 0 | 13 |

The report on the session `undone`, word for word (`u1/doctor-one.eidnara-pi-issue-*.md`):

```
- other packages: 1
...
- pass, decision HARD, served_from transform, applied true, summary_begun true: 10 times, 2026-12-31 08:16 to 2026-12-31 08:16, elapsed_ms 76 at most, daemon_ms 69 at most, messages 25 at most
...
- 2026-12-31 08:16, session 1: pass, decision HARD, served_from transform, applied true, summary_begun true, elapsed_ms 76, daemon_ms 69, messages 25
```

So for this session the record says thirteen times that an edit was applied, and the model was sent none of them. The daemon ran thirteen passes for it and holds 11 history segments of it in each of the three runs (`record.json`: `daemon_passes` counts two lines of the daemon's log for a pass, `status.segments`). In the other five kinds of session that I ran (`plain`, a daemon held for a turn, a daemon ended for two turns, a turn stopped by the person, 49 passes with one held early), `applied` agreed with what the model was sent in each pass: 0 mismatches in 303 passes over three runs (`outside/h416/records/table.md`).

**Nothing else in the report tells what went out.** `messages` is the harness's own count (`host.length`), not the count of what was sent: at the thirteenth pass of `plain` the report says `messages 25` and the request held 9 messages. The line "other packages: 1" is the only sign, and it stands in another section with no word that connects it to `applied`.

**Where it stands in the code.** `finishPass(true)` in `packages/opencode-plugin/src/hooks/context/transform-session-client.ts` (behind `source.applied?.(outcome)`) writes the fact when Eidnara's own handler has put the output into the array that it returns; Pi runs the next package's `context` handler behind it. `packages/cli/src/lib/report-log.ts` tells the field as it is written. The seat h406 measured the same gap on the wire and built a change for it ("Pi's plugin speaks for an answer once every context handler has run", commit `246b39c7db` on `eid-outside/eid-1/outside-h406-system`); this request is about what a maintainer reads.

**What I would change.** Either the fact becomes true (h406's change, after which `applied` is written with what Pi sent), or the word says what it knows: the table's comment and the report's line name it as what Eidnara's package handed to the harness, and where "other packages" is not 0 the report says in the same section that another package can change a request behind Eidnara's and that `applied` does not cover it. The cell `undone` is the test: the report on it must not say `applied true` thirteen times without that sentence.

**Limits.** One second package of the seat's own making, which undoes everything; a package that changes less would give a smaller count. Pi alone: OpenCode's plugin chain was not run for this cell. A scripted summarizer and a mock provider, no model. Whether the daemon should have advanced is not judged here (D78 says it advances on its own answer).
