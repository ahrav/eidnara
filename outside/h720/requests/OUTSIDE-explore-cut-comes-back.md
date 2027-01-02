OUTSIDE explore: a tool output that the agent marked comes back and stays, once the session was worked on from a branch or a terminal that does not hold it

## What I need

Nothing. This is an outside seat's finding for the lead. A run meets a sentence of the README that the build does not keep.

## What I have

Seat h720 (explore, fields), for O5.3. Tree `origin/main` at `9ce5dd13d177efcd20cb30f1bd67886ccd610225`; Pi 1.10.0 in process with the real plugin, the fixture daemon (debug), a scripted faux model; host x86_64. Rig and records on `eid-outside/eid-1/outside-h720-fields` (`packages/e2e-tests/outside-h720/`, `outside/h720/judged/cut.md`); all 39 cells in request `OUTSIDE-explore-table-pi-4`.

**The sentence** (README, "Context management", line 233 at this tree): "the agent marks spent tool output with `eidnara_reduce`. A marked output leaves the request when Eidnara next rewrites it, as behind a pause longer than the provider's cache of it lasts, or with a summary; one among the session's newest 20 tagged texts and outputs that the summary does not cover stays through that rewrite and leaves at a later one."

**The run.** From `packages/e2e-tests`: `bun outside-h720/driver.ts <out> <scratch> '^C-tree-to-the-read' 3`, then `bun outside-h720/analyse.ts <out>`. The user's file and the daemon's both hold `protected_tags: 1` and `cache_ttl: "0"` (one newest text is kept, and every request counts as one behind a pause), as the package's own test of the cut has them; the stored answers say 20,000 of 200,000 tokens, so no summary is made.

**What I saw, word for word**, cell `C-tree-to-the-read-then-return` (`jq` over `cut/cells/C-tree-to-the-read-then-return.events.jsonl`; for each request the count of tool results that hold the mark, the count of calls of `eidnara_reduce`, and how the marked output begins):

1. Turn 81, the model reads the marked file: `[0,81,"say",1,0,"toolResult: §83§ H720MARK The build "]`.
2. Turn 83, the model calls `eidnara_reduce` with `drop: "83"`; the tool answers "Queued: drop §83§. User text is not eligible for a drop."; the next request of the same turn: `[1,83,"say",0,1,null]`. Turn 85: `[2,85,"say",0,1,null]`. The output is out, as the sentence says.
3. She steps back with `/tree` to prompt 81, ahead of the read, and works two turns there: `[4,201,"say",0,0,null]`, `[5,203,"say",0,0,null]`.
4. She returns with `/tree` to answer 86 of her first branch, which holds the read, the agent's call and the tool's answer to it: `[7,301,"say",1,1,"toolResult: §83§ H720MARK The build "]`, `[8,303,"say",1,1,"toolResult: §83§ H720MARK The build "]`, and behind a new start of Pi `[10,305,"say",1,1,"toolResult: §83§ H720MARK The build "]`. The request reads "93 messages: H u? 1-81 a? t? 82-83 a? t? 84-86 301 | no summary": the output stands again under its old tag, beside the call that marked it. The daemon's `pending_drop_count` is 0 at the end of every step.

The same with a second terminal in the place of her own step back (`C-asked-second-at-the-read`, `C-applied-second-at-the-read`, `C-confirmed-second-at-the-read`: a second Pi on the session file steps back ahead of the read and works two turns; the first terminal's next three requests hold the output again, the next start among them). 14 requests in 5 cells.

Two controls. Where she goes ahead of the read and back with no prompt in between (`C-tree-to-the-read-and-back-with-no-prompt`), the output stays out in all three requests: it is a pass from the other branch that lets the cut go. Where the model asks once more behind the return (`C-tree-to-the-read-then-return-then-ask-again`), the tool answers "Queued: drop §83§. User text is not eligible for a drop." again and the output leaves again, for good: `[8,303,"say",0,2,null]`, `[11,307,"say",0,2,null]`.

**Against the sentence.** In those 14 requests the output is marked (the agent's call and the tool's answer stand in the same request), it is not the session's newest tagged text, every request is one behind a pause, and it stays through three rewrites and a new start. The agent was told "Queued" and nothing tells it or her that the cut is gone. With the shipped settings (20 newest kept, the provider's cache time) I did not run it; the sentence makes no exception for a session that was worked on from another branch.

**The other half, known since seat h332.** Where she takes the agent's request itself back (`/tree` to the prompt in which the model asked), the output stays out though her branch holds no request for its cut: "86 messages: H u? 1-81 a? 82 201 | no summary", in 15 requests of 5 cells (`C-asked-`, `C-applied-`, `C-confirmed-tree-to-the-ask`, and the two with a kill of Pi or a new start of the daemon between). A fork at the same prompt shows the output ("87 messages: H u? 1-81 a? t? 82 201 | no summary"). The branch `eid-outside/eid-1/outside-h332-fields` holds a prototype for it (`split_unrequested_drops` in `crates/daemon/src/transform.rs`), which this tree does not have; I name the cells and leave the finding with that seat.

**The other 29 cells held**: her `/compact`, Escape, a switch of the model, a second terminal at the tip, a fork, a step back to a prompt behind the request, a kill of Pi or Escape between the tool's answer and the model's next word, each ahead of the request, behind it, and one and two turns later.

**What I would change.** Both halves are one rule read in two directions: a cut is in force where the window shows the agent's request for it, and only there. The daemon has what it needs in each pass: the call of `eidnara_reduce` with its `drop`, and the tag of each output. Where a pass finds such a call whose target stands uncut, it makes the cut again (this finding); where it finds a cut whose call the window no longer shows, it leaves the output (h332's). I built neither. The prototype of request `OUTSIDE-explore-lines` does not help: under its share rule the 39 cells give the tip's verdicts cell for cell, and under its eager rule the 10 cells close and 5 others open.
