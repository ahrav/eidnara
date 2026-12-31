OUTSIDE explore: table 1, the host's resumed task against a clean run of itself, history by history

## What I need

Nothing. This is an outside seat's result table for the lead, in parts; this is part 1.

## What I have

Seat h399 (explore, fields), for the source's statement O5.5. Host x86_64. Build: the default branch at `cd50f5e2cc0d20f3357f3fab73eba05481f7f30b` with the commits of `eid-outside/eid-1/outside-h399-fields` up to `238354782c`, debug profile. The instrument is `crates/daemon/tests/portable_build/clean_run.rs` on that branch: a real build's `eidnara-host`, its gateway and the conformance crate's build provider, one data root, one project a history.

A history: the decision "fire each kiln glaze at the amber mark" is stated in a project of its own; the example `resumed_task` is started with the query "kiln glaze" and killed at its half-way line (once as the tip has it, once with the prototype's `--listing`); the changes are played through the build's seeding mode and the operator's erase; the daemon is restarted where the history says so; then three tasks run to their ends: the stopped one, the one with the listing, and a clean one with a state file of its own (its first half and its second start with nothing between). "Expected" is what a person who made the changes expects to stand: the last statement on the subject whose record was not taken out. The correction is "fire each kiln glaze at the cobalt mark"; "in words that hold one of the query's two" it is "every glaze firing goes to the cobalt mark from now on", and with none "the cobalt mark is where each firing stops from now on"; the record on another subject is "keep the kiln glaze buckets on the lower shelf".

**Table A, the sixteen kinds, four histories each (a checkout and a folder with no repository, each with the daemon restarted behind the changes and without; the four of a kind read alike in every kind).**

    H399_RECORDS=<file> cargo test -p daemon --test portable_build --locked a_resumed_task_beside_a_clean_run_of_itself -- --ignored --nocapture

Columns: kind | histories | resumed and clean ended alike | expected | the resumed task printed | as expected | a clean run printed | as expected | the listing task's result holds the expected | what the listing task names since.

| kind | n | alike | expected | resumed (tip) | ok | clean run | ok | listing holds | named since |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| nothing changed | 4 | 4 | the decision | the decision, told `content` | 4 | the decision | 4 | 4 | nothing |
| corrected, the key kept | 4 | 4 | the correction | the correction, told `changed` | 4 | the correction | 4 | 4 | nothing |
| corrected twice, the key kept | 4 | 4 | the correction | the correction, told `changed` | 4 | the correction | 4 | 4 | nothing |
| corrected under its key in words that hold one of the query's two | 4 | 4 | the correction | the correction, told `changed` | 4 | the correction | 4 | 4 | nothing |
| corrected under its key in words that hold none of the query's | 4 | 0 | the correction | the correction, told `changed` | 4 | no result (the Find named no result) | 0 | 4 | nothing |
| the correction is a record of its own beside the decision | 4 | 0 | the correction | the decision, told `content` | 0 | the correction | 4 | 4 | the correction |
| the correction is a record of its own, in words that hold one of the query's two | 4 | 4 | the correction | the decision, told `content` | 0 | the decision | 0 | 4 | the correction |
| the correction is a record of its own, in words that hold none of the query's | 4 | 4 | the correction | the decision, told `content` | 0 | the decision | 0 | 0 | nothing |
| a record on another subject holds the query's words | 4 | 0 | the decision | the decision, told `content` | 4 | the other subject's record | 0 | 4 | the other subject's record |
| corrected under its key, and a record on another subject holds the query's words | 4 | 0 | the correction | the correction, told `changed` | 4 | the other subject's record | 0 | 4 | the other subject's record |
| retired | 4 | 4 | no result | no result (the Find named no result), told `-` | 4 | no result (the Find named no result) | 4 | 4 | nothing |
| retired, then the correction stated as a new record | 4 | 0 | the correction | no result (only a record marked `inferred` is left), told `-` | 0 | the correction | 4 | 0 | nothing |
| the correction stated as a new record, then the decision retired | 4 | 0 | the correction | no result (only a record marked `inferred` is left), told `-` | 0 | the correction | 4 | 0 | nothing |
| retired, and a record on another subject holds the query's words | 4 | 0 | no result | no result (only a record marked `inferred` is left), told `-` | 4 | the other subject's record | 0 | 4 | nothing |
| erased | 4 | 4 | no result | no result (the Find named no result), told `-` | 4 | no result (the Find named no result) | 4 | 4 | nothing |
| erased, then the correction stated as a new record | 4 | 0 | the correction | no result (only a record marked `inferred` is left), told `-` | 0 | the correction | 4 | 0 | nothing |

Totals of the 64: resumed and clean alike in 32; the resumed task as expected in 40; a clean run as expected in 40; the listing task's own record as expected in 40, and its result (the record or one named since) holds the expected in 48. The first run of the same instrument, before the prototype was written and so on the tip's own example, read 32, 40 and 40 as well (`~/research/outside/h399/tip-records.jsonl`; the second is `proto1-records.jsonl`; `summary3.jq` and `table1.jq` beside them make the rows).

What the rows say, kind by kind:

- A correction under the decision's key reaches the resumed task whatever its words (16 of 16, told `changed`), also behind a restart and in the folder with no repository. A clean run loses it where the corrected text holds none of the query's words (0 of 4, "the Find named no result") and where a newer record on another subject holds them (0 of 4): the key is worth more than the question there.
- A correction that is a record of its own beside the decision reaches the resumed task in 0 of 12. A clean run finds it only where it holds both of the query's words (4 of 4): with one word the decision still ranks first (0 of 4), with none nothing finds it (0 of 4).
- The listing reaches it with both words and with one (8 of 8), since it holds the set of what the query named and not its first place, and not with none (0 of 4). It also names the record on another subject (8 of 8 histories that hold one): a false alarm, shown beside the record that the task used and not in its place.
- Behind a retirement or an erase the three tasks part by the label alone: this build serves every record that its seeding writes as `inferred`, the example's first half takes a marked record where each result has a mark, and its second start takes none ("only a record marked `inferred` is left; no result", by design: `crates/daemon/tests/portable_build/resumed.rs`, the doc comment of `a_stopped_task_prints_the_correction_and_its_state_file_holds_no_text`). So a clean run prints the correction there and both resumed tasks print nothing (12 of 12), and it prints the other subject's record where the person expects none (4 of 4). With records that carry no label (what a typed statement becomes) this lane cannot be run; the four cells of the typed walk in the finding `OUTSIDE-explore-correction-beside-the-decision.md` are that case for the correction beside the decision.

**Table B, generated histories.** Every history of one change and of two, and 40 of three drawn by a fixed sequence, from eight changes (a correction under the key in words that hold two, one or none of the query's words; a restatement as a record of its own, likewise three; a record on another subject; a retirement), each statement with a mark of its own; a checkout and a folder by turns (54 and 54), each fourth with the daemon restarted (27):

    H399_RECORDS=<file> cargo test -p daemon --test portable_build --locked generated_histories_of_a_resumed_task_beside_a_clean_run -- --ignored --nocapture

By where the expected statement stands:

| the expected statement stands in | query words it holds | n | alike | resumed ok | clean ok | listing holds | listing names another record |
| --- | --- | --- | --- | --- | --- | --- | --- |
| a record of its own | 0 | 23 | 12 | 0 | 0 | 0 | 6 |
| a record of its own | 1 | 15 | 5 | 0 | 5 | 11 | 5 |
| a record of its own | 2 | 16 | 0 | 0 | 13 | 12 | 5 |
| no record | - | 9 | 6 | 9 | 6 | 9 | 0 |
| the decision's record | 0 | 16 | 0 | 16 | 0 | 16 | 11 |
| the decision's record | 1 | 15 | 7 | 15 | 7 | 15 | 9 |
| the decision's record | 2 | 14 | 11 | 14 | 11 | 14 | 8 |

Totals of the 108: alike in 41; resumed as expected in 54; a clean run in 42; the listing's result holds the expected in 77. The resumed task is right in every history whose expected statement stands in the decision's own record or in none (54 of 54) and in no history whose expected statement is a record of its own (0 of 54). The listing's 8 misses among the records of their own that hold a word of the query are the eight histories with a retirement, by the label rule above (`jq 'select(.stands_in=="a record of its own" and .words>=1 and (.listed.holds|not))' generated1-records.jsonl`); its 23 misses with no word are the residue that no question reaches.

**What a pass leaves unestablished.** The seeding writes every record as `inferred`; a model's own reading of two rules in one block is not measured; one host, one run of each table (Table A twice, alike); the histories are the seat's own alphabet of changes, not a sample of what people do, so the counts say which kinds part and not how often they occur.
