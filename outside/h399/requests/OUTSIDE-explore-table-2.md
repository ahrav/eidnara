OUTSIDE explore: table 2, three rules for what a resumed task shows, their false alarms on the repository's own paraphrase set, and the cost

## What I need

Nothing. This is an outside seat's result table for the lead, part 2. Part 1 is `OUTSIDE-explore-table-1.md`.

## What I have

Seat h399 (explore, fields), for the source's statement O5.5. Host x86_64. Every figure here is from a run at `c005454fd0` of `eid-outside/eid-1/outside-h399-fields` (the default branch's `cd50f5e2cc` with five commits of the seat), debug profile, but the 10,001 records and the first of the three runs of 1,001 in Table E, which ran at `ff1e4859dd`, before the two marks were added; the records are `~/research/outside/h399/final-*.jsonl`, and each table was read a second time, alike, in an earlier run of the same code (`proto3`, `generated3`, `paraphrase2`).

The prototype (`crates/portable-conformance/examples/resumed_task.rs`, option `--listing`) saves the keys that the task's first Find named. Its second start asks the saved query again and names each record that the query names now and did not name then, with two marks: `ahead` (the query names it ahead of the record that the task used, or names that record no longer, so a clean run would look at it first) and `alike` (of the words that either summary holds, the hundredths that both hold; version control finds a renamed file the same way, by likeness at the time of reading, where nothing recorded the rename). So one run of the prototype answers for three rules a host could keep: show every record named since; show those ahead; show those at least 50 hundredths alike.

**Table C, the three rules over the histories of table 1.** "Holds": the task's result holds what the person expects, in the record that the task used or among the records shown. "Another": a record is shown that is not the expected text.

| what the host is shown | Table A: holds, of 64 | another, of 64 | Table B: holds, of 108 | another, of 108 |
| --- | --- | --- | --- | --- |
| the tip's task, no listing | 40 | 0 | 54 | 0 |
| a clean run of the task | 40 | - | 42 | - |
| every record named since | 48 | 8 | 77 | 44 |
| those named ahead of the task's record | 44 | 8 | 69 | 34 |
| those at least 50 hundredths alike | 44 | 0 | 64 | 8 |

    jq -n -r --arg group kind -f rules.jq final-kinds-records.jsonl
    jq -n -r --arg group class -f rules.jq final-generated-records.jsonl

By kind, where the rules part (Table A, 4 histories a kind): the correction as a record of its own in the decision's words but for the value is held by all three (4, 4, 4; `alike` 77); in words that hold one of the query's two it is held by the first rule alone (4, 0, 0; it stands behind the decision and is 18 alike); with none of the query's words by none (0, 0, 0). A record on another subject that holds the query's words is shown by the first two rules (4 of 4 each, also beside a correction under the key) and not by the third (0; 23 alike). In Table B the third rule shows another record in 8 histories, each time an earlier statement on the same subject that a later one overtook (`fire each kiln glaze at the cobalt mark` where the ochre or the umber mark was stated later); in none is it a record on another subject.

**Table D, false alarms where nothing is corrected.** The repository's paraphrase set (`packages/e2e-tests/tests/fixture-production-search.test.ts`: sixty memories of one web service, 24 questions in other words, each with the memory that answers it). A project holds the first 12, 24, 36 or 48 memories; a task with the listing is begun for each question whose memory is among them (2 of the 24 named no result among the first 12 and began none); the other memories are stated; each task is started again. No memory corrects another, so every record named since is a false alarm.

    H399_RECORDS=<file> cargo test -p daemon --test portable_build --locked the_listing_on_the_repository_s_paraphrase_set -- --ignored --nocapture

| memories at the first half | added since | tasks | keys saved, mean | tasks that name a record | records named | a task | tasks that name one ahead | records ahead | a task | at least 50 alike | highest `alike` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 12 | 48 | 7 | 2.6 | 7 | 51 | 7.29 | 2 | 16 | 2.29 | 0 | 13 |
| 24 | 36 | 17 | 3.8 | 16 | 68 | 4 | 7 | 16 | 0.94 | 0 | 15 |
| 36 | 24 | 22 | 6.1 | 18 | 60 | 2.73 | 9 | 17 | 0.77 | 0 | 14 |
| 48 | 12 | 24 | 8 | 12 | 27 | 1.13 | 2 | 5 | 0.21 | 0 | 14 |
| all | | 70 | | 53 | 206 | 2.94 | 20 | 54 | 0.77 | 0 | 15 |

Read: one in nine of the records added since entered a question's listing (206 of the 1,764 that the 70 tasks could have named: 7 x 48, 17 x 36, 22 x 24 and 24 x 12), so "every record named since" grows with the project and a host that shows them all shows three records a task that no correction made. "Ahead" cuts that to 0.77 a task, and likeness to none of 206 (the highest is 15 hundredths). Each cut has its price in Table C: "ahead" loses the correction that stands behind the decision, likeness loses the correction in other words. A saved listing held 1 to 20 keys, and a state file 173 to 916 bytes.

What a likeness rule cannot tell, by its arithmetic and without a run: a statement that changes the subject by one word is as alike as one that changes the value by one word (7 of 9 words in both cases).

**Table E, what the listing costs.** A second start, wall time around the task's process (the gateway's start and its Bind are in both arms):

| project | the tip's task | with the listing | more |
| --- | --- | --- | --- |
| the 64 histories of Table A, a few records each | 23.8 ms (20 to 27) | 25.4 ms (21 to 30) | 0.5 ms where no record is named since (48 histories), 4.9 ms where one is (16) |
| 1,001 records, nothing changed, 20 turns | 20.3 ms (20 to 21) | 30.3 ms (30 to 32) | 10.0 ms |
| 1,001 records, the correction beside the decision | 20.5 ms | 32.6 ms (32 to 34) | 12.1 ms |
| 10,001 records, nothing changed, 20 turns | 21.6 ms (21 to 24) | 93.8 ms (88 to 103) | 72.2 ms |
| 10,001 records, the correction beside the decision | 22.2 ms | 94.6 ms (92 to 101) | 72.4 ms |

    H399_FILL=1000 H399_TURNS=20 H399_RECORDS=<file> cargo test -p daemon --test portable_build --locked the_listing_s_cost_in_a_project_of_many_records -- --ignored --nocapture

The same build against itself: the tip's arm of Table A in three runs 23.95, 23.78 and 23.77 ms; the 1,001 records three times, 20.2, 20.25 and 20.25 ms for the tip's task and 30.0, 30.3 and 30.5 ms with the listing (`cost1000`, `final-cost1000`, `final-cost1000-again`). So the listing's cost is one Find of the project, about 10 ms a thousand records on this debug build and growing with the project, where the Read alone does not grow; and 49 bytes of state for one key (147 against 98).

**Limits.** Debug profile alone: the same lane under `--release` ends at the daemon's start with `native_payload_invalid`, since a release build refuses the lane's development payload (`~/research/outside/h399/release-cost1000-run.log`), so no release figure stands here. One host, 96 cores, nothing else of the seat running during the cost runs. The 10,001 records were run once. The filler records hold no word of the query. The paraphrase set is one corpus of one size; its questions are whole sentences, and a host's query of two or three words would name fewer records.
