OUTSIDE use: a rule's stored source names a commit that no branch holds any more, and every surface says what it said before

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h206 (use, usability), task 5 of the bet "That rule was for the other branch". Build `0cc9d3251c` of the default branch, installed by the README's steps on this host (x86_64), Pi 1.10.0, OpenCode 1.19.6, a scripted model behind my proxy, a made-up repository `tidewater` in one copy a harness, each with a bare remote of its own. Evidence: `research-outside/h206-other-branch/runs/t5-*` on `eid-outside/eid-1/outside-h206-usability`.

**The run.** On the branch `quibble-lint` (tip `cb8b1753a2563352a10bfbdce6af21401b90e8f4`, pushed to the remote) I typed `Run the linter quibble before each push.` in Pi (16:59:05 UTC) and in OpenCode (16:59:40). The kernel store then held, for the two new memories, `reachable_from|cb8b1753a2563352a10bfbdce6af21401b90e8f4|2` in `anchors` (`sqlite3 -readonly .../context/kernel/kernel.sqlite "select reachable_from_oid, count(*) from anchors group by 1"`). Then, in each copy:

```
git rebase main
git push --force origin quibble-lint
git reflog expire --expire=now --all
git gc --prune=now
git branch -a --contains cb8b1753a2563352a10bfbdce6af21401b90e8f4   ->  error: no such commit cb8b1753a2563352a10bfbdce6af21401b90e8f4
```

The branch's tip is now `24c0410`. The commit that the rule's stored anchor names stands in no branch and in no object of the repository.

**What each surface said behind that, word for word.**

- The block of a new session (Pi request 72, OpenCode request 78): `mem_769e545b47e5f20d50f3467ec8ea0e33: User stated: Run the linter quibble before each push. [2026-12-28T16:59Z]` (OpenCode: the same line under its own id, with no minute). As before the rebase.
- `/eidnara-memory-mark list quibble`: `1 of 7 memories of /data/tsw/tmp/h206.cRSP/p/tidewater-pi with "quibble".` / `- mem_769e545b47e5f20d50f3467ec8ea0e33` / `block: User stated: Run the linter quibble before each push.` As before.
- `eidnara_search` (typed `Search your memory for: linter quibble push`): `[1] [memory] score=1.00 id=mem_769e545b47e5f20d50f3467ec8ea0e33 category=PROJECT_RULES match=lexical` / `User stated: Run the linter quibble before each push.` / `{"anchor":"anchored","citation":"source_capture_off","message":"c6cd541a","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"Run the linter quibble before each push.","session":"01a2bd97-37bd-71c8-9ae2-bbd0ca6ddd04","source":"memory_capture","speaker":"user"}`. The word is still `anchored`.
- The gateway's tool mode on the same project (`eidnara-host gateway --tools '{…,"directory":".../tidewater-pi","existing_project":true}'`): `memory_find` answered `{"results":[{"key":"mem_769e545b47e5f20d50f3467ec8ea0e33","revision":1,"source":"memory"}],"sources":[{"freshness":"current","outcome":"complete","source":"memory"}]}`, and `memory_read` of that key `{"content":{"category":"PROJECT_RULES","rationale":"Run the linter quibble before each push.","summary":"User stated: Run the linter quibble before each push."},"outcome":"content","provenance":{"lineage":"memory_capture","scope":"workspace","source_kind":"assistant"},"revision":1}`. Freshness `current`, no label, and a provenance that names no commit (and reads `assistant` for a sentence the user typed).
- The store: the `anchors` row still names `cb8b1753…` (`runs/anchors-after-t8.txt`).

So of five surfaces, zero say that the memory's recorded source is gone, zero show the commit, and one (the search tool) tells the agent `"anchor":"anchored"` about a commit that exists nowhere.

**Where it stands in the code.** `anchor_spec` (`crates/daemon/src/memory_capture/cite.rs`) writes `AnchorValue::ReachableFrom { oid }` from `observe_head` (`crates/daemon/src/memory_capture/head.rs`); `AnchorReason::record` in the same file writes the word `anchored` or `head_unavailable` into the memory's rationale, and that rationale is what the search tool prints. The oid itself is printed by no surface. One more thing a reader of the anchor should know: HEAD is read when the extraction's answer is taken in (`crates/daemon/src/memory_capture/native.rs`, "One read per submission, so every plan it freezes names one HEAD"), not when the person typed. Where capture waits (no summarizer yet, a provider away, the queue's backoff) and the person has switched branches meanwhile, the anchor names the branch of the later minute. I ran it once a harness. Pi: `Number every database migration with four digits.` typed on `ledger-v2` (HEAD `a192e56`) at 17:34 UTC while my scripted provider answered capture with a sentence in place of JSON (the queue: `extraction_failed`, the footer: `Memory capture: pending`); then `git checkout main`, the provider answering again, a new session. The memory's anchor is `0a5ec00da6acd21b7092ed9f110c4727c80f9102`, the HEAD of `main` (`runs/t12-pi-anchor-names-later-head.txt`). OpenCode did the same at 17:49 UTC with `Review every migration with a second engineer before it runs.`: anchor `3fd029ea6135d8c7d4e4a71877af54315e12f98e`, the HEAD of that copy's `main` (`runs/t12-oc-anchor-names-later-head.txt`). So the stored commit is where the store happened to read, not where the person spoke, and a surface that shows it has to say so or capture has to read HEAD when the message is taken in.

**What I would change.** Either show the anchor or stop naming it. Shown: the list's row and the search result carry the short commit and, where the repository still has it, the branches that contain it (`git branch --contains` in words); where the repository no longer holds the commit, they say so (`stated at cb8b175, which this repository no longer holds`). The store needs no new field for that. Not shown: take the word `anchored` out of the search result, since an agent that reads it can take it for a check that passed. Limits: one run a harness; the gateway's answers were read once, on the Pi copy; a scripted model.
