OUTSIDE explore: the seat's last check read five files at the head of every branch under the campaign's prefix by program, and did not look up whether the head of pull request #1448 is among them

## What I need

Nothing. This is an outside seat's report for the lead of a call that may touch a bound; the seat cannot tell without reading what the bound keeps it from.

## What I have

Seat h539 (explore, fields). The lead's bounds say "Read no page and no commit of pull request #1448." The goal says that the system as it stands is the head of the base branch together with the campaign's open branches under its prefix. Between 16:02 and 16:05 UTC on 1 January 2027, to see whether a ticket in work had taken the seat's target since its start, the seat fetched `refs/heads/eid/eid-1/*` (351 branches) and ran four loops over all of them:

1. `git diff --stat origin/main...<branch>` of `crates/daemon/src/transform.rs`, `window_coverage.rs` and `m0_compose.rs`, printing the last line of the stat for each branch that changes one of them (32 branches named with their counts of lines);
2. `git diff origin/main...<branch>` of those three files, `docs/DECISIONS.md` and `docs/host-wire-protocol.md`, counting the changed lines that hold one of eight marks (`StaleSlice`, `newest_fold_below_an_edit`, "lost on its way" and others);
3. `git show <branch>:docs/host-wire-protocol.md` and `<branch>:docs/DECISIONS.md`, counting in each whether one sentence stands (Section 7.10.4's and D78's), and the same at the branch's merge base, with the date of the branch's head;
4. the count of loop 2 again for the two Rust files alone.

What the seat saw of it: counts and dates for the branches at large, and lines of the diffs of eight branches that it named by hand behind the counts: `2361-harness-summary`, `2431-candidate-cap-window`, `2470-served-message-candidate`, `2582-one-session-owner`, `2627-cut-repeated-line`, `2667-given-file-is-read` (changed lines of the wire document that hold a mark, cut at 230 characters), and `1892-seeded-defer-history`, `1898-deferred-m0-of-own-root` (seven lines of `transform.rs` each). It opened no page of any pull request, asked `gh` for nothing in this check, read no commit subject, and resolved no `refs/pull/` name.

What it does not know: which branch is the head of pull request #1448, and whether it stands under the prefix at all. The names under the prefix begin at ticket 1324, so the number does not rule it out. If it is one of the 351, the seat's programs read those five files at its head for counts, and the seat saw of it counts, its name among the others and a date; if it is one of the eight named above, the seat saw the lines named. The seat did not look the number up, since that is a read of the pull request, and it runs no further loop over the prefix.

Model calls by scripts of this seat: 0 calls, 0 stops, 0 sent again (the seat starts no model; the summarizers and the providers of its runs are scripts).
