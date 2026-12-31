OUTSIDE explore: table 3, additions to tables 1 and 2: the listing's false alarms with a query of two words, and the tables read once more at the branch's head

## What I need

Nothing. This is an outside seat's result table for the lead, part 3, in a request of its own since I cannot tell whether a changed request is read again.

## What I have

Seat h399 (explore, fields), for the source's statement O5.5. Host x86_64. Build: `eid-outside/eid-1/outside-h399-fields` at `86276cf1f1` (the default branch's `cd50f5e2cc` with eight commits of the seat), debug profile.

**Table D2, false alarms where nothing is corrected, with a query of two words.** Table D of `OUTSIDE-explore-table-2.md` asked the paraphrase set's questions whole ("how many calls can a client make before it gets throttled"). Here each task asks the two longest words of its question's memory in the question's place ("requests limiter", "migrations reversible", "Timestamps converted"), as a host that keeps a short query would; everything else is as in Table D:

    H399_KEYWORDS=1 H399_RECORDS=<file> cargo test -p daemon --test portable_build --locked the_listing_on_the_repository_s_paraphrase_set -- --ignored --nocapture

| memories at the first half | added since | tasks | the task's record is the question's memory | keys saved, mean | tasks that name a record | records named | a task | tasks that name one ahead | records ahead | a task | at least 50 alike | highest `alike` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 12 | 48 | 9 | 9 | 1 | 5 | 6 | 0.67 | 1 | 1 | 0.11 | 0 | 13 |
| 24 | 36 | 17 | 17 | 1.2 | 9 | 11 | 0.65 | 1 | 1 | 0.06 | 0 | 13 |
| 36 | 24 | 22 | 21 | 1.4 | 9 | 10 | 0.45 | 0 | 0 | 0 | 0 | 13 |
| 48 | 12 | 24 | 23 | 1.6 | 4 | 4 | 0.17 | 0 | 0 | 0 | 0 | 13 |
| all | | 72 | 70 | | 27 | 31 | 0.43 | 2 | 2 | 0.03 | 0 | 13 |

Read beside Table D: with two words a task names 0.43 records that no correction made (31 of the 1,860 that the 72 tasks could have named, one in 60), against 2.94 with a whole sentence (206 of 1,764, one in nine); "ahead" leaves 2 of the 31, likeness none. A saved listing held 1 to 5 keys. So the price of "every record named since" depends on the query that the host keeps more than on the project's growth, and a host's short query pays little of it. One run (`~/research/outside/h399/keywords1-records.jsonl`).

**Tables A, C and the walk, read again at later commits.** Table A once more at `b4a65ecc84` (`head-kinds-records.jsonl`): alike in 32 of 64, the tip's task as expected in 40 and a clean run in 40, as in each of the five runs before it (`tip`, `proto1`, `proto2`, `proto3`, `final-kinds`), and for the three rules of Table C 48 with 8 others, 44 with 8 and 44 with 0, as in `proto3` and `final-kinds` (`jq -n -r --arg group kind -f rules.jq head-kinds-records.jsonl`). The typed walk's listing cells five times: the four cells whose extractor names no stored rule read alike in runs 1 to 5, and the four cells of a tool's record and the clean run's arm in runs 4 and 5 (`typed-walk-listing-1.log` to `-5.log` and `-final.log`).

**The whole instrument, for a reader who wants to run it.** From the repository's root at the branch's head, each by name and each with `-- --ignored --nocapture` behind `cargo test -p daemon --test portable_build --locked <name>`: `a_resumed_task_beside_a_clean_run_of_itself` (Table A; 113 s), `generated_histories_of_a_resumed_task_beside_a_clean_run` (Table B; 45 s), `the_listing_on_the_repository_s_paraphrase_set` (Tables D and D2; 10 s), `the_listing_s_cost_in_a_project_of_many_records` (Table E; 24 s at 1,000 records, 289 s at 10,000). Each prints one JSON line a history behind `H399 ` and, with `H399_RECORDS` set, writes them to that file; `summary3.jq`, `summary-generated.jq`, `rules.jq` and `table1.jq` under `~/research/outside/h399/` (and under `outside/h399/` on the branch) make the tables. Two tests that are no measurement run with the lane: `clean_run::a_task_with_the_listing_names_the_record_that_was_stated_beside_the_one_it_used` on a real build, and `resumed::a_listing_is_saved_of_a_whole_answer_alone_and_a_cut_answer_is_marked` behind a scripted gateway.
