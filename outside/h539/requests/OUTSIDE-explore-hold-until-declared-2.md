OUTSIDE explore: the hold until declared, second part: the same roads through a daemon process and the wire, how to run it again, its limits, and what I would change

## What I need

Nothing. This is an outside seat's finding for the lead, the second part of `OUTSIDE-explore-hold-until-declared`.

## What I have

Seat h539 (explore, fields; O5.3). The first part holds the statement, the idea, the prototype, the first table and the daemon's own tests under each arm. Branch `eid-outside/eid-1/outside-h539-fields`.

**The same roads through a daemon process and the wire, profile `pi`.** The daemon is the fixture example `direct_host_fixture` (the daemon's own handler with the repository's scripted summarizer, which publishes its segments itself, 32 messages each here); the consumer is the one that seat h365 wrote from Sections 7.10.3 to 7.10.5 (`packages/e2e-tests/outside-h539/h365-consumer.ts`, copied from its branch); the session is 201 Pi rows that grow by two a turn, and each request tells 60,200 of 70,000 tokens. The fixture takes its arm from `H539_UNDECLARED_ADVANCE`. Three runs printed the same 189 lines byte for byte (sha256 `42c5651fca8ca2192…`):

| road | `advances` | `declared` | `held` |
|---|---|---|---|
| applies every answer | 0 of 6 advances unconfirmed | 0 of 6; actions, boundaries, recipes and the sha256 of each applied output equal to `advances` | 0 of 6; equal to `advances` |
| applies none, sends `null` | **5** of 6 | **5** of 6 | 0 of 1 |
| one answer lost | **1** of 6 | 0 of 5 | 0 of 5 |
| starts anew once | **1** of 6 | **1** of 6 | 0 of 5 |
| one body sent twice | **1** of 7 | 0 of 6 | 0 of 6 |
| two answers lost in a row | **2** of 6 | 0 of 4 | 0 of 4 |

In each of the 18 cells the host messages that an applied output neither holds nor names under a heading of its history block count 0 (`missing_in_applied_outputs=0`), and the rendered boundary at the end of the road is the same under the arms that applied an answer at the last pass. The road with one lost answer, passes 4 to 6, `advances` and then `held`:

```
h539wire   pass | step    | declared  | action | committed | answered  | rendered | unconfirmed advance | recipe | to the model
h539wire      4 | loses   | m64/2     | SOFT   | true      | m96/3     | 2->3     | -                   | insert(2) keep(input,33,111) | m64..m207 (144 of the host's, 0 of the daemon's)
h539wire      5 | applies | m64/2     | SOFT   | true      | m128/4    | 3->4     | YES                 | insert(2) keep(input,65,81) | m129..m209 (81 of the host's, 2 of the daemon's)
h539wire      6 | applies | m128/4    | SOFT   | true      | m160/5    | 4->5     | -                   | insert(2) keep(input,33,51) | m161..m211 (51 of the host's, 2 of the daemon's)

h539wire      4 | loses   | m64/2     | SOFT   | true      | m96/3     | 2->3     | -                   | insert(2) keep(input,33,111) | m64..m207 (144 of the host's, 0 of the daemon's)
h539wire      5 | applies | m64/2     | SOFT+  | true      | m96/3     | 3->3     | -                   | insert(2) keep(input,33,113) | m97..m209 (113 of the host's, 2 of the daemon's)
h539wire      6 | applies | m96/3     | SOFT   | true      | m160/5    | 3->5     | -                   | insert(2) keep(input,65,51) | m161..m211 (51 of the host's, 2 of the daemon's)
```

The held pass 5 gives the recipe of the lost answer with the two new rows (`keep(input,33,113)` behind `keep(input,33,111)`), and pass 6 gives the same output under both arms.

**What the shipped client declares.** The OpenCode plugin's own client (`createRustModeTransform`) against a fake daemon that records each request, after the pattern of `rust-mode-window.test.ts` (`packages/opencode-plugin/src/hooks/context/outside-h539.test.ts` on the branch, three runs, the same lines):

```
h539plugin road=declared-then-lost
h539plugin   pass 1 | declared m-2/1 | window m-2..m-5 (4) | applied | to the model: fold-through-m-2 m-3 m-4 m-5
h539plugin   pass 2 | declared m-2/1 | window m-2..m-7 (6) | declined | to the model: fold-through-m-2 m-3 m-4 m-5 m-6 m-7
h539plugin   pass 3 | declared m-2/1 | window m-2..m-9 (8) | applied | to the model: fold-through-m-4 m-5 m-6 m-7 m-8 m-9
h539plugin road=null-then-lost
h539plugin   pass 1 | declared null | window m-0..m-5 (6) | declined | to the model: m-0 m-1 m-2 m-3 m-4 m-5
h539plugin   pass 2 | declared null | window m-0..m-7 (8) | applied | to the model: fold-through-m-2 m-3 m-4 m-5 m-6 m-7
h539plugin road=null-answered-recipe-refused
h539plugin   pass 1 | declared null | window m-0..m-5 (6) | applied | to the model: fold-7 m-1 m-2 m-3 m-4 m-5
h539plugin   pass 2 | declared null | window m-0..m-7 (8) | declined | to the model: fold-7 m-1 m-2 m-3 m-4 m-5 m-6 m-7
h539plugin   pass 3 | declared m-2/1 | window m-2..m-9 (8) | applied | to the model: fold-through-m-2 m-3 m-4 m-5 m-6 m-7 m-8 m-9
```

