OUTSIDE explore: what a rule on repeats takes by chance, and what it costs a pass: by blocks 21 of 100 printed files of one kind, by lines 13 of 10,000 bytes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h371 (explore, system), host x86_64 (`uname -m`), for the source's statement O3.3. This is the measurement
against my own prototype: the price of knowing a repeat by what a block says. The roads and the prototype are in
`OUTSIDE-explore-repeat-kept-at-tip.md` and `OUTSIDE-explore-repeat-prototype.md`.

**The question.** A rule that knows a repeat by its words ("this block holds a line of a listed tool's result, word
for word") also meets lines that two texts share by chance. How much does it take that nobody repeated?

**The run.** Branch `eid-outside/eid-1/outside-h371-system` at `2f76b95e9c`, the test
`the_reach_and_the_cost_of_the_rule_are_measured` of `crates/daemon/src/transient_repeat_tests.rs`, debug build of
the daemon's library tests, one run of some minutes; two earlier runs on earlier builds of the branch gave the same
counts of blocks for the form with rounds. The corpus is 237 files of this repository: every ninth of the 2,130
tracked `.rs`, `.ts`, `.md`, `.json`, `.toml` and `.sh` files of 1,000 to 100,000 bytes outside fixtures and
`docs/properties/`, read from the branch's own tree (105 `.rs`, 112 `.ts`, 17 `.json`, 2 `.toml`, 1 `.md`; the
list is `outside/h371/records/corpus.txt` on the branch). Each file in turn is the result of the listed tool. Behind
it stand the 24 next files of the list, each printed by a tool that is not listed, and 24 paragraphs of
`docs/evaluator.md` that the model says. So 237 windows, 5,688 printed files and 5,688 said paragraphs, in none of
which anything repeats the listed file on purpose.

    H371_CORPUS=$HOME/research/outside/records/corpus.txt H371_PROSE=/data/tsw/checkout/docs/evaluator.md \
    H371_OUT=$HOME/research/outside/records/reach.txt \
      <the test binary> tests::transient_repeat_tests::the_reach_and_the_cost_of_the_rule_are_measured --exact

**What I saw, word for word** (`reach.txt`, the rows at the prototype's own least length of a line, 24 bytes):

    reach|least=24|printed file, other kind|blocks=1338|withheld_with_rounds=246|bytes=26393929|bytes_of_blocks_withheld_with_rounds=5034984|bytes_of_repeated_lines=525|withheld_in_one_round=10|blocks_cut_by_lines=10
    reach|least=24|printed file, same kind|blocks=4350|withheld_with_rounds=2589|bytes=84985199|bytes_of_blocks_withheld_with_rounds=63449611|bytes_of_repeated_lines=112044|withheld_in_one_round=919|blocks_cut_by_lines=919
    reach|least=24|said paragraph|blocks=5688|withheld_with_rounds=0|bytes=6919680|bytes_of_blocks_withheld_with_rounds=0|bytes_of_repeated_lines=0|withheld_in_one_round=0|blocks_cut_by_lines=0

`withheld_in_one_round` is the head's form (`withhold_repeats`, one round: a block that holds one repeated line is
withheld whole). `withheld_with_rounds` is the first form of commit `a5795770c3`, in which the lines of a withheld
block are searched for in the next round. `bytes_of_repeated_lines` and `blocks_cut_by_lines` are the form by lines
(`TransientAnswers::cut_repeats`): the bytes of the lines that it cuts, counted outside it, and the blocks that the
daemon's own function cut.

| later block | blocks | by blocks, one round (head) | by blocks, with rounds | by lines: blocks touched | by lines: bytes cut |
|---|---|---|---|---|---|
| printed file of the listed file's kind | 4,350 | 919 (21.1 of 100) | 2,589 (59.5 of 100), 74.7 of 100 of their bytes | 919 | 112,044 of 84,985,199 (13 of 10,000) |
| printed file of another kind | 1,338 | 10 (0.7 of 100) | 246 (18.4 of 100), 19.1 of 100 of their bytes | 10 | 525 of 26,393,929 |
| paragraph that the model says | 5,688 | 0 | 0 | 0 | 0 |

