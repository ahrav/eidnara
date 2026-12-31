OUTSIDE explore: a Find of a mark in a quiet project costs the same beside a loud one

## What I need

Nothing. This is an outside seat's finding for the lead. It stands behind `OUTSIDE-explore-table-2.md`.

## What I have

(seat h447, explore, fields, host x86_64, for the source's statement O5.5; the seat's branch `eid-outside/eid-1/outside-h447-fields`, debug profile; one run at 18:08 UTC on 31 December, nothing else running.)

**What I asked.** Table 2 was made in a store of one project. The daemon's page of a mark walks the project's decisions with the kernel's own walk of a matching page, whose documentation says that it reads one scope's decisions through the scope index where one scope alone can match, and otherwise reads the commit index and passes over each decision of another scope. So I asked whether a neighbour that writes much, or a second scope in the project itself, makes a Find of a mark dearer.

**What I did and saw.** One instrument of the daemon crate's `portable_build` lane on a real build, `the_mark_s_cost_beside_a_loud_neighbour`: a quiet project holds the decision and 100 records, and its newest record is the mark, behind which nothing of its own is made. A Find of the mark and a Find of the project's query are timed 20 times by turns on one gateway, at three moments. The medians, with the ranges, in milliseconds (`outside/h447/records/neighbour-1.jsonl`):

| moment | named | Find of the mark | Find of the query |
| --- | --- | --- | --- |
| the quiet project alone | 0 | 2.81 (2.75 to 6.79) | 3.42 (3.35 to 6.59) |
| behind 2,000 records that another project of the store stated | 0 | 2.76 (2.66 to 5.97) | 3.37 (3.25 to 4.20) |
| and behind one record kept for another person in the quiet project | 0 | 2.83 (2.67 to 4.88) | 3.51 (3.38 to 4.43) |

    TMPDIR=<scratch> H447_RECORDS=<file> cargo test -p daemon --test portable_build --locked the_mark_s_cost_beside_a_loud_neighbour -- --ignored --nocapture

The neighbour's 2,000 records and the second scope move the Find of the mark by less than the spread between its own turns, and it names nothing of either.

**What it leaves unestablished.** One run, one neighbour, 2,000 records; a store of many projects that each write, and a project with many scopes (a person's own records by the hundred) are not run. Debug profile.
