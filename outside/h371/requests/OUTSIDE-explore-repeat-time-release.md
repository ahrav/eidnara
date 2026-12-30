OUTSIDE explore: the rule on repeats timed in a release build: its cost stays, the projection beside it is four to six times faster

## What I need

Nothing. This is an outside seat's finding for the lead. It corrects one reading in `OUTSIDE-explore-repeat-reach.md`,
which you took at 22:46 UTC as filed: that request timed a debug build and said so; this one times a release build.

## What I have

Seat h371 (explore, system), host x86_64 (`uname -m`), for the source's statement O3.3.

**The run.** Branch `eid-outside/eid-1/outside-h371-system`, the rule at `2f76b95e9c`.
`cargo test --release -p daemon --lib --locked --no-run` (5 min 28 s on this host, 96 cores), then three runs of

    H371_CORPUS=<the list of 2,130 files> H371_OUT=$HOME/research/outside/records/time.release.txt \
      target/release/deps/daemon-fd716a46b9c49695 tests::transient_repeat_tests::the_time_of_the_rule_is_measured --exact

Seven runs a window in each; microseconds, the median of seven as each of the three runs gave it
(`outside/h371/records/time.release.txt`). The six tests of the file pass on the release build too.

| listed result, text behind it | by blocks, one round (head) | cut by lines | by blocks, with rounds | projection of the window |
|---|---|---|---|---|
| 4,000 B, 306,511 B | 1,156 / 1,163 / 1,152 | 1,165 / 1,177 / 1,175 | 1,156 / 1,161 / 1,169 | 487 / 488 / 488 |
| 4,000 B, 2,032,787 B | 7,017 / 6,964 / 6,990 | 7,039 / 7,005 / 7,094 | 7,018 / 6,977 / 6,996 | 1,260 / 1,208 / 1,282 |
| 64,000 B, 2,000,836 B | 14,362 / 14,408 / 14,320 | 14,461 / 14,473 / 14,406 | 14,343 / 14,461 / 14,350 | 1,254 / 1,234 / 1,209 |
| 1,000,000 B, 2,031,714 B | 39,058 / 39,305 / 39,092 | 59,332 / 64,606 / 66,551 | 364,429 / 365,995 / 385,387 | 2,441 / 2,418 / 2,507 |
| 1,000,000 B, 8,021,436 B | 42,886 / 43,198 / 55,006 | 112,336 / 112,887 / 125,797 | 1,329,810 / 1,362,616 / 1,341,657 | 5,024 / 5,035 / 5,017 |

The same build against itself: the head's form parts by 1 of 100 or less between the three runs in four cells and by
28 of 100 in the last (55,006 in one run against 42,886 and 43,198); the projection by 6 of 100 or less.

**What it shows.** Behind a small listed result the rule costs in a release build what it cost in the debug build
(7.0 ms at 2 MB in both), because the search was built at the workspace's optimization level 3 there already; it
reads about 290 MB of later text a second. The projection is four to six times faster in release (1.26 ms against
5.4 ms at 2 MB). So beside the projection the rule is not "half at 300 KB and 1.3 times at 2 MB", as the debug
build read: it is 2.4 times the projection at 300 KB, 5.6 times at 2 MB, 11 to 12 times behind a listed result of
64 KB, and 16 and 8.5 times behind a listed megabyte. Behind a listed megabyte the rule itself is twice as fast in
release (39 and 43 ms against 82 and 86 ms), since the build of the search over its lines gains.

**One more thing tried.** The search built with the library's own choice of machine in the place of the contiguous
NFA, lines still cut at 256 bytes (debug build, two runs, `time.debug.auto-kind.txt`): 1,674 and 1,694 at 300 KB
against 1,280 to 1,294 (slower by 30 of 100), 4,552 and 4,558 at 2 MB against 7,001 to 7,033 (faster by 35 of 100),
and the same behind 64 KB and a megabyte. No gain to take.

**Limits.** One stage beside another, not a whole pass: I did not time a pass with and without the rule. A corpus
of this repository's files. Windows of megabytes are the far end.

**What I would change.** The cost is the walk over all text behind the listed result at every pass. A pass knows
which messages are new to it (the projection reuses the others), so a ticket's rule needs to look at the new blocks
alone and can keep its verdict on the others for the session; then the cost follows what a turn adds, not the
window. I did not build that.
