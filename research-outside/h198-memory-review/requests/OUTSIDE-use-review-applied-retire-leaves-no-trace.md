OUTSIDE use: under `apply: apply` a rule the review retired is in no list and no search, and `eidnara review show` refuses it 53 seconds later

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0, scripted model behind my proxy (`~/research/outside/runs/26-apply-mode.txt`).

**The run.** User file from 15:08:17 UTC: `"memory_reviewer": { "enabled": true, "review": "memory", "apply": "apply" }`, the setting of a person who reads the table of apply modes and wants the review to finish what it finds. Before: `/eidnara-memory-mark list function` shows `mem_057ff5b90bb25233a0af557b97b07784`, `block: User stated: Keep each function under sixty lines.` At 15:08:56 I type in Pi "Keep each function under forty lines from now on." The daemon's log:

    2026-12-28T15:09:16Z daemon: memory_reviewer stage 1 job=c2fe015c3114d22b ... decision=flagged changes=yes relation=replaces ...
    2026-12-28T15:09:17Z daemon: memory_reviewer applied a proposal: job=c2fe015c3114d22b retired

**What every surface says, from 15:10:08.**

    /eidnara-memory-mark list function
      1 of 52 memories of /data/tsw/tmp/h198.8jxA/p/pier with "function".
      - mem_d38c3a3657e2112bd1981104ba5d83d4
        block: User stated: Keep each function under forty lines from now on.

    /eidnara-memory-mark list mem_057ff5b90bb25233a0af557b97b07784
      No memory of /data/tsw/tmp/h198.8jxA/p/pier has "mem_057ff5b90bb25233a0af557b97b07784". A rejected memory is not listed, and one that a correction replaced can be missing as well.

    $ eidnara review list          (7 rows; the one of this change:)
    c2fe015c3114d22b48a2cfb7d210ee14f7107d422f3359e7be96e9ec91d7e6b1 gen 1 complete selected
    $ eidnara review show c2fe015c3114d22b48a2cfb7d210ee14f7107d422f3359e7be96e9ec91d7e6b1
    The review hold has expired; the proposal is no longer readable.        (exit 1)

The agent's `eidnara_search` for "function under sixty lines": 3 results, none the retired rule. Lines of the daemon's log that name the retired memory's id: 0 (the log names the job).

**The count.** Surfaces on which the retired rule's words, its id, or the fact that a review retired it can still be read: 0 of 5 (memory list, list by id, `review list`, `review show`, the agent's search). The person who was not looking at the list a minute earlier cannot learn which rule went, so cannot disagree and cannot state it again; here the review was right, and with the planted wrong reading of `OUTSIDE-use-review-no-documented-take-back.md` it would have been a rule that holds.

**Sentences.** Section 4: "`review.list` and `review.read` ... are the only ways to see what the MemoryReviewer concluded", and "A proposal is readable only while ... its review hold is live". Section 2, review holds: "Under the switch the worker ends a proposal's hold when it settles the proposal: ... every proposal `apply` accepts". Put together, the mode that changes most is the one whose changes can be read for the shortest time: none. The table of apply modes says the acceptance "removes the statement from delivery and search" and does not say that nothing then shows it. The memory list's sentence offers two causes ("rejected", "a correction replaced") and not the third.

**Where it stands.** `crates/daemon/src/memory_reviewer/review_cycle.rs` (`apply_proposal`, the accepted `retire` and `settlement::release_settled_review_hold`), `wire.rs` (`review.read` behind an ended hold), `packages/opencode-plugin/src/shared/memory-list.ts` (the "No memory of ..." sentence).

**What I would change.** Keep an accepted change readable: `review show` of a settled proposal prints the action, the target's words as they stood and the cited words, with "applied on <day>", for as long as the receipt is kept (ninety days by section 6); and the memory list keeps a retired row as it keeps a replaced one (`not in block, retired by the memory review`), or the "No memory of ..." sentence names the review as a cause and the command that shows it.
