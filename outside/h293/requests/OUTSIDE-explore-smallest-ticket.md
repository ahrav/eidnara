OUTSIDE explore: the smallest ticket for the edit without the summary, what a person gains on the day, and what argues against it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system), the close of the bet "the edit without the summary", for the source's statement O5.2. The figures are those of `OUTSIDE-explore-table-requests-1`, `-2`, `OUTSIDE-explore-cache-cost-of-a-drop`, `OUTSIDE-explore-table-ways-wrong` and `OUTSIDE-explore-engine-takes-kept-outputs`; the code is the prototype on `eid-outside/eid-1/outside-h293-system`.

**The smallest ticket, in lines of code.** One user-tier key, `compaction.edits`, false where it is not set: where it is true, `eidnara_reduce` is offered and the fold engine serves the session's marks and drops also where Eidnara makes no summary; no summary is made there, and the harness's own compaction stays on. That is the prototype's first commit, `e620f5029`, by `git diff --numstat`:

| File | + | − | What |
| --- | --- | --- | --- |
| `crates/daemon/src/config.rs` | 18 | 2 | the field, the key `ConfigKey::CompactionEdits` with its pointer and its two classes (not privileged, user tier alone), the merge, and `eidnara_folds()`: admitted and (a summarizer with `compaction.enabled`, or the key) |
| `packages/opencode-plugin/src/config/agent-disable.ts` | 10 | 1 | `isReduceOffered(config)` beside `isCompactionEnabled` |
| `packages/opencode-plugin/src/config/schema/eidnara.ts` | 9 | 1 | the key in the schema |
| `packages/opencode-plugin/src/config/project-security.ts` | 6 | 0 | a project's file cannot set it |
| `packages/opencode-plugin/src/plugin/tool-registry.ts` | 2 | 2 | OpenCode registers the tool by the offer |
| `packages/opencode-plugin/src/hooks/context/hook.ts` | 4 | 1 | the offer goes to the guidance and to the pass |
| `packages/opencode-plugin/src/hooks/context/opencode-transform-adapter.ts` | 5 | 5 | `tool_present` by the offer |
| `packages/pi-plugin/src/index.ts` | 7 | 4 | Pi registers the tool, sends `tool_present` and strips echoed tags by the offer |
| `assets/eidnara.schema.json` (generated) | 7 | 1 | |
| 9 files | 68 | 17 | no test and no document in the prototype |

Of the 61 lines added to the 8 source files, 48 are code and 13 are comments; the count is `git diff --numstat`, since I found no script of the repository that counts production lines. The second commit's 6 lines are 2 of code.

What the repository's own checks said of it on this host: `tsc` of both plugin packages passes, their lint exits 0, `scripts/forbid-comment-markers.sh` exits 0, `cargo fmt --check` exits 0. The tests name what the ticket still has to touch: the daemon's tests did not compile until two lines of test code knew the key (a test's `DaemonConfig` literal in `lib.rs`, the match of `who_is_asked_tests.rs`); then `cargo test -p daemon --lib -- config:: who_is_asked fold_authority` passes 271 of 273 (`hostile_project_tier_cannot_change_privileged_values_and_warns_per_key`: "hostile fixture must set CompactionEdits"; `every_consumed_pointer_is_a_classified_config_key`: 38 against 37), `bun test` of `packages/opencode-plugin` passes 6,960 of 6,966 with 2 skipped (4 expectations of the default configuration, each `+ "edits": false`), of `packages/pi-plugin` 1,588 of 1,591 (3 of the same kind), and `cargo test -p context-core -p cache-stability` passes whole. So: about 70 lines of production code in 9 files, about ten expectations, and its own tests (the key's tier, the three sessions offer the tool, a session with the key and no model fires no summarizer). Without the key the build changes nothing in a session that Eidnara does not fold: the day with the fold off on the build of the first two commits sends 4,348,665 tokens in Pi, the tip's figure to the token, and 4,907,852 against 4,906,197 in OpenCode, with no tag and no tool in any request (cells `pi-B-offc-N`, `oc-B-offc-N`). Not in the prototype and owed by a ticket: a word of its own in `/eidnara-status`, the doctor and setup, which today say "Eidnara does not fold" or "OpenCode's native compaction folds" of a session that the daemon reports as "Eidnara folds".

The second commit, `85370488d` (`crates/daemon/src/transform.rs` +6 −1), lets a queued drop ride a soft pass in a session that no fold has covered. It is no part of the smallest ticket: alone it makes the day dearer (below). It is the cure of the finding `OUTSIDE-explore-fold-on-drops-nothing-without-a-pause`, and there it needs a batch rule with it. With it `cargo test -p daemon --lib -- transform::` passes 479 of 480; the one that fails, `channel1_hygiene_ratio_nudge_replays_and_suppresses_refire`, expects a `<system-reminder>` at a pass that now serves the drops instead.

