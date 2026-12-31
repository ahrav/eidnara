OUTSIDE use: a prototype for two findings: the example says why its service gave nothing and which argument it does not take

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 17:26 to 17:46 UTC on 31 December. The
prototype is commit `cfaa9198cc` on the branch `eid-outside/eid-1/outside-h459-ergonomics`, cut from the default
branch at `d515c65a30`; it opens no pull request, and GitHub runs no check on that branch (0 check runs on the
commit). It answers the findings `OUTSIDE-use-one-word-for-thirteen-states` and
`OUTSIDE-use-refused-argument-not-named`, and the second point of `OUTSIDE-use-one-time-for-two-sources`. Two files
change, the example and its test: `crates/portable-conformance/examples/live_question.rs` (+89, -40) and
`crates/daemon/tests/portable_gateway/live_question.rs` (+96, -35). The line on standard output is unchanged in
every state.

**What the example says with it**, on standard error, each a fixed phrase behind `live_question: ` that holds no
text, key, query or handle, so the head comment's rule for that stream stands:

| what happened | the phrase |
| --- | --- |
| nothing took the connection | `the service took no connection` |
| no whole line within the wait of one request | `the service gave no whole line within 5000 ms` |
| the connection ended ahead of the line's end, also with no byte | `the service ended its answer ahead of a line feed` |
| a line that is not the form of an answer | `the service's answer is not of the form` |
| a second reading gave another key's record | `the service gave another record than the one asked for` |
| the host dropped records (a key twice, out of bounds) | `the host did not send 3 of the service's records` |
| an address that is no `<ip>:<port>` | the usage line, then `the service's address is no <ip>:<port>` |
| a person or a workspace out of the contract's bounds | the usage line, then `the person is not of 1 to 256 bytes`, `the workspace is not of 1 to 256 bytes` |
| a query over the bound | the usage line, then `the query is over 4096 bytes` |
| too few arguments | the usage line, then `fewer than five arguments` |

The usage line now names the form: `usage: live_question <service ip>:<port> <person> <workspace> <query> <gateway
program> [<gateway argument>...]`. The three values that go into a request are held to the contract's bounds ahead
of any request, so a run with such an argument ends with 2 and asks neither the service nor the gateway, where the
example of the default branch asks the service for a person's records first and then says "see the gateway's log".

**The same states again, on the same daemon** (`~/research/outside/cases-proto/`, 23 runs, each once): the thirteen
states of one word now say one of five phrases (c02: no connection; c03: no whole line within 5000 ms, 5,066 ms;
c04, c05, c20: ended ahead of a line feed; c06, c07, c08, c24, c26, c28, c30: not of the form; c21: another
record); c13 says `the host did not send 1 of the service's records` and c14 `… 3 …`, where c12 (`all: false`) says
nothing; a01, a06, a12, a13 and a14 end with 2, the argument named, and the service's log holds 0 requests in each
(before: 0, 1, 2, 1 and 2).

**The checks, all on this host.** `cargo fmt --all --check`; `cargo clippy --locked -p portable-conformance -p daemon
--all-targets --all-features -- -D warnings` (exit 0); `cargo test --locked -p daemon --test portable_gateway
live_question` (6 passed, 5.6 s; the one new row of the scripted gateway waits out the 5 s of a request);
`cargo test --locked -p portable-conformance` (350 passed, 0 failed); `scripts/forbid-comment-markers.sh` and
`scripts/forbid-tool-literals.sh` (exit 0). The whole workspace's clippy and tests were not run, and no test of
TypeScript, since no file of it changed.

**What the tests reject** (`~/research/outside/mutants/`, each one run): the example of `d515c65a30` under the new
tests fails 3 of 6; an example that says a late service as one that ended its answer fails the scripted gateway's
new row; an example that holds a name to 255 bytes fails the row of the bounds themselves. The expected phrases and
bounds are written out in the test from the head comment and from the contract's document (1 to 256 bytes, 4,096
bytes), and the rows are those that already made each state.

**What it leaves to a ruling.** The words: whether a line on standard error for a part of the service's own making
is wanted (the ticket's test held silence there on purpose, by `"said": []`); whether an argument out of bounds is a
usage error with status 2 (it was status 1 behind a refused Bind); and the 5 s that the new row adds to the test.
Not in it, since each changes the printed line or the documents: an instant for the memory's report, the live
records beside a memory that is away, and the README's sentence.

**Added at 17:57 UTC: the two examples side by side.** The example of `d515c65a30` and the prototype's, each built
from its source into a file of its own, ran one behind the other against the same state of the service and the
same workspace in 37 states (c01 to c21, c23 to c32 without c22, a04, a05, a07, b02, m08;
`~/research/outside/ab/base/` and `ab/proto/`). The line on standard output is the same but for `fetched_at_ms`,
and the status the same, in 37 of 37. Of the 37, the default branch's example says a line of its own in 2 (the
bound, c15 and c15c) and the prototype's in 17. The 37 runs on the default branch's example are also a second run
of those states: reports, the service's records shown, status and the count of its own lines equal the first run's
in 37 of 37 (c32 first ran in a workspace with one memory more).

**Added at 18:19 UTC: a correction of the prototype, and what ticket #2602 says of it.** I read the ticket only
behind my runs (at 18:04 UTC). Three of its sentences bear on the prototype:

- Its I2: "nothing of a record that the person may not read is printed, counted or hinted at beyond the word
  `denied`". Commit `cfaa9198cc` said the count of records not sent right behind the fetch, so where her access
  ended at a second reading, standard error already held that count beside `denied`. Commit `dfdc9b74de` on the
  same branch corrects it: the count is said behind every second reading and only where the host's word for the
  service is `partial`. A new row of the test holds it ("ended behind a fetch with a record that is not sent":
  nothing said beside `denied`); the example of `cfaa9198cc` fails that row (1 of 6 tests,
  `~/research/outside/mutants/m4-….log`) and the corrected one passes all 6. Behind it again: `cargo fmt --all
  --check`, the same clippy command (exit 0), `scripts/forbid-comment-markers.sh`. The cause phrases and the usage
  phrases say nothing of a record, and a person who is denied at `access` or `records` still gets no line.
- "Each wait for the service ends at the Find's largest deadline, 5,000 ms; no test waits for that". The
  prototype's one new row of the scripted gateway does wait it out, to tell a late service from one that ended its
  answer. Without the row the phrase for a late service stands untested; that is the ruling.
- "Ends. Status 0 behind a printed line, 2 for a usage error (one row holds it), else 1 with one phrase on standard
  error". The prototype keeps the three statuses and adds lines beside a printed line, as the bound's line already
  does; it makes four refused values usage errors, which the ticket's test held in one row.

With all three commits the example holds 402 lines where the default branch's holds 342, and its test 483 where it
held 421; the ticket set a stop at 260 and 340 for its own pull request.
