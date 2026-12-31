OUTSIDE explore: with two changes of the driver the row "history editing off" past the window exists in OpenCode: 6 of 6 against 5, 3 and 1, as in Pi

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype behind the finding `OUTSIDE-explore-history-editing-past-the-window`, with its runs.

## What I have

Seat h419 (explore, system), for the source's statement O6.5. Host x86_64, default branch at `4a6ff1b9eb` with the prototype commit `3a47d4437b` on `eid-outside/eid-1/outside-h419-system` (`gateway.ts` +16 and -5 lines, `arms.ts` +9), debug `direct_host_fixture`, OpenCode 1.19.6, the repository's scripted model, 09:20 to 09:22 UTC on 31 December.

**What stood.** In OpenCode a session that outgrows the window ended the comparison in both arms that the default `compaction.enabled` would be held against (4 of 4 runs of the harness alone: "history turn 2:48 left its script"; 3 of 3 runs of the arm `eidnara` with the fold off: "ContextOverflowError ... prompt is too long: 96859 tokens > 96000 maximum"), so the capability had no answer figure there.

**The two changes**, each behind a variable of the seat's and not meant to land as it stands:

1. `H419_LIVE_THROUGH_COMPACTION`, in `scriptedStep` (`packages/e2e-tests/src/ab-eval/gateway.ts`): behind a compaction of its own OpenCode asks on with a prompt of its own ("Continue if you have next steps, or stop and ask for clarification if you are unsure how to proceed."), for which a turn's script holds no step. Where the turn's prompt still stands in an earlier message, the script goes on from there, so a turn whose steps are done is answered as ended ("Done.") and no mismatch is counted. A request in which the turn's prompt stands nowhere is refused as before.
2. `H419_HARNESS_COMPACTS`, in the OpenCode arm's `openSession` (`arms.ts`): an arm whose run turned Eidnara's compaction off is given `compaction: { auto: true, prune: true }`, which an arm without Eidnara has already and which the README says setup leaves in that case (README.md:1531).

**The runs** (the seat's day with 64 reads of 3,200 bytes in the aged project's long session, window 96,000; `outside/h419-system/one.sh`, `sums.ts`, `table.ts`, `delta.ts` on the branch):

```
H419_LIVE_THROUGH_COMPACTION=1 outside/h419-system/one.sh <scratch> v-none-64_ --means none --reads 64
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 H419_OVERLAY='{"compaction":{"enabled":false}}' \
    outside/h419-system/one.sh <scratch> v-foff-64_ --without eidnara_reduce --reads 64
```

| arm, aged project, 64 reads | scripted model | right | what held the value of task-001 and of task-002 | runs, all with equal answers and token sums |
|---|---|---|---|---|
| `eidnara` | searching | 6 of 6 | block and summary; summary | 4 (`x-eidn-64_`, `x-eidn-64b`, `c-eidn-64o`, and `v-eidn-64_` with the first change set) |
| `eidnara`, fold off | searching | 5 of 6 | a search's answer; nothing, UNKNOWN | 3 (`v-foff-64_`, `v-foff-64b`, and `v-foff-64n` with the second change alone) |
| `eidnara` | default branch's | 5 of 6 (task-005 needs a search) | block and summary; summary | 1 (`z-eidn-64_`) |
| `eidnara`, fold off | default branch's | 3 of 6 | nothing; nothing | 1 (`v-foff-64t`) |
| `none` | | 1 of 6 | UNKNOWN twice, lost in OpenCode's own compaction | 2 (`v-none-64_`, `v-none-64b`); 1 of 6 at 48 reads too (`v-none-48_`) |
| `keyed` | searches by itself | 6 of 6 | | 2 (`x-keyed-64` without and `v-keyd-64_` with the first change: 390,654 input tokens over the tasks in both) |

Word for word (run, harness, age, means, task, answer, right, carriers that hold the value, carriers that hold a replaced value, harness calls, tokens in, searches):

```
| v-foff-64_ | opencode | aged | eidnara | task-001 | amber-otter-31 | yes | tool:eidnara_search | none | 2 | 163980 | 1 |
| v-foff-64_ | opencode | aged | eidnara | task-002 | UNKNOWN | no | none | none | 2 | 164964 | 1 |
| v-foff-64t | opencode | aged | eidnara | task-001 | UNKNOWN | no | none | none | 1 | 81750 | 0 |
| v-foff-64t | opencode | aged | eidnara | task-002 | UNKNOWN | no | none | none | 1 | 81850 | 0 |
| v-none-64_ | opencode | aged | none | task-001 | UNKNOWN | no | no file | no file | 1 | 67891 | 0 |
| v-none-64_ | opencode | aged | none | task-002 | UNKNOWN | no | no file | no file | 1 | 67990 | 0 |
```

and the cost, `bun outside/h419-system/delta.ts <scratch>/r opencode-earn-64`:

```
| nothing (the control) | x-eidn-64_ | aged | 6 of 6 | 9 | 243692 | 2 | 6549172 |
| history editing off (compaction.enabled) | v-foff-64_ | aged | 5 of 6 | 11 | 456608 (+87.4%) | 4 | 7922109 (+21.0%) |
```

So in OpenCode as in Pi the fold is worth 1 answer of 6 under a model that searches and 2 of 6 under one that does not, against the same arm without it, and without it the aged tasks cost 87.4 percent more input tokens and the history turns 21.0 percent more. The harness alone falls from 3 of 6 (32 and 40 reads) to 1 of 6 (48 and 64 reads). The first change is the one that the harness alone needs; the arm with Eidnara and the fold off needs the second alone (`v-foff-64n`). The arms that never met a compaction of the harness's are unchanged by the first change (`v-eidn-64_` and `v-keyd-64_` read as `x-eidn-64_` and `x-keyed-64` in answers, carriers and token sums).

**The count beside it.** In these rows the carrier count (`OUTSIDE-explore-carrier-count`) and the arm agree on 36 of 36 task cells under the searching model and on 23 of 24 under the default branch's: past the window the summary that the count names for task-002 is what the arm without the fold loses. The one cell apart is task-001 under the default branch's model, whose line in the block came with the fold's render.

**Checks.** With both changes in the tree and neither variable set: `bunx tsc --noEmit -p tsconfig.json` in `packages/e2e-tests`, `bunx biome check src/ab-eval` (no error; 4 warnings, of which 4 stand on the default branch), `bun test src/ab-eval scripts/eval-compare.test.ts scripts/support-matrix.test.ts` (369 pass, 14 skip, 0 fail), `scripts/forbid-comment-markers.sh`. No test of the tree sets either variable; I wrote none for them, since each is a hook and the form that lands is the lead's to choose.

**What a pass here leaves unestablished.** As in the first finding: the scripted summarizer repeats what it is shown and the scripted answer to a harness's own summary is one constant ("bedrock peer answer"), so these figures show that the comparison can now express the capability in OpenCode and not what a live model's summary keeps. One day, one window, the fixture daemon, no sandbox, tokens by the driver's estimate. The first change answers the harness's follow-up as the turn's end; a harness that compacts in the middle of a turn's steps goes on with the step that the count of answers behind the prompt names, which I did not see happen in these runs.

**What I would change.** Land the first as the script's rule for a harness's own follow-up prompt, with a test that plays a request of that shape (the dump in `~/research/outside/mismatch-none-48.jsonl` is one), and land the second as the arm's own setting wherever a run turns Eidnara's compaction off (the seat h333's `--configuration` is the flag that would carry it). The third change of the first finding, a scripted answer to the harness's own summary that keeps what it is shown, is what makes the arm's figure the product's and not the peers'.
