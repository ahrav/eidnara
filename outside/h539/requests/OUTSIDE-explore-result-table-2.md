OUTSIDE explore: result table, second part

## What I need

Nothing. This is an outside seat's result table for the lead, the second part of `OUTSIDE-explore-result-table`.

## What I have

Seat h539 (explore, fields; O5.3, first half). The first part holds what the seat tried, one row a thing. Branch `eid-outside/eid-1/outside-h539-fields`.

### Cases in which the statement was not met (the default branch's way)

"An applied edit is confirmed before history advances" was not met in these passes, each of which moved the rendered boundary on behind a request that did not declare the boundary rendered before it:

- through the handler: applies none, passes 3 to 7; one answer lost, pass 5; starts anew once, pass 4; one body sent twice, pass 5; two answers lost in a row, passes 5 and 6 (10 passes);
- through the daemon process: the same ten, and pass 5 of the road with an edit (11 passes);
- the road with an edit, from pass 5 on: a summary that no request had held stands in every later request, and the text that the message has now stands in none (handler: m6 and m5; daemon process: row m90).
- in a real OpenCode 1.19.6: turn 33 of the conversation behind three lost answers, where the request jumps from three summaries to five (one pass in each of the three runs of that cell; with none, one and two lost answers there is no such pass, since no further segment was published before the consumer applied one).
- in a real Pi 1.10.0: turn 37 of the conversation behind one lost answer, and the same behind two and three: the request that still declares the third segment is answered with the fifth, and holds 9 messages where the conversation with no answer lost holds 23, for five turns (`OUTSIDE-explore-one-lost-answer-folds-twice-in-pi`); at 1,000 tokens a turn turn 65, behind the lost answer of turn 64, and at 4,000 turn 19, behind that of turn 18 (the folds behind which a further segment stood published; behind a fold with none, no such pass).
- under every arm, the two holds among them: pass 5 of the road in which the consumer starts anew behind a lost answer and finds its boundary by `transform.boundary` (row 11). Its request declares the rendered boundary, whose answer nobody applied, and the pass moves on (`rendered 3->4`); the test's counter reads 0 there, since the request does declare what is rendered.

In none of these did an applied answer lose a message (0 missing in 21 of 21 cells of the run through the daemon process). Under `held` the count is 0 in every road but that last one; under `held-where-declared` it is 0 in the roads whose request names a segment, and as on the default branch in the two that send `null`.

### Sentences of the documents

No sentence of a document is contradicted by a run of this seat. Three sentences say what the default branch does, and the runs agree with them word for word: D78 in `docs/DECISIONS.md` ("It is in use from the first answer of the daemon that holds it, also where that answer was lost on its way and no request had it"), Section 7.10.4 of `docs/host-wire-protocol.md` ("does not take back a segment once a response has rendered it, even where that response was lost on its way and no request held the segment"), and the comment at `newest_fold_below_an_edit` in `crates/daemon/src/transform.rs`. They are the sentences by which the statement of the source is not met, as seat h365 wrote on 30 December. One sentence is what the prototype stands on: Section 7.10.5, "`boundary` ... The consumer declares it on its next pass." The README says nothing of a confirmation of an edit (its table of harnesses has the column "History editing" and no word on it).

### What the seat decided, and why

1. The target: the first half of O5.3, at the one place where the record gives it up by decision (D78), since h365 had shown the gap from the wire document and no seat had built the other side. The second half (a user instruction against tool output) is in tickets' hands today (#2624, #2627, #2634) and was left.
2. Three arms and not two: the first hold (`held`) made 22 of the daemon's tests fail, all of them with requests that declare nothing, so the seat added `held-where-declared` and measured both.
3. The branch's build holds as `held` does (the bet's own words); the candidate that the seat proposes is `held-where-declared`. A test binary and the fixture take the arm from `H539_UNDECLARED_ADVANCE`.
4. The run through the daemon process uses seat h365's consumer and rig, copied with one import's path changed, since that consumer was written from the wire document alone and is no work of this seat's hand.
5. The hold takes the plan `Defer` for the whole pass, the smallest change that shows the idea; the seat did not build the hold of the coverage alone (`through_history_segment_seq`), which a version to land would take.
6. In the real harness an answer is lost by an instrument in the client of the seat's branch, and not by a standing daemon: a daemon that stands still for the plugin's five seconds serves no pass, so it renders nothing that an answer could be lost behind. The instrument is off without its variable and is no part of a tree that lands.
7. The real harnesses ran on the repository's own rigs as two earlier seats had put them together (h332's script for OpenCode, h365's for Pi), with a scripted provider that counts each request; the seat took one conversation shape for both and ran each cell three times.

### What did not hold, and what the seat left