The third commit, `a4084fb32` (+19 −3 production lines in `config.rs`, `lib.rs` and `transform.rs` of the daemon, 2 lines of test code), belongs to the ticket if the edit is to be the agent's alone. With commit 1 by itself the fold engine also selects on its own account, and it took 13 or 14 outputs that a half-drop agent had kept, and 10 to 27 from an agent that asked for nothing, with no summary by anyone (`OUTSIDE-explore-engine-takes-kept-outputs`). The third commit hands the selection no pressure, no supersession and no emergency class where Eidnara makes no summary. Commits 1 and 3 together are 87 lines added and 20 removed in 11 files; `cargo test -p daemon --lib` then passes `selection::` 38 of 38, `transform::` 479 of 480 and `config::` 230 of 232, the same three tests as before it.

**In sentences of the wire document** (`docs/host-wire-protocol.md`): two, both in section 7.10.3. One at the row of `tool_present`: the harness sets it where it registers `eidnara_reduce`, also in a session whose user's file names no summary. One beside "Under native fold authority they hold `"no_fire": "native_authority"`": a session that is served for its edits alone is under Eidnara's authority, its diagnostics hold `no_fire` with `no_models` or `compaction_off`, it gets no boundary, and its consumer leaves the harness's compaction on. The second commit would need a third, at "The rendered boundary moves only on a pass that renders": a session with no coverage takes a `SOFT` for its queued drops.

**In one sentence of the README**, behind "Setting `compaction.enabled` to `false` stops Eidnara's folding and leaves the memory layer on": "With `compaction.edits` set to `true` in your own file the agent still drops spent tool output with `eidnara_reduce` where Eidnara makes no summary, and the harness's own compaction stays the one that summarizes; a drop is served behind a pause longer than `cache_ttl`." And one row in the settings table.

**What a person gains on that day, in tokens** (25 turns, 46 tool outputs of 6,560 tokens; against the same day with the fold off and no edit; two runs of each cell of the matrix, which differ by at most 80 tokens of 3 to 5 million; one run of the cells with other settings):

