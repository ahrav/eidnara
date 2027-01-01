OUTSIDE explore: the rendered boundary can wait for the consumer's own declaration: the default branch moves it on 1 to 5 times behind an answer that was not applied, a hold of one condition 0 times, and the ordinary road stays the same byte for byte

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h539 (explore, fields; the source's statement O5.3, first half: "an applied edit is confirmed before history advances"). Host x86_64 Linux (`uname -m`), Rust 1.98.1, 96 cores. Default branch read at `54de8f1f3376db657370b846210cee3849c06116`. Branch `eid-outside/eid-1/outside-h539-fields` (the prototype of this finding is the commit `d3a25d14fb`, 97 lines in `crates/daemon/src/transform.rs`; the roads are `e22dc999da`, `crates/daemon/src/transform/outside_h539.rs`; the branch went on behind them; the result note names the commit that its code and records go through). No model was called: the passes go through the daemon's own handler against a real store, and the history segments are written by the test as a run of the History Summarizer would publish them.

**What stands on the default branch.** Seat h365 found from the wire document that no request confirms an applied history edit (its request `OUTSIDE-use-no-confirmation`, on `eid-outside/eid-1/outside-h365-ergonomics`), and the record says it by decision: D78, "It is in use from the first answer of the daemon that holds it, also where that answer was lost on its way and no request had it", and Section 7.10.4 of `docs/host-wire-protocol.md`, "A change of content under the same `mid` does not take back a segment once a response has rendered it, even where that response was lost on its way and no request held the segment." So the rendered boundary moves on when the daemon answers.

**The idea from other fields.** A network and a database do not let a sender's state advance on its own send. TCP keeps `snd.una` (the oldest byte not yet acknowledged) behind `snd.nxt`, and what was sent and not acknowledged is sent again; stop-and-wait ARQ sends one frame and waits for its acknowledgement; a log's consumer group advances the committed offset on the consumer's commit and not on the broker's delivery; semi-synchronous replication holds a commit until one replica has said that it has the record. The acknowledgement already travels on this wire: every `transform` request declares in `boundary` the segment that its consumer holds, and both plugins set it from an answer (`packages/opencode-plugin/src/hooks/context/transform-session-client.ts`, lines 2940 to 2977 and 3254 at the default branch's tip). The daemon resolves it today (`Resolution::Normal` where the declared segment is the rendered one, `Resolution::StaleSlice` where it is older or `null` and the session holds coverage, `crates/daemon/src/window_coverage.rs:49`) and then folds on whatever it resolved.

**The prototype.** One condition in `transform` (`crates/daemon/src/transform.rs:5893` at `d3a25d14fb`, line 5972 at the branch's last head): a pass whose window resolves as a stale slice, that is no subagent's, whose plan would change the prefix (`Hard`, `MigrateHard`, `Soft`), and behind whose rendered segment another one was published, takes the plan `Defer`. It answers `SOFT+` with the rendered boundary and the window behind it, which is the answer that was lost, with the messages that came since. The next request that declares that boundary folds everything that was published meanwhile. Three arms stand in one binary: `default-branch` (the condition off), `held-where-declared` (held where the request names an older segment; a request with `null` goes as on the default branch) and `held` (held also behind `null`).

**The roads.** One session each; a turn adds two messages to the host array, sends one request that tells 60,200 of 70,000 tokens, takes or loses the answer, and then one more segment of two messages is published behind the newest stored one. "Advance past an unconfirmed edit" is a pass that moved the rendered boundary on although its request did not declare the boundary that was rendered before it.

| road | arm | passes | answers applied | advances | advances past an unconfirmed edit | rendered at the end (of 7 published) | bytes of served messages, all passes |
|---|---|---|---|---|---|---|---|
| applies every answer | default-branch | 7 | 7 | 6 | 0 | 6 | 5,608 |
| applies every answer | held-where-declared | 7 | 7 | 6 | 0 | 6 | 5,608 |
| applies every answer | held | 7 | 7 | 6 | 0 | 6 | 5,608 |
| applies none, sends `null` | default-branch | 7 | 0 | 6 | **5** | 6 | 5,608 |
| applies none, sends `null` | held-where-declared | 7 | 0 | 6 | **5** | 6 | 5,608 |
| applies none, sends `null` | held | 7 | 0 | 1 | 0 | 1 | 8,586 |
| one answer lost | default-branch | 7 | 6 | 6 | **1** | 6 | 5,608 |
| one answer lost | held-where-declared | 7 | 6 | 5 | 0 | 6 | 5,806 |
| one answer lost | held | 7 | 6 | 5 | 0 | 6 | 5,806 |
| starts anew once (`null`, then applies) | default-branch | 7 | 7 | 6 | **1** | 6 | 5,608 |
| starts anew once | held-where-declared | 7 | 7 | 6 | **1** | 6 | 5,608 |
| starts anew once | held | 7 | 7 | 5 | 0 | 6 | 5,806 |
| one body sent twice behind a lost answer | default-branch | 8 | 7 | 6 | **1** | 6 | 6,212 |
| one body sent twice | held-where-declared | 8 | 7 | 6 | 0 | 6 | 6,410 |
| one body sent twice | held | 8 | 7 | 6 | 0 | 6 | 6,410 |
| two answers lost in a row | default-branch | 7 | 5 | 6 | **2** | 6 | 5,608 |
| two answers lost in a row | held-where-declared | 7 | 5 | 4 | 0 | 6 | 6,204 |
| two answers lost in a row | held | 7 | 5 | 4 | 0 | 6 | 6,204 |

**One road, pass by pass** (the lines the test prints, cut at the column of the served messages). `default-branch`:

```
h539   pass | declared | resolution            | action | committed | answered | rendered | applied | unconfirmed advance | served (count, bytes)
h539      3 | m2/1     | Normal                | SOFT   | true      | m4/2     | 1->2     | yes     | -                   | m5..m12 (8, 798)
h539      4 | m4/2     | Normal                | SOFT   | true      | m6/3     | 2->3     | no      | -                   | m7..m14 (8, 802)
h539      5 | m4/2     | StaleSlice { cut: 2 } | SOFT   | true      | m8/4     | 3->4     | yes     | YES                 | m9..m16 (8, 806)
h539      6 | m8/4     | Normal                | SOFT   | true      | m10/5    | 4->5     | yes     | -                   | m11..m18 (8, 808)
```

`held` (and `held-where-declared`, the same rows):

```
h539      3 | m2/1     | Normal                | SOFT   | true      | m4/2     | 1->2     | yes     | -                   | m5..m12 (8, 798)
h539      4 | m4/2     | Normal                | SOFT   | true      | m6/3     | 2->3     | no      | -                   | m7..m14 (8, 802)
h539      5 | m4/2     | StaleSlice { cut: 2 } | SOFT+  | true      | m6/3     | 3->3     | yes     | -                   | m7..m16 (10, 1004)
h539      6 | m6/3     | Normal                | SOFT   | true      | m10/5    | 3->5     | yes     | -                   | m11..m18 (8, 808)
```

The answer of pass 4 is lost. On the default branch pass 5, whose request still declares `m4/2`, is answered with `m8/4`: the boundary has moved on twice and the consumer has applied one of the two answers. Under the hold pass 5 is answered with `m6/3` again, the consumer applies it and declares it, and pass 6 folds both segments that were published meanwhile (`3->5`). From pass 6 on the two arms serve the same messages.

**What else the run shows.**

- The ordinary road is the same under all three arms: `h539 EQUAL road=applies-every-answer answers_equal_to_the_default_branch: held-where-declared=true held=true`. The comparison is of the whole answers (messages, operations, action, boundary, `row_version`, `committed`) but for the revisions, the timings and the summarizer's diagnostics.
- A body sent again behind a lost answer gets the lost answer again under the hold and another one on the default branch: `h539 RESEND road=one-body-sent-twice pass=5 the_answer_to_the_body_sent_again_serves_what_the_lost_answer_served: default-branch=false held-where-declared=true held=true`. Under the hold that second answer says `committed: false`; on the default branch it says `true` and names `m8/4` where the first named `m6/3` (seat h365's case c11).
- The price is one pass behind each loss. The held pass serves the two messages of the segment that it does not fold: 1,004 bytes against 806 in pass 5 above, 198 more; over the road 5,806 against 5,608. It is the request that the lost answer gave, with the turn's two new messages, and no larger one.
- A pass is held only where a segment was published behind the rendered one. With none published and a refresh owed for another cause, all three arms answer the same: `h539 IDLE arm=held resolution=StaleSlice { cut: 3 } action=SOFT answered=m4/2 committed=true`, and the test holds the three answers equal.
- At 67,900 of 70,000 tokens (97 percent) every row of the table is the same as at 60,200. In every pass of both tables the session's `last_emergency_input_sample` equals the count that the request told, so each held pass is one that the scheduler's force band or its emergency band had asked to fold.
- The three runs of the test print the same 451 lines byte for byte (sha256 `cadb07b4663397762…` of the `^h539` lines each time).

**Cases in which the statement was not met on the default branch** (first table, pass numbers): applies none, passes 3 to 7; one answer lost, pass 5; starts anew once, pass 4; one body sent twice, pass 5; two answers lost in a row, passes 5 and 6. Ten passes of 36 on the five roads. In none of them did an applied answer lose a message: as h365 wrote, each recipe is built from the request's own window.

**What the hold changes in the daemon's own tests.** The library tests of the build at `e22dc999da`, this finding's part alone (`cargo test --locked -p daemon --lib`, 5,313 tests with the seat's four, 18 ignored, 64 threads, a quiet host), run once under each arm as the binary's default (`H539_UNDECLARED_ADVANCE`):

| arm as the default | passed | failed | failed for the hold |
|---|---|---|---|
| `advances` (the default branch's way) | 5,294 | 1 | 0 |
| `declared` (held where an older segment is declared) | 5,293 | 2 | 1 |
| `held` (held also behind `null`) | 5,271 | 24 | 22 (23 in a first run of this arm) |

The one failure under `advances` is `kernel_routes::chain::tests::under_the_row_total_alone_a_ring_of_links_written_by_hand_ends_the_walk`, which fails on this host on the default branch's own build as well (two runs of it: 4 and 3 failures, that test and watchdog tests of `write_cancel_tests`). The one test that `declared` changes is `pi_native_serving_tests::a_statement_whose_message_was_cut_from_the_window_joins_with_the_next_fold`: its request names an older summary with a segment published behind the rendered one, and it expects that pass to fold to the newest; a statement stored late from a message in the cut part of the window joins the block with that fold. The 22 under `held` are 13 of `pi_native_serving_tests`, 5 of `transform::tests`, and one each of `source_capture_tests`, `unknown_shape_tests`, `use_outcome_writer_tests` and `window_admission`. All 22 pass under `declared`, so in each of them the pass that the hold changes has a request that declares no segment. The 13 go through one helper that sends `"boundary": null` with the whole array at every pass (`request_with_usage`, `crates/daemon/src/lib.rs:34011`), as a consumer does that keeps no state. Of the other nine, by their names and their request builders, six are of a session that descends from another (`lineage_switched`; `fake_compaction_request`, `descending`), where the descent owes a hard fold that the hold defers, two are of an emergency pass that runs again behind a publication, and one sends `null` and expects the cut at a segment that was published during the pass. So `held` as it is prototyped is no candidate to land: it would have to let a descent's fold and an emergency's second run through.

**The rest** stands in `OUTSIDE-explore-hold-until-declared-2` (the same six roads through a daemon process and the wire with the profile `pi`, the same counts, three runs; what the shipped client declares; the commands, the limits, and what I would change) and in `OUTSIDE-explore-hold-until-declared-3` (a real OpenCode 1.19.6: behind three lost answers the default branch gives a request with two summaries that no request had held, the hold gives the lost one again; behind none, one and two lost answers all arms give the same requests) and in `OUTSIDE-explore-one-lost-answer-folds-twice-in-pi` (a real Pi 1.10.0: behind one lost answer the default branch folds twice, and the next request holds 9 messages where the conversation's own holds 23, for five turns; under the hold every request behind the loss is the conversation's own). In one sentence: the seat's proposal is `held-where-declared` with this comparison (a row of the list or a ticket, as the lead rules; see `OUTSIDE-explore-result-table-2`), since it needs no new wire member, changes nothing for a consumer that applies each answer, changes one test of 5,313, and ends the advance behind a declared older boundary.

**Added 14:36 UTC.** With the prototype's second part (`OUTSIDE-explore-edit-behind-a-lost-answer`, commit `3e9ba9c6e1`) the first table and its run at 97 percent are the same byte for byte, and the suite under each arm reads: `advances` 5,294 passed and 1 failed (0 for the prototype); `declared` 5,287 and 8 (2 for the prototype: the test named above, and `window_cap_tests::an_edit_that_drops_the_last_block_under_a_summary_stops_no_folding`, whose request names `m2/1` while `m4/2` is rendered and was never declared: it is answered `m2` in the place of `m4`, with `reconcile_pending` false); `held` 5,271 and 24 (23 for the prototype). The other six failures of that `declared` run are the chain test, four watchdog tests of `write_cancel_tests`, and `fold_authority_handler_tests::an_emergency_rerun_after_publication_keeps_the_change_pending`, which passes alone 5 times of 5 under each arm.
