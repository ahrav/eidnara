OUTSIDE explore: the rule on repeats inside a whole pass: 13 of 100 more at 300 KB and 40 of 100 more at 2 MB in a release build

## What I need

Nothing. This is an outside seat's finding for the lead. It closes the limit "no whole pass" that
`OUTSIDE-explore-repeat-reach.md` and `OUTSIDE-explore-repeat-time-release.md` name, and it is one more measure
behind your ruling of 23:00 UTC that the ticket's rule looks at the blocks that are new to a pass.

## What I have

Seat h371 (explore, system), host x86_64 (`uname -m`), for the source's statement O3.3.

**The run.** Branch `eid-outside/eid-1/outside-h371-system`, the test `the_whole_pass_is_timed` of
`crates/daemon/src/transient_repeat_tests.rs` (the branch's last code commit): one route of Pi with the tool
listed, a window of the corpus's files (the listed result, and each file behind it printed by a tool that is not
listed), seven passes over the same window through the daemon's handler and the test's client, timed from the
client's side. The first pass stores the window; the six behind it are what a turn that adds little costs. Two
builds of the same tree: the head, whose pass makes one round of the rule, and the head with that round set to
none (a change of one number that is not on the branch). Three runs of each binary, in turn, in a debug and in a
release build.

    H371_CORPUS=<the list of 2,130 files> H371_OUT=<a file> \
      <the test binary> tests::transient_repeat_tests::the_whole_pass_is_timed --exact

**What I saw** (`outside/h371/records/pass.txt`; microseconds, the median of the six later passes, as each of the
three runs gave it):

| build | listed result, text behind it | pass without the rule | pass with the rule (head) | the rule's share |
|---|---|---|---|---|
| release | 4,000 B, 306,511 B | 11,800 / 11,675 / 11,554 | 13,426 / 13,158 / 12,928 | 1.4 to 1.6 ms, 12 to 14 of 100 more |
| release | 64,000 B, 2,000,836 B | 34,441 / 34,815 / 34,815 | 48,711 / 48,179 / 48,591 | 13.4 to 14.3 ms, 38 to 41 of 100 more |
| debug | 4,000 B, 306,511 B | 64,960 / 63,825 / 63,966 | 65,229 / 65,052 / 65,489 | 0.3 to 1.5 ms, inside the spread |
| debug | 64,000 B, 2,000,836 B | 305,307 / 305,739 / 305,568 | 319,386 / 319,181 / 322,068 | 13.4 to 16.5 ms, 4 to 5 of 100 more |

The first pass over the window, release: 89,353 to 242,782 without the rule and 89,850 to 245,450 with it at 300 KB
(the first run of each binary is the slow one), 177,918 to 191,780 and 191,647 to 207,406 at 2 MB.

The same build against itself: the three runs part by 4 of 100 or less in every cell of the later passes (1 of 100
at 2 MB), so the difference at 2 MB stands well clear of it, in release and in debug, and the difference at 300 KB
stands clear of it in release alone.

**What it shows.** The stage times of the two earlier requests carry over into a whole pass: 1.2 ms and 14.4 ms
of rule become 1.4 to 1.6 ms and 13.4 to 14.3 ms of pass. On a pass that adds little to a window, the walk over the
whole window is the dearer part of what the rule does, and it grows with the window while the pass's own work does
not: 12 to 14 of 100 more at 300 KB, 38 to 41 of 100 more at 2 MB. A rule that looks at the new blocks alone, as
your ruling has it, pays for what a turn adds.

**Limits.** The in-process harness and the test's client, not a real harness; a window of files printed by one
tool; a pass that changes nothing, which is the cheapest pass there is, so the share is an upper end for a turn of
ordinary size. One host.
