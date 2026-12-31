OUTSIDE explore: table 2, what the road by time costs by project size and by records made since

## What I need

Nothing. This is an outside seat's finding for the lead. It is a table behind the finding `OUTSIDE-explore-road-by-time.md`.

## What I have

(seat h447, explore, fields, host x86_64, 96 cores, for the source's statement O5.5; default branch at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, debug profile, the seat's code at `12fe0296a5` on `eid-outside/eid-1/outside-h447-fields`; each run alone on the host, 17:24 to 17:31 UTC on 31 December.)

**How it was made.** One instrument of the daemon crate's `portable_build` lane on a real build: a project holds the decision and `H447_FILL` records beside it, none of which holds a word of the query; three tasks are stopped half way (the tip's, the one with seat h399's listing, the one with the mark); then 0, 1, 10 and 100 records on other subjects are made, and at each count every call is made 20 times by turns.

    TMPDIR=<scratch> H447_RECORDS=<file> H447_FILL=<10, 1000 or 10000> H447_TURNS=20 H447_SINCE=0,1,10,100 cargo test -p daemon --test portable_build --locked the_mark_s_cost_by_project_size_and_by_records_since -- --ignored --nocapture

Every figure is a median of 20 with its range in brackets, in milliseconds. The spread of the same call against itself stands in a column of its own: the saved query's Find asked twice in each turn, and the tip's task started twice in each turn, each as the second minus the first. A difference inside that column's range is none.

**Table 2a. The Finds alone, on one gateway that is bound once** (`cost3.jq`). The Find of the mark is of the mark that the task saved, the newest record when it stopped. The Find of two words is of two words that every record made since holds and no other record does, so it names the same records as the mark, were the words known. The limit is the contract's largest, 32.

| records in the project | made since | named | Find of the mark | Find of two words that name the same records | Find of the saved query (names the decision) | the saved query again, minus itself |
| --- | --- | --- | --- | --- | --- | --- |
| 11 | 0 | 0 | 2.35 (2.26 to 2.53) | 0.9 (0.81 to 1.02) | 2.75 (2.6 to 4.02) | 0.05 (-1.06 to 0.24) |
| 11 | 1 | 1 | 4.36 (4.28 to 4.53) | 2.87 (2.76 to 2.96) | 2.92 (2.77 to 3.86) | -0.05 (-0.95 to 0.17) |
| 11 | 10 | 10 | 6.67 (6.52 to 6.88) | 5.34 (5.27 to 5.42) | 3.1 (2.91 to 4.27) | -0.09 (-1.15 to 0.18) |
| 11 | 100 | 32 of 100, cut | 12.69 (12.45 to 13.04) | 12.09 (11.99 to 12.44) | 3.88 (3.76 to 5.14) | -0.21 (-1.22 to -0.08) |
| 1001 | 0 | 0 | 2.81 (2.63 to 3.12) | 6.79 (6.66 to 7.01) | 8.97 (8.84 to 9.82) | -0.2 (-1.18 to 0.14) |
| 1001 | 1 | 1 | 4.74 (4.48 to 4.83) | 8.77 (8.61 to 8.92) | 8.98 (8.82 to 9.9) | -0.16 (-0.81 to -0.01) |
| 1001 | 10 | 10 | 7.02 (6.77 to 7.14) | 11.36 (11.3 to 11.52) | 9.1 (8.74 to 10.21) | 0.16 (-1.11 to 0.39) |
| 1001 | 100 | 32 of 100, cut | 13.25 (13.02 to 14.32) | 18.55 (18.46 to 21.38) | 10.14 (9.98 to 11.01) | -0.22 (-0.95 to -0.06) |
| 10001 | 0 | 0 | 3.61 (3.48 to 4.06) | 63.48 (62.9 to 67.46) | 67.53 (67.12 to 72.62) | -1.02 (-3.67 to 3.16) |
| 10001 | 1 | 1 | 6.05 (5.92 to 6.39) | 66.65 (66.34 to 67.09) | 66.67 (66.35 to 68.09) | -0.14 (-0.93 to 1.49) |
| 10001 | 10 | 10 | 8.18 (7.67 to 9.2) | 69.26 (68.45 to 71.95) | 66.68 (66.02 to 70.2) | -0.01 (-3.78 to 5.73) |
| 10001 | 100 | 32 of 100, cut | 14.42 (14.26 to 15.33) | 63.4 (63.15 to 64.17) | 67.73 (67.49 to 71.69) | -0.51 (-1.79 to 2.14) |

A Find of a mark behind which nothing was made takes 2.4, 2.8 and 3.6 ms at 11, 1,001 and 10,001 records, where the two Finds by words take 0.9 to 2.8, 6.8 to 9.0 and 63.5 to 67.5 ms: a Find by words reads the project, and a Find of a mark reads what was made behind it, up to the limit. What the mark takes more follows the records it names: about 2 ms for the first, which is the lookup of the results' keys and the read of their heads that every Find's results pass, and 0.3 to 0.5 ms for each further one. The two Finds that name the same 32 records differ by 0.6 ms at 11 records (12.7 against 12.1).

**Table 2b. The second starts, each a process that starts its gateway, binds, asks and ends** (`cost4.jq`).

