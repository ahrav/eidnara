OUTSIDE use: a rule the review took out says "no longer applies" and not who said so, when, or by which sentence

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, Pi 1.10.0 and OpenCode 1.19.6, the run of `OUTSIDE-use-review-command-shows-nothing.md` (user file with `"memory_reviewer": { "enabled": true }` alone; scripted model behind my proxy).

**The run.** The session review of 14:03:53 UTC (Pi, project `pier`) and of 14:13:26 (OpenCode, project `quay`) each changed six of 43 delivered statements. One of the six is a change the person disagrees with: the scripted model read "I pushed the hotfix directly to main this once because the pipeline was down." as making "Never push directly to the main branch." moot, with high confidence, and the rule left the block.

**What the person is shown.** The one surface that shows a changed row at all is `/eidnara-memory-mark list` (ten pages of five in Pi; the same rows in OpenCode's dialog). Word for word, pages 8 to 10 in Pi (`~/research/outside/runs/06-pi-list-after-review.txt`):

    - mem_ddf5857591c1f5c608567c47c7437269
      not in block, replaced: User stated: Deploy to the staging cluster named brine before any release.
    - mem_860582b5ea0e77304f1b34884cbbd26b
      not in block, no longer applies: User stated: Keep the Windows installer script in step with the Linux one.
    - mem_9f6449953c4dabb0c4d3ec3ab82897f8
      not in block, ended: User stated: I am still migrating the importer to the new queue.
    - mem_bab712cd823d642f5adf6c4573df1e1c
      not in block: User stated: I pushed the hotfix directly to main this once because the pipeline was down.
    - mem_e936d6a9cfa6b46739f7601741fe2780
      not in block, no longer applies: User stated: Never push directly to the main branch.

`/eidnara-memory-mark list mem_e936d6a9cfa6b46739f7601741fe2780` prints the same one line. Of the six changed rows of each project, the list names for 0: that a review made the change (the word "review" stands nowhere in the command's output or its help), the day, the row or the sentence that made it. The legend under each page explains `block`, and `contested` on a page that holds a contested row; `replaced`, `no longer applies` and `ended` have no legend line on any of the ten pages. The four sentences the review cited now stand in the list as rows of their own, each as "User stated: ...", `not in block`; nothing ties row 46 of 47 to row 47. The person who meets "no longer applies" on a rule that does apply cannot tell a review's reading from a mark of their own or of the agent's.

**Where the cause can be read.** In the answer of the agent's own tool. I had the scripted model call `eidnara_search` for "push directly to the main branch" (one more model request of the person's own); result 2 of 10, as the tool gave it (`~/research/outside/proxy/tool-results.jsonl`):

    [2] [memory] score=1.00 id=mem_e936d6a9cfa6b46739f7601741fe2780 category=PROJECT_RULES match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)
    User stated: Never push directly to the main branch.
    {"anchor":"anchored","changed_by":{"effect":"moot","memory":"mem_bab712cd823d642f5adf6c4573df1e1c","message":"26921823","session":"01a2bcf3-f361-73d0-95b0-04d02cc6ff95"},"citation":"source_capture_off",...}
    Changed (moot) by mem_bab712cd823d642f5adf6c4573df1e1c

and the row of the cited words carries `"recorded_by":"change_detection"`. So the reason exists, as a JSON member for the model, under the names `changed_by` and `change_detection`; Pi's terminal folds that answer behind "... (36 more lines, ctrl+o to expand)". No command of the person's own prints it, and `eidnara review show` takes no memory id.

**Sentences.** The operations document, section 2: "What a pass writes keeps the change undoable and visible on explicit search". Visible on the agent's search, yes; the document names no way for the person to read it, and the README's account of `/eidnara-memory-mark list` ("each one's object id, whether it can enter the block, and how its text starts") does not name the three states.

**Where it stands.** `listedRow` in `packages/opencode-plugin/src/shared/memory-list.ts` (lines 150 to 172, shared by both plugins) has `result.changedBy` and `result.contestedBy` in hand, prints the state word alone and drops the memory, the message and the excerpt; `docs/host-wire-protocol.md` 7.9 defines the `Changed (<effect>) by <id>` line for explicit search alone.

**What I would change.** In the list, behind a changed row, one line as explicit search has it, in a person's words: `changed by the memory review on 2026-12-28: "<the cited sentence>" (mem_bab7...)`; a legend line for `replaced`, `no longer applies` and `ended` that says a review of a later message of yours set it and how to take it back; and `/eidnara-memory-mark list changed` (or a filter word) so that the person need not page ten pages to find six rows.