- The default branch's advance behind an unapplied answer is narrower in a real conversation than on the seat's roads: it needs a further segment published before the consumer applies one (in the real OpenCode three lost answers in a row at a fold; in the real Pi a segment stands published behind most folds, so one lost answer is enough there; on the seat's roads a segment comes at every turn). The seat's first way to lose an answer in the real harness (the daemon standing still) showed no case at all.
- `held` as prototyped is no candidate to land: it also defers the hard fold that a session's descent owes (six tests) and an emergency pass's second run (two tests).
- The hold takes the consumer's word, and the shipped client's word is the newest boundary that an answer told it, also where it published nothing of that answer (row 6, third road). For the statement to hold whole, the client would declare the boundary of its last published output. A consumer that starts anew and finds the rendered boundary by `transform.boundary` declares it as well, and the pass behind a lost answer then moves on under every arm (row 11 of the first part).
- The second part's comparison of texts is coarser than the default branch's `enforce_block_identity`, and it counts the numbers of the cut messages back from the rendered segment's end.
- The bet named "summarizer runs begun" among the counts of its table, and the seat's tables do not hold that count: on the library roads the test writes the segments itself and no summarizer runs, and of the fixture's scripted summarizer the seat read only what it published. The nearest count is the segments stored at the end of a run in the real Pi: under either hold it is the count of the run with no answer lost in every cell (6, 6 and 7 at 2,000, 1,000 and 4,000 tokens a turn), and on the default branch's way behind the double fold it is 5, 5 and 8 (the last line of each file under `outside/h539/records/real-pi/`).
- Not run: the shipped `eidnara-host` with its payload, the daemon's integration tests (`crates/daemon/tests`) and the plugins' whole suites under the arms (the three plugin test files nearest the client pass with the instrument in: 308 tests), a provider at 97 percent behind a held pass, a turn of many tool calls, a lost answer made by a real timeout behind a render (a daemon that stands still renders nothing).
- The seat started the Python interpreter once by mistake to print its version (`OUTSIDE-explore-python-started-once`), and listed the scratch root itself twice, with a filter, when it cleared its scratch (`OUTSIDE-explore-listed-the-scratch-root`). Its last check of the campaign's branches may touch a third bound (`OUTSIDE-explore-sweep-of-the-campaigns-branches`).

### What it could become, in the lead's terms

The lead's text says that a finding becomes a row of the list, a word of a document or a line of the final report, and a ticket only where a person's words are lost. What the seat has for each:

- A row of the list, under O5.3's first half: on the default branch an edit counts as in use from the daemon's answer, so the boundary moves on behind an answer that nobody applied (the cases above); the consumer's own `boundary` would serve as the confirmation, and `held-where-declared` is the smallest form of it that the seat measured (one condition, no new wire member, 1 of 5,313 library tests changed, the ordinary road the same byte for byte).
- A word of a document: none is wrong today. If the hold were taken, three sentences would read "the first request that declares it" where they read "the first answer" (D78, Section 7.10.4, the comment at `newest_fold_below_an_edit`), and Section 7.10.5 could say that the declared `boundary` is the confirmation.
- A person's words: two runs speak to it, and the lead rules whether either is a loss. In the real Pi, behind one lost answer, fourteen of the session's newest messages (seven prompts of the person and the seven answers to them) stand under a summary five turns earlier than in the same conversation with no answer lost; what a model's summary keeps of them the seat did not measure, since its summarizer is a script. On the road with an edit, the text that the person's message has now reaches no request on the default branch (0 of 18 applied answers), by D78's own sentence; the seat made that case by hand and ran it in no real harness.

### Checks run on the branch

`cargo fmt --all -- --check` (0); `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` (0, behind each part); `scripts/forbid-comment-markers.sh` and `scripts/forbid-tool-literals.sh` (0); `bun run typecheck` in `packages/e2e-tests` and in `packages/opencode-plugin` (0); `biome check` of the seat's test file in the plugin (clean); the seat's own tests (5 library tests, 3 plugin tests) pass. The workspace's whole `clippy`, its docs and its test shards did not run.

### Where it stands

Requests: `OUTSIDE-explore-bet`, `OUTSIDE-explore-hold-until-declared`, `OUTSIDE-explore-hold-until-declared-2`, `OUTSIDE-explore-hold-until-declared-3`, `OUTSIDE-explore-one-lost-answer-folds-twice-in-pi`, `OUTSIDE-explore-edit-behind-a-lost-answer`, `OUTSIDE-explore-python-started-once`, `OUTSIDE-explore-listed-the-scratch-root`, `OUTSIDE-explore-sweep-of-the-campaigns-branches`, `OUTSIDE-explore-result-table` and this second part, `OUTSIDE-explore-result`. Records: the branch under `outside/h539/records/` and this host under `~/research/outside/records/`. At the seat's end its scratch directories are deleted, no process of its own runs, and the checkout's head stands on the remote branch with nothing outside a commit.

### The tip at the seat's last hour

At 16:01 UTC the default branch stood at `604c2afce4b3ec07f60e6acd2f30524273516542`, 89 commits on from the seat's read at its start. The files under the finding are the same there as at `54de8f1f33` (`git diff --stat` of `crates/daemon/src/transform.rs`, `window_coverage.rs`, `m0_compose.rs`, the plugin's `transform-session-client.ts` and `docs/host-wire-protocol.md`: no line), and D78's sentence stands in `docs/DECISIONS.md`. Of the 351 branches under `eid/eid-1/` at 16:03 UTC, 129 hold both sentences (D78's and Section 7.10.4's) and 222 were cut before the sentences stood; none changes either in its own commits, and none changes a line of `transform.rs` or `window_coverage.rs` that names `StaleSlice`, `newest_fold_below_an_edit` or the words "lost on its way". So the tickets in work pass the target over, as at the seat's start. One of them meets the prototype's form: `eid/eid-1/1898-deferred-m0-of-own-root` adds a condition on `plan == PassPlan::Defer` in `transform.rs`, and a hold that defers the whole pass would take that condition with it; the seat did not run the two together, and it is one more reason for a hold of the coverage alone. This check ran by program over every branch under the prefix; what that means for the bound on pull request #1448 stands in `OUTSIDE-explore-sweep-of-the-campaigns-branches`.
