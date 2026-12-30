OUTSIDE use: "To mark the newest version, run: …" points a mark that was aimed at the old, corrected rule at the correction itself

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer whose extractor names the old rule as replaced (as the capture's instructions ask). One run, in RPC mode, whose dialog was answered yes.

**How a person gets there by doing what the product says.** The agent tries to change a rule of the user's and is refused with: "Tell the user the two ways, in a session opened at the root of this project: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on, or run /eidnara-memory-mark mark_stale mem_d8c0a284acde9baa58a42ae0c04fabb9 to take it out." A person who wants to be sure does both, in that order. (The same holds for an id read off an older list, a note or the agent's earlier answer.)

```
> We deploy from the release branch only.            (an earlier session; stored as mem_d8c0a284acde9baa58a42ae0c04fabb9, "block")
> No: we deploy from the main branch only.           (way 1; stored as mem_26a47e164d36dbebac4a60755bc8ba7b, which replaces the first)
> /eidnara-memory-mark mark_stale mem_d8c0a284acde9baa58a42ae0c04fabb9      (way 2)
## Eidnara Memory: Not Applied

mem_d8c0a284acde9baa58a42ae0c04fabb9 is an earlier version of mem_26a47e164d36dbebac4a60755bc8ba7b; this answer is for the newest.
- mem_26a47e164d36dbebac4a60755bc8ba7b
  block: User stated: No: we deploy from the main branch only.

Nothing was written. To mark the newest version, run:
/eidnara-memory-mark mark_stale mem_26a47e164d36dbebac4a60755bc8ba7b
```

I ran the line it gives.

```
> /eidnara-memory-mark mark_stale mem_26a47e164d36dbebac4a60755bc8ba7b
## Eidnara Memory: Applied
mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. …
Disposition active -> stale, by mark_stale on mem_26a47e164d36dbebac4a60755bc8ba7b
To have it back, state the rule again. A rule stored again has a new id.
Receipt #42.

> /eidnara-memory-mark list deploy
1 of 3 memories of …/w/c12/repo with "deploy".
- mem_26a47e164d36dbebac4a60755bc8ba7b
  stale, not in block: User stated: No: we deploy from the main branch only.
```

**Where that leaves the person.** The rule they meant to remove was out already (a replaced rule is in no block). The rule they had just stated is out as well and carries the label that it no longer holds. The next session's `<project-memory>` block, read from the scripted provider's log, holds 2 rules and no rule about the deploy branch:

```
mem_c6656e6e7dc4cd1b1cc4b0325439ed02: User stated: The billing service owns payouts, and never refunds.
mem_d5e7b73c5473255abf88b09679b57ded: User stated: We indent with tabs.
```

and the agent's search for "Which branch do we deploy from?" answers with the correction as "[2] [memory] … id=mem_26a47e164d36dbebac4a60755bc8ba7b … trust=[stale] (marked stale: it no longer holds)". No sentence on the way said that the "newest version" is the correction, that the old rule needed no mark, or that the mark would take the correction out. The way back that the product names does work (stating the rule again stores it under a new id, table row 4), once the person notices.

"An earlier version" covers two cases that the answer words alike: a memory that the agent revised (the newest says the same thing better, and marking it is what the person wants; table row 15) and a rule that the user's own correction replaced (the newest says the opposite). `show` and `list <old id>` give the same first line for both.

**Where.** `packages/opencode-plugin/src/shared/memory-list.ts` near line 350 ("Nothing was written. To mark the newest version, run:") and the line "… is an earlier version of …; this answer is for the newest."; the tool's refusal in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts` near line 414, which offers the two ways with "or".

**What I would change.** The sentence that would have been true, where the newest version is a user's statement that replaced the named one: "mem_d8c0… was replaced by your later statement mem_26a4…, shown above, and is given to no session any more: it needs no mark. Nothing was written. To take the later statement out as well, run: /eidnara-memory-mark mark_stale mem_26a4…". And in the tool's refusal: "…: state the new rule in a message as a plain sentence, which normally replaces it while memory capture is on; or, where no new rule takes its place, run /eidnara-memory-mark mark_stale <id>. One of the two is enough."

Records: `~/research/outside/out/c12-11-deploy.txt`, `c12-12-replace.txt`, `c12-13-newest-stale.txt`, `c12-14-ask.txt`, and the peer's log of the cell under `peer-logs/`.
