OUTSIDE explore: a message edited behind a lost answer reaches no request on the default branch; where the declared boundary counts as the confirmation, the daemon sees the edit and the summary is made anew

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h539 (explore, fields; O5.3, first half). Host x86_64 Linux. Default branch read at `54de8f1f33`. Branch `eid-outside/eid-1/outside-h539-fields`, head `7f22d41407` (the second part of the prototype is the commit `3e9ba9c6e1`, 79 lines in `crates/daemon/src/transform.rs`; the roads are in `crates/daemon/src/transform/outside_h539.rs` and `packages/e2e-tests/outside-h539/run.ts`). No model was called. This finding goes with `OUTSIDE-explore-hold-until-declared`, which holds the idea and the first part.

**What the record says.** D78: "Where one of them is edited under its id before the summary is in use, the summary goes and the messages stay, so the model reads the new text. ... Under a summary that is in use an edit is not seen. ... It is in use from the first answer of the daemon that holds it, also where that answer was lost on its way and no request had it." The code says the same at `newest_fold_below_an_edit` (`crates/daemon/src/transform.rs:3238` at the default branch's tip): "A fold is in use from the answer that rendered it, also where that answer was lost on its way and no request held it."

**The case, on the default branch's way.** The road of the first finding with one answer lost (pass 4, which renders the segment of m5 and m6), and behind that answer message m6 gets another text under its id; the consumer goes on as the shipped client does behind a lost answer to a request that declared a segment (it declares the older segment again, `h539plugin road=declared-then-lost`). The stand-in summarizer of the test says in each summary which text it was made of:

```
h539   pass | declared | resolution            | action | answered | rendered | applied | served (count, bytes) | edited text served | summaries in the answer
h539      4 | m4/2     | Normal                | SOFT   | m6/3     | 2->3     | no      | m7..m14 (8, 802)      | no  | S1 of m1..m2 (first text); S2 of m3..m4 (first text); S3 of m5..m6 (first text)
h539      5 | m4/2     | StaleSlice { cut: 2 } | SOFT   | m8/4     | 3->4     | yes     | m9..m16 (8, 806)      | no  | S1 ...; S2 ...; S3 of m5..m6 (first text); S4 of m7..m8 (first text)
h539      6 | m8/4     | Normal                | SOFT   | m10/5    | 4->5     | yes     | m11..m18 (8, 808)     | no  | S1 ...; S2 ...; S3 of m5..m6 (first text); S4 ...; S5 of m9..m10 (first text)
```

(The columns `committed`, `unconfirmed advance` and `emergency arm` are left out here, and the first two summaries are shortened; the whole lines stand in the records.) The request that held the summary of m5 and m6 was never sent: the answer of pass 4 was lost. From pass 5 on every applied answer holds that summary, made of the text as it was first typed, and no answer holds the text that m6 has now: `h539 EDIT road=edited-behind-a-lost-answer arm=default-branch an_applied_answer_holds_the_edited_text_or_a_summary_made_of_it=false`. The same with m5 edited, the message ahead of the one that the segment ends on: `h539 EDIT road=edited-behind-a-lost-answer-m5 arm=default-branch ...=false`. The default branch's own rule for an edit does work where no answer has rendered the summary yet: with m6 edited one pass earlier, all three arms print `h539 EDIT road=edited-before-an-answer-held-its-summary ...=true` (pass 4 answers `SOFT+` at `m4/2` with the edited text among its ten messages, and pass 5 folds `S3 of m5..m6 (edited text)`). So the one difference between the two roads is the answer that was lost.

**The second part of the prototype.** A request that declares an older segment than the rendered one says that its consumer holds the older one, so the segments between the two are not in use yet. `newest_fold_below_an_undeclared_edit` (`crates/daemon/src/transform.rs:3267` on the branch) takes the messages between the declared segment's end and the rendered one's from the submitted window (the part that the stale slice cuts, and the head behind it), compares each with the identity that the store holds for it, and where one differs it calls the default branch's own `newest_fold_below_an_edit` with the declared sequence in the place of the served one. The pass then removes the segments above it as the default branch does for an edit under a summary that no answer has rendered. A request with `null` is not asked, and the arm `advances` does none of it. Under `held` and `held-where-declared` (the same rows):

```
h539      4 | m4/2     | Normal                | SOFT   | m6/3     | 2->3     | no      | m7..m14 (8, 802)      | no  | S1 ...; S2 ...; S3 of m5..m6 (first text)
h539      5 | m4/2     | StaleSlice { cut: 2 } | HARD   | m4/2     | 3->2     | yes     | m5..m16 (12, 1234)    | yes | S1 of m1..m2 (first text); S2 of m3..m4 (first text)
h539      6 | m4/2     | Normal                | SOFT   | m6/3     | 2->3     | yes     | m7..m18 (12, 1206)    | no  | S1 ...; S2 ...; S3 of m5..m6 (edited text)
h539      7 | m6/3     | Normal                | SOFT   | m8/4     | 3->4     | yes     | m9..m20 (12, 1210)    | no  | S1 ...; S2 ...; S3 of m5..m6 (edited text); S4 of m7..m8 (first text)
```

The daemon's log at pass 5, word for word: `daemon: a message of h539-edited-behind-a-lost-answer-held-60200 was edited under a summary whose answer no request has declared; removed the history_segments above sequence 2; epoch 1`. Pass 5 gives the messages from m5 on with the text that m6 has now, the summarizer's next run reads that text, and pass 6 folds its summary: `h539 EDIT road=edited-behind-a-lost-answer arm=held ...=true`, and the same for m5. The first table of the first finding and its run at 97 percent are byte for byte the same with and without this part (380 lines compared).

**Through a daemon process and the wire, profile `pi`** (the fixture example with the repository's scripted summarizer, seat h365's consumer; behind the lost answer of pass 4, which names `m96/3`, the row m90 gets another text under its id):

```
h539wire road=edited-behind-a-lost-answer arm=advances
h539wire      4 | loses-then-edits | m64/2     | SOFT   | true      | m96/3     | 2->3     | -   | insert(2) keep(input,33,111) | m64..m207 (144 of the host's, 0 of the daemon's) | -1 | -1 | no
h539wire      5 | applies          | m64/2     | SOFT   | true      | m128/4    | 3->4     | YES | insert(2) keep(input,65,81)  | m129..m209 (81 of the host's, 2 of the daemon's) | 0 | 0 | no
h539wire road=edited-behind-a-lost-answer arm=held
h539wire      4 | loses-then-edits | m64/2     | SOFT   | true      | m96/3     | 2->3     | -   | insert(2) keep(input,33,111) | m64..m207 (144 of the host's, 0 of the daemon's) | -1 | -1 | no
h539wire      5 | applies          | m64/2     | HARD   | true      | m64/2     | 3->2     | -   | insert(2) keep(input,1,145)  | m65..m209 (145 of the host's, 2 of the daemon's) | 0 | 0 | yes
h539wire      6 | applies          | m64/2     | SOFT   | true      | m96/3     | 2->3     | -   | insert(2) keep(input,33,115) | m97..m211 (115 of the host's, 2 of the daemon's) | 0 | 0 | no
h539wire SUMMARY road=edited-behind-a-lost-answer arm=advances passes=7 applied=6 advances=6 advances_past_unconfirmed=1 rendered_at_end=6 missing_in_applied_outputs=0 edited_row_in_an_applied_request=false
h539wire SUMMARY road=edited-behind-a-lost-answer arm=declared passes=7 applied=6 advances=5 advances_past_unconfirmed=0 rendered_at_end=4 missing_in_applied_outputs=0 edited_row_in_an_applied_request=true
h539wire SUMMARY road=edited-behind-a-lost-answer arm=held passes=7 applied=6 advances=5 advances_past_unconfirmed=0 rendered_at_end=4 missing_in_applied_outputs=0 edited_row_in_an_applied_request=true
```

(The last column says whether the request to the model holds the edited row as it is now.) On the default branch's way the row m90 with its new text reaches no applied request; under either hold pass 5 gives it among 145 rows, the fixture's summarizer then makes the segment of m65 to m96 again, and pass 6 folds it. The scripted summarizer's text does not show which words it read, so here the proof is the row in the request; in the library test the stand-in summary says which text it was made of.

**Cases in which the statement was not met on the default branch.** The three roads above, each from pass 5 on: a summary that no request had held stands in every later request, and the text that the person's message has now stands in none. (An edit of a message under its id is rare: Pi writes an edit as a new entry, and I made the case by hand and ran no real harness; seat h332 cut edits in real harnesses.)

**Limits.** (1) The comparison of the cut messages reads the store's block identities with no list of transient tools, and counts the messages' numbers back from the rendered segment's end; a synthetic message among them would shift the numbers, and the prototype then sees no edit or names another fold. A version to land would take the numbers as `resolve_window` gives them. (2) A message whose stored identity differs for another cause than an edit (a trailing blank that a pass stripped, a tool that left the transient list) would read as edited here; the default branch's `enforce_block_identity` tells those apart, and the prototype's comparison does not. The price of a wrong reading is one summary made again; no message is lost by it (`missing_in_applied_outputs=0` in all 21 cells of the wire run). (3) A request with `null` is not asked, so a consumer that lost its state gets the default branch's answer. (4) The daemon here is the handler in a test binary and the fixture process; the roads of this finding ran in no real harness, and no model was called. The daemon's library tests under each arm with both parts stand in the result table of this seat.

**What I would change.** If `held-where-declared` is taken as a ticket (first finding), take this part with it: then three sentences change from "the first answer" to "the first request that declares it": D78 ("It is in use from the first answer of the daemon that holds it, also where that answer was lost on its way and no request had it"), Section 7.10.4 of `docs/host-wire-protocol.md` ("does not take back a segment once a response has rendered it, even where that response was lost on its way and no request held the segment"), and the comment at `newest_fold_below_an_edit`. If the hold is not taken, nothing is to change here: the record says what the default branch does, and this run agrees with it word for word.
