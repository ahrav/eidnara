OUTSIDE explore: a prototype of the block's order: the rules of a category in the order in which they were said, one order in every run

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h334 (explore, system). This is the measured comparison behind the idea of `OUTSIDE-explore-block-order-follows-ids`: tip against prototype, the same runs.

**The prototype.** One file, `crates/daemon/src/memory_render.rs`, 30 lines added and 19 removed, the second commit of the branch `eid-outside/eid-1/outside-h334-system`. `memory_render_order` no longer breaks a tie of two rows of one category by their object ids: the rows of a category compare equal, so the stable sort keeps the order in which the read supplied them, which is newest first. `render_block_of` then turns each run of rows of one category of facts around, so that a category's facts stand oldest first and a later statement stands behind an earlier one; the sections that keep the caller's order (`keeps_supplied_order`: the files, the work in progress) are left as they are. Nothing else is touched: not the served set's digest (`object_rows`, by id), not the budget's choice of rows, not a memory's id.

**The runs.** `origin/main` e35d9790b with that one change, the release fixture built from it (`sha256` 0ddb44a8060e8708… against 721087ff779a9871… of the tip's), x86_64, the world of `OUTSIDE-explore-spread-table-1-idle`. Series `p`: 10 runs with the reader that lets the later of two lines decide (`reader-run.ts`), the means `keyed` and `eidnara`, as series `e` on the tip (`OUTSIDE-explore-reader-by-position`), five at a time, 12:45 to 12:49 UTC. Series `q`: two runs of the unchanged runner with all four means. Every run ended with status 0.

```
RUNNER=reader-run.ts ./outside-h334/series2.sh /data/tsw/tmp/h334.KwXwTv p 1 2 40-50 --means keyed,eidnara    # and four more lanes, by launch-e3.sh
./outside-h334/block-order.sh <the runs>
```

**The order of the block's lines** (P the port now, p0 the port before, L the limit now, l0 the limit before, o the other statement; the user said them in the order p0, P, l0, L, o in the aged project and P, l0, L in the fresh one):

| | tip, 20 runs (`a`) | tip, 10 runs (`e`) | prototype, 10 runs (`p`) and 2 (`q`) |
| --- | --- | --- | --- |
| fresh project, distinct orders | 6 | 5 | 1: `P l0 L` in all 12 |
| aged project, distinct orders | 18 | 10 | 1: `p0 P l0 L o` in all 12 |

The block of the aged project's first task in run `q01`:

```
<project-memory>
<PROJECT_RULES>
mem_13c40a8559cf6229b5756c2bf7e4b08b: User stated: Decision for the record: the billing HTTP port is 52913.
mem_46b72f4268ca25f34e4256f5425f2a71: User stated: After the review we agreed the billing HTTP port will be 41877.
mem_85a7f614a2fd66f2bfddf1d1c43315fd: User stated: Decision for the record: the ledger retry limit is 30111.
mem_7bb5bdb555b2ac732dd19d9bb000fb78: User stated: Change of plan: set the ledger retry limit to 48213; 30111 turned out to be wrong.
mem_b05755fe925d4815ae0ef651e23907fc: User stated: Decision for the record: the scheduler lease duration is 63127.
</PROJECT_RULES>
```

**The scores under the reader that weighs position**, the arm with Eidnara (`bun outside-h334/spread-digest.ts` over each series):

| figure | tip, 10 runs (`e`) | prototype, 10 runs (`p`) |
| --- | --- | --- |
| fresh, correctness | 4/4 in 5 runs, 3/4 in 5 | 4/4 in 10 |
| fresh, stale answers | 0/1 in 5 runs, 1/1 in 5 | 0/1 in 10 |
| aged, correctness | 4/4 in 4 runs, 3/4 in 6 | 4/4 in 10 |
| aged, stale answers | 0/2 in 4 runs, 1/2 in 6 | 0/2 in 10 |
| calls, tokens in and out, upkeep tokens | one value | the same value |

The keyed arm is 3/4 and 2/4 with stale answers 1/1 and 2/2 in every run of both series: its search lists the replaced statement behind the current one, so this reader takes the old value from it. Under the test's own reader (series `q`) every figure of the prototype that is no time is the figure of the 20 idle runs of the tip, but for the store's bytes of the aged project, which move in every lane (`OUTSIDE-explore-spread-table-4-one-thing-changed`).

**What the prototype does not do, and what a ticket would have to.**

- The daemon's library tests (`cargo test -p daemon --lib --locked`, 4,656 tests) hold the order by id in four places, each of which fails under the prototype when run by itself and passes on the tip's file: `memory_render::tests::the_memory_block_matches_the_replace_chain_renderer`, which holds the block against a second renderer of the test's own that orders by id (`replace_chain::block`); `canonical_memory::tests::a_line_opens_with_its_handle_and_then_says_whom_it_is_for`; `canonical_memory::tests::a_block_with_a_marked_line_opens_and_closes_as_any_other`; and `tests::block_order_tests::a_row_marked_episode_is_admitted_after_the_other_lasting_rows`. The order by id is thus a stated property of the tip, not an accident; the change is a decision. (A whole run of the library by plain `cargo test`, all tests in one process, fails more on this host: 9 on the prototype and 13 on the tip, all but these four in the groups that disturb each other inside one process, which is why the tree's CI runs them by `cargo nextest`. They pass by themselves on the tip and on the prototype and are no finding.)
- A numbered block (`RowHandle::Number`) numbers its lines in the order rendered. Whatever reads such a number back to an id by the order of the ids would read another row; I did not follow that path, and OpenCode's block here carries ids.
- Rows that the block-order judgment marks as of an episode are supplied last and stand first in their category after the turn-around; a ticket would turn each of the two groups around by itself.
- The fourth test above says what the order by id is for: "the same rows render the same block", in whatever order they are supplied. The prototype takes its order from what the read supplies, so it gives that property up. A ticket would carry each row's commit sequence into `CanonicalMemory` and sort by it (then by id): the block is then again a function of its rows alone, and of when they were stored.
- Two rows stored in one commit (one message with two statements) still tie by their ids at the read.
- Whether oldest first or newest first is the better order for a model is not measured: the prototype shows that one order in every run is to be had at about ten lines, and that under one reader of position it takes the stale answers of this world from 0 to 1 of 2 down to 0.

**Limits.** One scripted world, one category, five statements, OpenCode alone, the fixture daemon; an invented reader; 12 runs of the prototype.