| Day | Build and setting | Pi: tokens sent | Pi: priced with an ideal cache | OpenCode: tokens sent | OpenCode: priced |
| --- | --- | --- | --- | --- | --- |
| four pauses longer than the cache's lifetime | the ticket (commit 1) | −408,480 (−9.4 %) | −10.6 % | −543,791 (−11.1 %) | −16.7 % |
| the same | commits 1 and 3 (the agent's drops alone) | −415,400 (−9.6 %) | −10.7 % | −559,674 (−11.4 %) | −17.0 % |
| the same | the ticket with `protected_tags` 5 (commits 1 and 3: the same to the token in Pi, 35 tokens apart in OpenCode) | −1,828,676 (−42.1 %) | −37.1 % | −1,966,389 (−40.1 %) | −39.5 % |
| the same, an agent that drops one output of two and keeps the other | commits 1 and 3 | +681,181 (+15.7 %) | +19.4 % | −296,839 (−6.0 %) | −11.8 % |
| no pause | the ticket (commit 1) | +38,661 (+0.9 %) | +0.7 % | −212,451 (−4.3 %) | −2.0 % |
| no pause | commits 1 and 2 | −735,842 (−16.9 %) | +29.3 % | −1,015,360 (−20.7 %) | +26.5 % |
| no pause | commits 1 and 2 with `protected_tags` 5 | −1,442,875 (−33.2 %) | −10.7 % | −1,703,018 (−34.7 %) | −15.9 % |
| either day, an agent whose every step is reasoning and tool calls alone | the ticket, or commits 1 and 2 | +18,600 to +43,724 (+0.4 to +1.0 %) | +0.9 to +6.4 % | −207,113 to −212,526 (−4.2 to −4.3 %, the harness's compaction a turn earlier) | +18.6 to +32.9 % |

The day of 25 turns flatters the default of 20 protected tags: the day without the edit runs most of its length toward its first compaction. The same day at 60 turns (58 steps, 116 outputs; a pause ahead of every fifth turn in the day with pauses; four compactions of Pi's and five of OpenCode's in the day without the edit; cells `<pi|oc>-…-60`, table `out/pi-long.md`, `out/oc-long.md` on the branch):

| Day of 60 turns | Build and setting | Pi: tokens sent | Pi: priced | OpenCode: tokens sent | OpenCode: priced |
| --- | --- | --- | --- | --- | --- |
| eleven pauses | the ticket (commit 1) | −268,638 (−2.4 %) | −13.4 % | +108,598 (+0.9 %) | −12.5 % |
| eleven pauses | commits 1 and 3 | −252,585 (−2.3 %) | −13.3 % | −27,419 (−0.2 %) | −13.4 % |
| eleven pauses | the ticket with `protected_tags` 5 | −4,566,225 (−41.4 %) | −42.3 % | −4,277,450 (−36.5 %) | −40.0 % |
| no pause | commits 1 and 2 | −1,483,349 (−13.5 %) | +45.9 % | −1,781,277 (−15.2 %) | +51.8 % |
| no pause | commits 1 and 2 with `protected_tags` 5 | −3,721,706 (−33.7 %) | −10.5 % | −3,937,558 (−33.6 %) | −13.7 % |

So at the default the ticket sends about as many tokens as the harness's compaction does over a long day, and is some 13 percent cheaper only because its requests are smaller when the cache is cold; what it then gives is the history itself, which stays in the request where the compaction leaves a summary. The saving in tokens comes with a small protected tail.

In the days with pauses the person also loses nothing to a summary: the harness's own compaction does not run (largest request 125,487 tokens in Pi against 178,293, 133,680 in OpenCode against 180,899), where the day without the edit replaces what stands before it by the harness's summary once in Pi (turn 15; two calls, 14.8k tokens) and twice in OpenCode (turns 13 and 25; two calls, 29.0k tokens). In the day with no pause the ticket alone gains nothing: 22 calls are answered `Queued: drop …` and no output leaves; OpenCode's smaller sum there is its compaction falling one turn earlier.

**What argues against it.**
1. Without a pause the ticket does nothing, and the tool says otherwise (22 answers, 0 outputs). The cure, commit 2, costs more than it saves at the default of 20 protected tags, because each batch rewrites the cache from the oldest block: +29 percent priced in Pi, +26.5 in OpenCode, also at a threshold of 85 percent (+22 and +19). It pays only with a smaller protected tail.
2. The harness already has an answer at the window's end, its own compaction; the edit's whole room is between 65 percent of the usable window and that end, and what it saves there is a summary of the early turns, not correctness.
3. The key brings more than the drop. The fold engine then owns a session of which the user's file says that Eidnara does not manage its window: a tag ahead of every text and tool result of every request and the status of a folded session (both seen in every cell with the key), and the engine's own selection: its age batch at a cold pass and its emergency eviction from 85 percent on take outputs that the agent did not name, and nobody summarizes them (`crates/daemon/src/selection.rs:720`, `:823`; seen in the half-drop and no-ask days, not in the matrix, where the agent names every output). The third commit takes that out; the tags and the status stay. The README's sentence for `compaction.enabled` false ("tagging, markers, pruning, folding, drops, strips, … nudges … stop") would no longer hold with the key on. A drop in the additive pass alone would be the cleaner shape and is the larger change: that pass mints no tag and refuses a frozen set with a `red:` unit today (`transform.rs:4101`).
4. With a model that reasons the edit alone drops nothing. The output of a step of reasoning and tool calls alone "stays until a summary covers it" (README, lines 155 to 157), and here no summary comes. Run with a scripted agent whose every step is of that kind: 0 of 46 outputs left in either harness, with and without pauses, on commit 1 and on commits 1 and 2; the day is 0.4 percent more tokens and 6.4 percent dearer in Pi, and 33 percent dearer in OpenCode, where the tags alone cost that (`OUTSIDE-explore-opencode-late-tag-writes-output-twice`). And the summary is no cheap answer there either: the fold on is 2.3 to 3.0 times the priced tokens of the day in which the harness compacts (`OUTSIDE-explore-fold-on-reasoning-a-summary-a-turn`).
5. A wrong drop costs a repeated tool run and the call goes with its result, so the model no longer sees which command it had run (2 repeats in the day against 1).
6. The odd edges of `OUTSIDE-explore-table-ways-wrong`: rows that stay in the queue for good behind the harness's compaction and show as pending, a drop that outlives the undo of its call, a fork that brings the dropped outputs back for two turns, and another plugin behind Eidnara's that undoes the edit while the status says that it stands.
7. One switch may stay for now, as the lead ruled: of the four capabilities the edit is the one whose gain depends most on how the person works. For a person who takes breaks it is 0 to 11 percent of the day's tokens at the default and 36 to 42 percent with a small protected tail; for an agent that runs without a break it is nothing or a loss until the batch rule is settled; for a model that reasons it is nothing.

8. An agent that frees only half of what it read saves no tokens against a harness that compacts: its drops put off the harness's compaction, and the turns between run large (Pi +15.7 percent sent on the half-drop day with commits 1 and 3). What the edit gives there is the kept output, in the request until the harness compacts.

**My reading.** The source's clause can be met by commits 1 and 3 for about 90 lines, and the figures say to ship it only together with a decision on when a batch is served: at the cache's idle lifetime as today (the ticket alone), and under pressure only in large batches (the second commit with a low mark), which is also what the session with the fold on needs before its first summary.
