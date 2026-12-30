OUTSIDE use: the typed walk has been red on the default branch since the merge of #2308 (12:28 UTC on 30 December), which made a late statement "kept for search" and left the walk's row as it was

## What I need

Nothing. This is an outside seat's finding for the lead. It is the second half of `OUTSIDE-use-typed-walk-is-red-at-the-tip.md`.

## What I have

Seat h375 (use, usability; for the source's statement O3.2). Host x86_64. The command at each commit, from `packages/e2e-tests` with `TMPDIR` a directory of the seat's own, behind the builds that the script's header names: `bun scripts/typed-walk.ts`. A binary search over the 82 first-parent commits between the merge that brought the walk (#2301, `9841738572`) and the merge of #2520 (`59ad26f513`), one whole run a commit, 22:35 to 23:07 UTC on 30 December; `~/research/outside/bisect-walk.sh`, `logs/bisect-walk.log`, and one log a commit, `logs/walk-at-<commit>.log`.

**The search, as it printed.**

    22:40:05 9841738572 (the walk's own merge) good
    22:44:24 ec3d93829f Merge pull request #2386 from ahrav/eid/eid-1/2166-capture-work-result good
    22:48:42 125e869e1d Merge pull request #2456 from ahrav/eid/eid-1/2177-refused-session-is-told-once bad
    22:52:57 2c0cc8b158 Merge pull request #2410 from ahrav/eid/eid-1/2284-session-delete-search-rows good
    22:56:58 774783badd Merge pull request #2308 from ahrav/eid/eid-1/2262-late-statement-kept-for-search bad
    23:00:59 d16cd91564 Merge pull request #2439 from ahrav/eid/eid-1/2172-readme-session-list-notes good
    23:03:37 44f0be2258 Merge pull request #2446 from ahrav/eid/eid-1/2191-erase-names-directory good
    23:05:50 37c95f5311 Merge pull request #2447 from ahrav/eid/eid-1/2323-no-answer-says-so good
    first bad: 774783badd 2026-12-30T04:28:25-08:00 Merge pull request #2308 from ahrav/eid/eid-1/2262-late-statement-kept-for-search

"Good" is a run whose two "ends early" cells both read `known limit`, "bad" one in which either reads `expected ...; read ...`. At `37c95f5311`, the commit ahead of the merge:

    Pi first, at a checkout's root, the first session ends early: known limit, ticket #1678: a statement read late replaced the correction
    OpenCode first, at a checkout's root, the first session ends early: known limit, ticket #1678: a statement read late replaced the correction
    10 cells as expected, 4 of them known limits
    typed-walk exit=0

At `774783badd`, the merge:

    Pi first, at a checkout's root, the first session ends early: expected nothing, then the decision, and the decision by the tool mode's Read; read nothing, then the correction, and the decision and the correction by the tool mode's Read
    OpenCode first, ... (the same)
    8 cells as expected, 2 of them known limits
    typed-walk exit=1

**The counts.** 10 commits run beside the tip, 6 good and 4 bad (12 whole runs of the walk on this host with the tip's two, the two cells alike in each run of a kind); the walk's status has been 1 at every commit I ran from `774783badd` on: that merge, `125e869e1d`, `59ad26f513`, `f3f162da0e` and the tip. Between that merge and the tip stand 39 first-parent commits, the one that added the host's task to this script (#2520) among them.

**What the merge did, by its own words.** Its change touches no file of the walk (`git diff --stat 774783badd^1 774783badd`: 21 files, `packages/e2e-tests/scripts/typed-walk.ts` not among them). It gave the README this sentence:

    Where memory reads a statement of yours late and takes it as the correction of a rule that you stated after it, it replaces nothing while Eidnara still holds the record of the later rule's message: it is kept for search, and the list says that it was typed before the rule that stands.

So what the two cells show is what the change meant: the correction stands in the block, and the late statement "is kept for search". The walk's row still holds the cell to the fault of ticket 1678 ("a statement read late replaced the correction"), which no longer happens, and its goal for the third reading ("the correction" alone by the tool mode's Read) is not what the README now promises.

**What stays open for a host with tool access alone.** The README's sentence says that "the list" tells that the statement was typed before the rule that stands. The list is the harness's. Through the gateway (the tool mode here; the answers are in the first request) the late statement is the first result of the Find, with the label `inferred` and the opening "User stated:", and the rule that stands is the second, with no label; no member of either answer says which was typed first. `provenance` holds `source_kind`, `lineage` and `scope` for both, equal but for the label.

**What I would change.** (1) The row of the walk, by the chain that holds #2262 or #1678: the limit's `shows` becomes `"nothing", "the correction", "the decision and the correction"`, its clause "a statement read late is kept for search beside the correction", and its ticket the one that owns the third reading; the walk is then green and turns red at the next change. (2) For the lead to weigh: whether the walk, or its two cheapest cells, belongs in a lane, since it stood red through 39 first-parent commits and through a change of its own file. (3) For the product, the third reading: either the contract's Find says of such a record what the list says (a word a host can act on, which is a ruling), or the goal of the row is given up in words.

**Limits.** First-parent commits alone; one run a commit (the two runs at the tip were equal); a scripted model; the script's fixture daemon. I read the merge's diff summary and its README hunk, and no page of a pull request.

**Added at 23:19 UTC: the project's own record of that merge.** `docs/DECISIONS.md`, D25, as #2308 changed it (line 398 at the tip): "Where the two statements share a content word, the earlier one is kept for explicit search alone, and the list says that it was typed before the rule while that rule stands". So the third reading that the two cells show is a recorded decision, and it is the walk's row that is behind on both counts: its limit names a fault that the decision ended, and its goal ("the correction" alone by the tool mode's Read) is what the decision chose not to give. That narrows point (3) above to one question for the lead: the decision gives "the list" the word that the statement was typed first, and the contract's Find, which is the explicit search of a host with tool access alone, has no word for it beside `inferred`.