Behind a lost answer to a request that declared a segment, the client declares that older segment again (pass 3 of the first road): this is the road "one answer lost", which both holds cover. Behind a lost answer to a request with `null` it sends `null` again (the second road): `held` covers it, `held-where-declared` does not. In the third road the answer of pass 2 names `m-2/1` with a recipe that the client refuses; the client publishes nothing of it, the model gets what pass 1 applied with the two new messages, and pass 3 declares `m-2/1` all the same. So the client's `boundary` is the newest one that an answer told it, and not the one of its last published output.

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h539-fields && git checkout FETCH_HEAD
cargo test --locked -p daemon --lib h539_ -- --nocapture --test-threads=1 | grep '^h539'
# the suite under each arm, from the one test binary that the line above built:
cd crates/daemon && for arm in advances declared held; do H539_UNDECLARED_ADVANCE=$arm ../../target/debug/deps/daemon-<hash> --test-threads=64 | tail -3; done
# through a daemon process:
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile && bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && H365_SCRATCH=$(mktemp -d "$TMPDIR/h539.XXXXXX") bun outside-h539/run.ts | grep '^h539wire'
```

The lines of the seat's own runs stand on the branch under `outside/h539/records/` (`h539-lib-table-run1.txt` to `run3`, `h539-wire-table-run1.txt` to `run3`, `h539-plugin-lines.txt`, and under `suite/` the lists of the tests that failed under each arm). The client's roads: `cd packages/opencode-plugin && bun test src/hooks/context/outside-h539.test.ts`.

**Limits.** (1) The first table's daemon is the handler in a test binary with the profile `owned-llmrunner` and segments that the test writes; the second is the fixture example with its scripted summarizer and the profile `pi`. Neither is the shipped `eidnara-host` with its payload. A real OpenCode 1.19.6 with the built plugin ran against the fixture daemon behind this part (`OUTSIDE-explore-hold-until-declared-3`: the same outcome, and narrower: the arms part only behind three lost answers in a row). A real Pi 1.10.0 ran behind that (`OUTSIDE-explore-one-lost-answer-folds-twice-in-pi`): there one lost answer is enough, and the default branch folds twice. (2) The prototype defers the whole pass, so a held pass also holds a re-render that is owed for another cause where a segment is pending (a changed render configuration, a project memory revision, a statement that would join the block: the one test that `declared` changes). A version to land would hold the coverage alone; `compose_m0` already takes the bound for another case (`through_history_segment_seq`, `crates/daemon/src/m0_compose.rs:78`). (3) The hold takes the consumer's word. A consumer that declares a boundary without having applied the answer confirms what the model did not get: h365's case c04, and the shipped client's third road above (`transform-session-client.ts` line 2975, "Also where the answer does not go into the request after all"). A consumer that finds the rendered boundary by `transform.boundary` after a restart declares what no request of its own held, and no arm holds that pass: `h539 DISCOVERY arm=held pass 5 declared m6/3 by discovery, resolution Normal, answered m8/4, rendered 3->4, behind an answer that was not applied` (the same line under the other two arms; the road `one-answer-lost-then-found-by-discovery` of the library test, whole answers equal under the three arms). For the statement to hold, the client would declare the boundary of its last published output. (4) Under `held` a consumer that sends `null` with every request and does apply the answers never folds past the first segment (the road "applies none" shows the daemon's side of it: rendered 1 of 7). The shipped plugins declare; the tests' consumers and a host of another maker may not. (5) A held pass is one pass behind. At the counts told here the scheduler had asked each held pass to fold, and the request it gives is the lost answer's with one turn's messages; whether a provider refuses such a request at 97 percent I did not run. (6) The hold alone does not cure the sentence of D78 on an edited message; a second part of the prototype does, for a request that declares a segment (`OUTSIDE-explore-edit-behind-a-lost-answer`).

**What I would change.** Small: `held-where-declared`, with this comparison (what it becomes, a row of the list or a ticket, is the lead's to rule; `OUTSIDE-explore-result-table-2` sets out what the seat has for each). The run in a real Pi is the reason (`OUTSIDE-explore-one-lost-answer-folds-twice-in-pi`): there one lost answer puts fourteen of the session's newest messages under a summary five turns early on the default branch, and changes nothing under this arm. It needs no new wire member, changes nothing for a consumer that applies each answer, changes one test of 5,313, and ends the advance behind a declared older boundary (three of the five roads; the plugins' case behind a lost answer to a request that declared a segment). With it, the sentences of D78 and of Section 7.10.4 that a summary is in use "also where that answer was lost on its way" would hold for the first unconfirmed answer alone, and the document could say in Section 7.10.5 that the declared `boundary` is the confirmation. Larger, and only if the statement is to hold whole: `held`, with the tests' consumers made to declare, a stored mark of the newest declared segment, `transform.boundary` capped at it as it is capped today behind a deferred revert, and the figure on `session.status` that h365 asked for (the last boundary answered beside the last one declared).

Model calls by scripts of this seat: 0 calls, 0 stops, 0 sent again (the seat starts no model; the summarizers and the providers of its runs are scripts).
