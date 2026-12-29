OUTSIDE explore: two daemon lives in a row that end inside the restart's rebuild of the search leave the search blocked through every later start (all eight kill lineages; made again with two kills)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`: driver `outside-h260/drivers/roads2/search-freeze.ts`, logs `outside-h260/evidence/logs/search-freeze-{sf,sg,sh,si,sj,sm,sn}.log`, the kill runs' figures in `outside-h260/evidence/k-after.jsonl.xz` (the checker's note of S04 holds each root's search checkpoint and kernel tip) and `kills.jsonl.xz` (the search's admission before each load). Roots: `/data/tsw/tmp/h260.FVfAD5/x/{sh,si,sj}-{blocked,final}`.

**What the 445 kill roots held, and I read only in my last hour.** In each of the eight lineages with an admitted search, the search's checkpoint moved for the last time between kill 19 and kill 27 and then stood through every kill, start and clean stop that followed:

| Lineage | Kills | Checkpoint last moved at kill (attempt) | Kills behind it | Checkpoint | Kernel tip at the end | Live memories / search rows at the end |
| --- | --- | --- | --- | --- | --- | --- |
| L1 | 64 | 27 (21) | 37 | 955 | 3,987 | 736 / 493 |
| L2 | 51 | 22 (20) | 29 | 888 | 3,373 | 690 / 480 |
| L3 | 55 | 19 (15) | 36 | 625 | 3,027 | 664 / 385 |
| L4 | 55 | 23 (16) | 32 | 733 | 3,365 | 722 / 452 |
| L5 | 55 | 22 (18) | 33 | 934 | 3,535 | 768 / 442 |
| L6 | 51 | 23 (17) | 28 | 713 | 2,947 | 634 / 409 |
| L7 | 52 | 22 (17) | 30 | 694 | 3,224 | 690 / 399 |
| L8 | 55 | 23 (18) | 32 | 856 | 3,836 | 788 / 443 |

That is 257 of the 438 kills of these lineages, each with two starts. The one lifecycle record I printed while the roots stood (`L1/k039-after`) read: attempt `rebuild-search-projection-21`, cause `CatchUpHoldLost`, transition `Rebuilding`, episodes `allowance 3, consumed 3`, target commit 955, a staged seed. Before the load of each kill the helper asked `session.status`: in the 230 asked kills of the standing stretch the search read `admitted` in 165, `refused` with `no_family` in 64 (L2, L6 and L7 from kill 29 on) and `coverage_stale` in 1. None of my 56 rules named it: a checkpoint behind the tip is legal in a stopped root, and S04's note carried the two numbers.

**The mechanism, in the product's words** (`docs/search-projection.md:176-185`): "A restart ends the selected family's hold, so a family that trails the tip after a restart cannot catch up under it. [...] Each slice that stops before the family reaches the tip spends one episode, so a record whose slices keep stopping short is blocked once its allowance is spent. Its staged seed is selected, so the slice loop leaves it for the operator once its deadline passes". The allowance is 3, an undisturbed rebuild spends 2 (every completed record I read says `consumed 2`), and every start that finds the family behind the tip begins one. So one life that ends inside a rebuild leaves no spare (run `sm`: the next life completed it with `consumed 3`), and two in a row leave the search blocked (run `sn`: the third life, left alone, spent the last episode and stopped short).

**Made again** (a copy of a root with an admitted, caught-up search: 250 memories, 500 search rows; one run each; `sm` and `sn` are `sh` with one and two kills):

| Run | The short lives | The record behind them | 30 s and 60 s behind the next start |
| --- | --- | --- | --- |
| `sf` | 8 lives of 3 s, clean stop | unchanged (the embeddings lane is not ready in 3 s) | admitted, checkpoint 315 = tip 315 |
| `sg` | 10 lives, clean stop 200 ms behind the record's change | 10 rebuilds completed (attempts 3 to 12, each `consumed 2`) | admitted, 339 = 339 |
| `sm` | 1 life, SIGKILL at the record's change (5.11 s behind the start) | attempt 3, `consumed 1` | admitted, 299 = 299; the completed record reads `consumed 3`; 21 of 30 new memories found later |
| `sn` | 2 lives, SIGKILL at the record's change | attempt 3, `consumed 2` | **admitted**; "did not advance: every episode of the allowance is consumed"; `consumed 3`, a staged seed; later lag 52, 0 of 30 new memories found, `search rebuild` `not_current` |
| `sh` | 3 lives, SIGKILL at the record's change (5.03 to 5.11 s behind the start) | attempt 3, `consumed 1`, then `2`, then `3`; no staged seed | refused `no_family`; "did not advance: every episode of the allowance is consumed" |
| `si` | 3 lives, SIGKILL once the record held a staged seed (5.23 s) | attempt 3, `consumed 3`, target 298 | the same |
| `sj` | 3 lives, the first SIGKILL once the search profile named the staged seed (182 ms behind the record's change), then at the record's change | attempt 3, `consumed 3`, target 319, the staged seed selected | **admitted**; "did not advance: every episode of the allowance is consumed"; checkpoint 319 = tip 319 |

Behind the block, in `sh` and `si` alike, I stored 40 memories with one made-up word and retired 10 of them:

```
status 20 s behind the new writes: "admission":{"reason":"no_family","state":"refused"},"progress":{"blocked":"did not advance: every episode of the allowance is consumed","checkpoint":null,...,"tip":351}
retrieval.query for the new word: answer members: kind,reason,terminal; code: lane_unavailable; of the 30 live new memories the answer names 0
eidnara-host status: {"command":"status","ok":true,"state":"running","reason":"healthy",...}
eidnara-host search rebuild: exit 1 {"kind":"terminal","terminal":"not_current"}
```

and 30 s later the same. On the control `sg` the same query named 21 of the 30 live memories and 0 of the 10 retired, and `search rebuild` answered `recorded` and completed.

`sj` is the state that the kill lineages mostly read: admitted and blocked. There I stored 20 more memories before the three lives (they were in the search), and behind the block the 40 new ones, retiring 10 of each:

```
status 20 s behind the new writes: "admission":{"state":"admitted"},"progress":{"blocked":"did not advance: every episode of the allowance is consumed","checkpoint":319,"lag_commits":63,...,"tip":382}
retrieval.query for the new word: answer members: degraded,entries,kind,lanes,truncated; of the 30 live new memories the answer names 0; of the 10 retired ones it names 0
retrieval.query for the early word: kind or terminal: fused; of the 10 live early memories the answer names 10; of the 10 early ones retired behind the block it names 0
eidnara-host search rebuild: exit 1 {"kind":"terminal","terminal":"not_current"}
```

So the admitted search answers with a ranking, finds no memory stored behind the block (0 of 30, against 21 of 30 on the control), and names no retired one (0 of 10 of each kind).

**What a person or an agent is told.** `eidnara-host search status` says it truly (blocked, and why). `eidnara-host status` reads healthy. `retrieval.query` answers `lane_unavailable`, so the semantic lane is off for every session until the record's deadline, 4 hours behind its recording (a record without a staged seed is renewed then; one whose staged seed is selected "the slice loop leaves [...] for the operator once its deadline passes"), and the operator's `search rebuild` is refused. In the kill runs the daemon read `admitted` in 165 of the 230 asked kills of the standing stretch, on a family 300 to 3,000 commits behind; run `sj` is that state made again, and there the search found none of the memories stored behind the block while its status read `admitted` (with the true `blocked` line beside it) and `eidnara-host status` read healthy. Asked once more from another workspace 15 s behind a start (0 entries on both roots), the answer's own account read `degraded: true`, dense `incomplete` (`coverage_shortfall`), lexical `complete`, word for word the same on the blocked root and on the healthy control (`search-freeze-ask-{sk,sl}.log`): the answer does not tell the two apart.

**The rule** (added to the checker as S14): a rebuild that the lifecycle's record holds in work has an episode of its allowance left. One read of `search-lifecycle/intent.json`. It names `sh-blocked`, `sh-final`, `si-blocked`, `si-final`, `sj-blocked`, `sj-final`, `sn-final` and the root of the `context` restore (`rsc-after`: 3 of 3), and reads 0 on the 72 other roots I still hold; it was not read on the kill roots. It reads 0 on `sn-blocked` too (2 of 3 consumed), whose next start blocks: the rule names the spent record, not the one that is about to be.

**What I would change.** (1) A life that a stop or a kill ends inside a slice says nothing about whether the rebuild can finish; an episode cut that way should not count (or a start should find the cut and give it back), so that the allowance guards against a rebuild that fails and not against short sessions. (2) `search rebuild` should be able to take over a record whose allowance is spent; today it answers `not_current` and the README names no other command for this state. (3) `eidnara-host status` and `eidnara doctor` should carry the blocked search. (4) A start behind a clean stop should not need a rebuild at all: in `sg` each of 11 clean restarts in a row made a whole new family (attempts 3 to 13).

**Limits.** One run each, on a root of 250 memories, with kills aimed by reading the record file (5.0 to 5.3 s behind a start; how wide the window is on a larger store was not measured). Clean stops alone did not block it in 18 lives: the stop came before the lane was ready or the slice finished first; on a store whose rebuild outlasts a stop I did not run it. The kill roots were removed before I saw this, so their records are known from one printed record, the checkpoints and the helper's status reads, and what their searches answered is known from `sj` alone. The plugin's `eidnara_search` tool was not run on a blocked root; the query is the wire's `retrieval.query`. The renewal at the deadline was not waited for.
