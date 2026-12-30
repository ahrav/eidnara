OUTSIDE explore: in Pi the agent's own `eidnara_reduce` marks drop nothing and hold the fold back; at 64,000 tokens the request ran to 107 percent of what the model can use and the answer limit fell to 80 tokens

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h301 (explore, system), "the small window", default branch at `a611e993f`, host x86_64, Pi 1.10.0 and OpenCode 1.19.6 behind a scripted model; the rig and the day are in `OUTSIDE-explore-table-1`. A by-product of the table: the two halves of history editing (the model's drops with `eidnara_reduce`, and the fold) work against each other in Pi. The cause is not established; the measurement and the place where I would look stand below.

### What I saw

In the day's script the model calls `eidnara_reduce` in nine turns (12, 22, ... 92) where the tool is listed, and marks every file result but the newest five, as the tool's guidance asks ("After reading files or search results you already acted on: drop raw outputs"). The tool answers `Queued: drop §54§, §57§, ...; tags 2, 5, 8, ... already queued.`

In Pi with history editing alone (`H`) at a window of 64,000 tokens, both runs of the build alike:

| | with the nine calls (`r1`, `r2`) | the same cell, the model never calls the tool (`noreduce`) |
|---|---|---|
| summaries begun in 100 turns | 3 | 17 |
| first turn with a summary in the request | 55 | 34 |
| largest request | 59,624 tokens (93 percent of the window, 107 of the 55,808 it can use) | 36,785 (66 percent of 55,808) |
| smallest `max_tokens` of an answered request | 80 | 8,192 |
| Pi's own threshold compaction started and cancelled | 34 times | 0 |
| file results still whole in the request of turn 50 | 50 of 50 (37 of them marked) | 23 |
| the footer | `eidnara: 59.7K (107%) · on` | at most 66 percent |

So the marks dropped nothing: at turn 50 every one of the 50 file results stood whole, 37 of them queued since turns 12 to 42. And while they were queued no fold began: the request grew past the line of 65 percent (36,275 tokens) at turn 34 and went on to 59,624 tokens at turn 55, where Pi's own clamp had taken the answer limit from 8,192 down to 80 tokens, the answer was cut, and Pi's recovery from a cut answer started the compaction that the fold then served. The person's footer read 100 percent and more in nine status lines. With the four on (`all`) at 64,000 the same calls let the request reach 47,286 tokens against 37,261 without them, 11 summaries against 20, and the first cut of the person's text was made by Pi's own compaction (the plugin's log: `session_before_compact: native Pi compaction proceeds after a declined pass`). At 128,000 and 200,000 the marks dropped nothing either (50 of 50 results whole at turn 50 in `H` and `all`); the fold began in time there.

In OpenCode the same nine calls take effect: 13 of 50 file results whole at turn 50 with `H` at 64,000 and at 128,000, and the fold runs nearly as without them (at 64,000: 26 summaries begun against 23, largest request 43,008 against 37,928).

Commands, from the repository's root on the branch `eid-outside/eid-1/outside-h301-system`:

```
bun outside/h301/rig/cell.ts --harness pi --arm H --window 64000 --turns 100 --out <dir>
bun outside/h301/rig/cell.ts --harness pi --arm H --window 64000 --turns 100 --plan-skip eidnara_reduce --out <dir>
grep -c '"summary_begun":true' <dir>/plugin.log        # 3, and 17
jq -r 'select(.phase=="session" and .kind=="main") | .tokens' <dir>/requests.jsonl | sort -n | tail -1   # 59624, and 36785
grep -c '"aborted":true' <dir>/ui.jsonl                # 34, and 0
```

The records are `outside/h301/runs/r1/pi-H-w64000`, `r2/pi-H-w64000` and `noreduce/pi-H-w64000` on the branch.

### Where I would look

- `crates/daemon/src/boundary.rs`, `check_history_segment_trigger_with_index`: at L863 to L869 and L919 to L924 the trigger answers "no fire" where `projected_post_drop_percentage`, the fill the session would have once the queued drops were applied, is at or under the target. That holds the fold back for as long as marks are queued.
- The queued drops then have to be applied by something. In OpenCode they are; in Pi they were not, up to 107 percent of the usable window. The plugin's log of the Pi cell names `no_summary: trigger_false` for 209 of 212 passes and no drop.
- Pi's side of the same seam: `packages/pi-plugin/src/index.ts`, the hand-back in `session_before_compact`, which cancelled Pi's threshold compaction 34 times in this cell while no fold ran.

### What I would change

One of two, and the measurement cannot choose between them: apply the queued drops in Pi at the line at which they are due (the README's "until space is needed"), or let the trigger count a queued drop as room only where the harness is one in which drops are applied. Either way a pass above the line that neither drops nor folds should be a counted state that the status shows.

### Limits

A scripted model that marks on a fixed plan; a real model marks less regularly. One day, one build, two runs alike in every figure above. The cause was read from the code and not proved by a changed build. The session survived (100 of 100 turns answered) because Pi recovers from a cut answer; with an answer longer than this day's 142 tokens more turns would have been cut before turn 55 (the limit was under 4,096 from turn 52 on).