The same by the least length of a line (printed files of the listed file's kind; all rows are in `reach.txt`):

| least length | by blocks, one round | by blocks, with rounds | by lines: bytes cut | said paragraphs withheld with rounds |
|---|---|---|---|---|
| 12 bytes | 1,914 (44.0 of 100) | 3,952 (90.9 of 100) | 458,689 (54 of 10,000) | 70 of 5,688 |
| 16 bytes | 1,396 (32.1 of 100) | 3,494 (80.3 of 100) | 221,685 (26 of 10,000) | 12 of 5,688 |
| 24 bytes | 919 (21.1 of 100) | 2,589 (59.5 of 100) | 112,044 (13 of 10,000) | 0 |
| 32 bytes | 652 (15.0 of 100) | 1,964 (45.1 of 100) | 80,202 (9 of 10,000) | 0 |
| 48 bytes | 199 (4.6 of 100) | 489 (11.2 of 100) | 20,418 (2 of 10,000) | 0 |

What two files share by chance is an import or a derive. The lines of 24 bytes or more that stand in the most files
of the corpus, by count of files: `import { tmpdir } from "node:os";` 23, `#[derive(Debug, Clone, PartialEq, Eq)]`
22, `import { describe, expect, it } from "bun:test";` 20, `import { join } from "node:path";` 20,
`use std::path::{Path, PathBuf};` 19, `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` 17,
`use serde_json::{Value, json};` 17.

**What it shows.** (1) Rounds are ruled out: a withheld block that hands its own lines on takes 60 of 100 later
files of the listed file's kind, and 246 files of another kind, of which 10 share a line with the listed file
itself. (2) By blocks in one round, the rule is cheap where the listed result is no source file, and dear where it is:
with `read` or a like tool on the person's list, 21 of 100 later files of the same kind are withheld whole, for 122
bytes a file that they share with the listed one. No paragraph that the model said was withheld at 24 bytes. (3) By
lines the same rule takes 13 of 10,000 bytes, and what it takes by chance is a line that the listed result holds
too, so by the statement's own word it is no loss. (4) Below 24 bytes prose begins to be hit (70 of 5,688
paragraphs at 12 bytes with rounds), and a secret of fewer than 24 bytes on a line of its own is missed at 24: the
least length trades the one for the other.

**What it costs a pass.** `the_time_of_the_rule_is_measured`, the same binary, seven runs a window, three runs of
the binary; microseconds, the median of seven as each of the three runs gave it (`time.debug.txt`). The window is
the first files of the 2,130-file list: the listed result up to its size, and each file behind it printed by a tool
that is not listed. Beside it stands the projection of the same window (`MessageProjection::project`), which each
pass makes once.

| listed result | text behind it | blocks behind it | by blocks, one round (head) | cut by lines | by blocks, with rounds | projection |
|---|---|---|---|---|---|---|
| 4,000 B | 306,511 B | 11 | 1,294 / 1,284 / 1,280 | 1,290 / 1,301 / 1,297 | 1,273 / 1,271 / 1,288 | 2,817 / 2,835 / 2,820 |
| 4,000 B | 2,032,787 B | 72 | 7,026 / 7,001 / 7,033 | 7,058 / 7,055 / 7,073 | 7,005 / 7,076 / 7,101 | 5,395 / 5,457 / 5,404 |
| 64,000 B | 2,000,836 B | 70 | 15,840 / 15,927 / 15,850 | 16,005 / 15,933 / 15,852 | 15,889 / 15,927 / 15,897 | 5,115 / 5,174 / 5,144 |
| 1,000,000 B | 2,031,714 B | 68 | 82,736 / 81,627 / 81,996 | 105,279 / 111,796 / 111,587 | 735,239 / 684,044 / 695,996 | 10,630 / 10,606 / 10,593 |
| 1,000,000 B | 8,021,436 B | 259 | 86,430 / 86,026 / 86,340 | 169,219 / 167,893 / 179,230 | 2,176,559 / 2,171,209 / 2,188,179 | 22,788 / 22,903 / 22,785 |

The same build against itself: the three runs of the head's form part by 1.4 of 100 or less in each of its five
cells, and the projection by 1.2 of 100 or less; the cut by lines parts by 6 and 7 of 100 in its two cells of a
listed megabyte, and the form with rounds by 7 of 100 in one. Read against that: the head's rule costs 3.5 to 4.2
microseconds for each 1,000 bytes behind a small listed result (half the projection at 300 KB, 1.3 times it at 2
MB), 16 ms behind a listed result of 64 KB (three times the projection), and 82 to 86 ms behind a listed megabyte
(eight and four times). The cost follows the lines of the listed result, since each pass builds the search for
them anew; the form with rounds builds it again in each round (0.7 and 2.2 s).

**Limits.** A debug build of the daemon's crate, in which `aho-corasick` and `sha2` are built at the workspace's
optimization level 3 and the walk over the blocks is not; no release build was measured, and no whole pass, so the
table says how the rule stands to one stage of a pass and not what share of a pass it is. Windows of megabytes and
a listed megabyte are the far end: a harness cuts a tool's result long before. The corpus is one repository's code
and one document's prose; a person's own repository shares other lines. The reach counts lines shared by chance; it
does not count what a repeat on purpose looks like after a model has reworded it, which `repeat.txt` holds case by
case (`OUTSIDE-explore-repeat-prototype.md`).

**What I would change.** Nothing on the default branch by this finding alone. For a ticket on the repeat: state
the least length as a choice with this table beside it; where the cut by lines is built at each reader, its price
is the third column of bytes; and keep the search for a session between its passes while the listed results of its
window are the same, which takes the build out of every pass but the first (not built here).