| records in the project | made since | the tip's task | the tip's task again, minus itself | the listing, minus the tip's | the mark, minus the tip's | records the mark's task named and read |
| --- | --- | --- | --- | --- | --- | --- |
| 11 | 0 | 21.05 (20.27 to 22.42) | 0.14 (-1.08 to 0.83) | 3.9 (2.41 to 4.58) | 3.13 (2.34 to 4.45) | 0 |
| 11 | 1 | 20.73 (20.28 to 21.7) | 0.12 (-0.95 to 1.16) | 3.22 (2.42 to 3.7) | 6.26 (5.5 to 6.84) | 1 |
| 11 | 10 | 21.46 (20.86 to 22.16) | -0.16 (-0.96 to 0.53) | 3.08 (2.2 to 4.21) | 24.06 (22.15 to 25.09) | 10 |
| 11 | 100 | 22.42 (20.9 to 23.41) | -0.84 (-1.96 to 0.5) | 2.88 (1.25 to 6.26) | 66.49 (63.74 to 68.73) | 32, cut |
| 1001 | 0 | 20.62 (19.35 to 21.59) | -0.12 (-1.24 to 1.59) | 9.41 (7.51 to 10.45) | 3.14 (1.22 to 4.32) | 0 |
| 1001 | 1 | 20.78 (19.14 to 21.88) | -0.04 (-1.25 to 1.51) | 9.6 (7.05 to 10.8) | 7.07 (5.33 to 8.66) | 1 |
| 1001 | 10 | 21.72 (21.12 to 22.38) | -0.62 (-1.67 to 0.16) | 8.79 (8.19 to 10.27) | 23.48 (22.01 to 24.82) | 10 |
| 1001 | 100 | 22.55 (22.07 to 23.18) | -0.62 (-1.63 to 1.14) | 10.12 (9.13 to 11.26) | 68.28 (65.6 to 69.58) | 32, cut |
| 10001 | 0 | 21.83 (21.38 to 23.78) | -0.13 (-2.41 to 0.24) | 70.57 (67.6 to 91.1) | 4.91 (2.38 to 6.88) | 0 |
| 10001 | 1 | 21.75 (20.96 to 27.23) | -0.16 (-4.84 to 0.59) | 68.8 (67.68 to 79.6) | 9.29 (3.6 to 10.66) | 1 |
| 10001 | 10 | 22.21 (22 to 26.96) | -0.55 (-4.71 to -0.22) | 67.93 (65.5 to 85.47) | 27.19 (24.14 to 30.81) | 10 |
| 10001 | 100 | 22.84 (22.59 to 27.13) | -0.91 (-4.69 to 0.25) | 70.14 (67.75 to 88.11) | 71.78 (69.4 to 81) | 32, cut |

A second start with the mark costs 3 to 5 ms more than the tip's where nothing was made, at every size, where the listing costs 3 to 4, 9 to 10 and 68 to 71 ms more, since it asks the saved query again. Each record that the mark names costs the task about 2 ms more, since the example reads each one: 6 to 9 ms for one, 23 to 27 for ten, 66 to 72 for the 32 that the limit takes of a hundred. A host that shows the pairs alone, or reads only those that are near its record, pays less; that is not measured.

**The first half.** The task with the mark asks at its first half for the one newest record behind its own. Its first half took, whole and once a size, 31, 38 and 98 ms at 11, 1,001 and 10,001 records; the Find of its query is part of each, at about 3, 9 and 67 ms in Table 2a.

**What the two earlier pages cost, which is why the page is as it is.** (1) The first page read the explicit-search surface from its newest row down to the mark (commit `f465676a37`, run 16:15 to 16:21 UTC, `cost-10-1.jsonl`, `cost-1000-1.jsonl`, `cost-10000-1.jsonl`). A Find of the mark took, at 0, 1, 10 and 100 records made since, 2.5, 4.1, 11.8 and 60.1 ms at 11 records, 3.3, 37.8, 42.2 and 86.8 ms at 1,001, and 94.2, 97.5, 112.9 and 168.4 ms at 10,001; the first half took 30, 527 and 1,949 ms. The page paid for rows that the daemon makes by itself: in one run of 4,001 records a temporary line in the gateway printed `H447-PROBE page rows 0 cut false kinds {}` three times at once behind the fill and, 20 s later, `H447-PROBE page rows 452 cut false kinds {"memory/observation": 452}` three times, while the same Find went from 3.3 to 4.7 ms to 130 to 141 ms (`probe-4000.log`, `probe-4000.jsonl`; the line is no part of the branch). (2) The second page walked the project's decisions down to the mark whatever the limit (commit `7994db891e`, run 16:51 to 16:59 UTC, the rows in `cost-of-the-page-that-walked-to-the-mark.md`): the Finds as in Table 2a within 0.3 ms, but for 32 named of 100 (15.9, 16.7 and 18.0 ms), and a first half of 31, 96 and 184 ms, since its ask for one record walked every decision behind the task's own. (3) The final page, behind a wait: in a project of 4,001 records a Find of the newest record as a mark took 2.9 ms at once behind the fill and, 20 s later, 6.5 ms once and then 2.6 to 3.1 ms (`parts-4000-wait.jsonl`, `the_parts_of_a_find_of_a_mark_by_project_size` with `H447_WAIT_MS=20000`); a Read of the oldest record took 1.8 ms there, a Read of the newest 1.7 ms, a Find of the query 28.0 ms.

**What the table leaves unestablished.** Debug profile; the release profile is not run (seat h399 found that the lane's daemon refuses its development payload under `--release`). One host, one run of each size on the final page, 20 turns a stage. The records are short (a summary of about 50 bytes and one rationale); long texts and a store with many projects are not run. The records made since are of one project and one kind; a project in which most decisions made since are of another domain (block order, named files, a capture's statement records) makes the page walk them, which the 64 decisions a walk bound and no figure here shows. Every second start is a new process, so the 21 ms of the tip's task is mostly the gateway's start and its Bind.
