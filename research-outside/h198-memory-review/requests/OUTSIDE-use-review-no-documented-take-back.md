OUTSIDE use: no document names how to take a review's change back or how to keep one rule out of review; stating the rule again works and leaves three rows

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0 and OpenCode 1.19.6, scripted model behind my proxy; the runs of `OUTSIDE-use-review-command-shows-nothing.md` (`~/research/outside/runs/07-pi-takeback.txt`, `11-oc-takeback.txt`, `18-memory-mode-takeback.txt`).

**The change to take back.** The session review read "I pushed the hotfix directly to main this once because the pipeline was down." as making "Never push directly to the main branch." moot, and the rule left the block in both projects (Pi 14:03:53 UTC, OpenCode 14:13:26).

**What the documents give.** The operations document: "What a pass writes keeps the change undoable and visible on explicit search", the one place with the word; no step follows. Counts of "take back", "revert", "reinstate", "exempt" and "out of review" in it: 0 each. The README's "To take that back" is about `explicit_reject`. `/eidnara-memory-mark help` lists five marks (`mark_stale`, `mark_disputed`, `explicit_reject`, `contradict`, `quarantine`), each of which takes a memory further out; `eidnara review --help`: "Nothing here changes canonical memory".

**What I tried.**

| Harness | Act | Typed | Outcome |
|---|---|---|---|
| OpenCode | reject the row of the cited words, so that the rule comes back | `/eidnara-memory-mark explicit_reject mem_8ec7ee...`, then the same with `--yes` | "Disposition active -> rejected"; the rule stays `not in block, no longer applies`; the row that says why is now hidden from every list. Dead end. |
| OpenCode | state the rule again, in the same session | the sentence, 14:16:10 | a new row `mem_ff65ef...`, `block`. The passes of 14:26:31 and 14:39:34 named the rule moot again by the same earlier message and wrote nothing (`ungrounded=2`): the take-back stands. |
| Pi | state the rule again, in the next session | the sentence, 14:06:41 | a new row `mem_834130...`, `block`. The pass over that session at 14:15:27: `findings=0`. Stands. |
| Pi, `review: memory` | state a disputed rule again | "Print every timestamp in UTC.", 14:45:01 | a new row, `block`; the disputed row stays `not in block`; one stage-1 request reviews the other rule against the restatement. |

So the take-back that works costs one typed sentence (one request of the harness and one of capture) and is named in no document. No later review undid it: the two later passes over the OpenCode session named the restated rule moot again and the daemon refused both as ungrounded, and in Pi the pass over the restating session found nothing. What it leaves, in Pi: three rows for one rule, `/eidnara-memory-mark list main`:

    - mem_8341300063036da01dbdc369d7a3f81c
      block: User stated: Never push directly to the main branch.
    - mem_bab712cd823d642f5adf6c4573df1e1c
      not in block: User stated: I pushed the hotfix directly to main this once because the pipeline was down.
    - mem_e936d6a9cfa6b46739f7601741fe2780
      not in block, no longer applies: User stated: Never push directly to the main branch.

The same words stand twice with opposite states and nothing says which is the later; the sentence the review cited stays stored as a statement of the user's, which the person never asked to keep.

**Keeping one rule out of review.** No document names a way, and I found none. A session review's request carries every statement the block delivers (43 of 43 in proxy seq 76), so the one way to keep a rule out of review is to take it out of the block (`mark_stale`), which is the outcome the person wanted to prevent. A project cannot be kept out either (`OUTSIDE-use-review-switch-says-nothing.md`: the project's `"enabled": false` is ignored).

**Where it stands.** `crates/daemon/src/memory_reviewer/change_detection.rs` (the superseding row with `changed_by`), `memory_capture.rs` (`record_reviewed_sentence`), the mark command in `packages/opencode-plugin/src/shared/`.

**What I would change.** A sentence in the operations document and in the list's legend: "To take a review's change back, state the rule again; the new statement is the later word and the review leaves it." Better, one mark that does it without a model: `/eidnara-memory-mark restore <id>` on a row with `changed_by`, which approves the old row again and retires the row of the cited words. And one key or mark by which a rule stays as stated whatever a review reads, shown in the list.
