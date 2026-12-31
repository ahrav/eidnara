OUTSIDE use: the result table of the seat h383, an addition behind its three parts: phases P and Q (the operator's archive, nine names), and the counts with them

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). Parts 1 to 3 were filed at 23:57 UTC; these cells ran behind them and stand at the end of `outside/h383/result-table.md` on the branch `eid-outside/eid-1/outside-h383-usability`, lines 260 to 276. One figure of a filed request is corrected here as well: `OUTSIDE-use-reject-does-not-hold-the-words` first read "4 of 4" and reads "3 of 3" since 23:55 UTC (the cells O3, O4 and H3; the fourth, I13, stands behind an erase and not behind a reject). And the second prototype's request names the tools' tests of the Pi plugin alone: the whole of `bun run test` in `packages/pi-plugin` has since run at both prototypes, 1,755 pass and 0 fail.

### P and Q. Run behind the table's first filing (23:58 to 00:00 UTC)

| Cell | Who, where | Act | Answer | Count | Verdict |
| --- | --- | --- | --- | --- | --- |
| P1 | host | `workspace archive --workspace w --directory <p3> --operator op-h383` | `{"state":"archived","at":"2026-12-30T23:58:50Z"}`; `the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well` | 3/2, `"state":"archived"` | holds |
| P2 | alice, Pi | `create` of a note of her own under the archive | `Error: Admission policy rejected the request and this delivery wrote nothing: either the policy refuses this content, or the daemon reads memory as off for this session (... or the operator archived it), and then no retry can succeed, or none before the operator's restore.` | 3/2 | holds |
| P3, P4 | alice, OC | list; search | `... has no memory to list. ... The project's operator may have archived it as well.` ... `This session reads as "alice".`; `No results found` | 3/2 | holds |
| P5 | alice, Pi | `mark_stale <her own note> --yes` | `## Eidnara Memory: Preview Refused` ... `(invalid:admission_policy)` | 3/2 | holds |
| P6 | host | `workspace restore ...` | `{"state":"open"}` | 3/2 | holds |
| P7 | alice, Pi | P2 again, the same call id | `"applied"`, `Kept for alice alone` | 3/2 -> 4/3 | once holds: the refused send had spent nothing |
| P8 | alice, Pi | a third time | `"already applied"` | 4/3 | once holds |
| Q1 to Q7 | seven names, Pi (project p5) | `create` under `alice@example.com`, `Alice Smith`, a UUID, 40 hexadecimal digits, `alice.smith+work@corp.example`, `DOMAIN\alice`, `José` | 7 times `"applied"`, `Kept for <the name> alone` | 0/0 -> 7/7 | holds: a name of each of these forms writes |
| Q8, Q9 | two names in the form of a key (made up: `ghp_` and 36 characters; `sk-proj-` and 48), Pi | `create` | 2 times `"applied"`, and the answer prints the name | 7/7 -> 9/9 | not followed: `docs/host-wire-protocol.md` line 4494 says that a route in whose principal the scanner finds a secret is refused every write; whether the scanner knows these two made-up values was not looked at |

With these the counts read: second sends under the identity of the first 18 of 18 (P8 added), three sends that were the
first to take effect behind an answer that had not come or a refusal (K2, K7, P7), and acts by a session that may not
15 of 15 refused (P2 and P5 added, under the operator's archive).
