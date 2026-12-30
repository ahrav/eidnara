OUTSIDE explore: every request names the arm's age and means, and the tokens score moves with the length of those names

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (branch `eid-outside/eid-1/outside-h318-system`, commits `c57fe9a2e` and `b39c780c0`: three calls in `runArm` that write down every request at an arm's two gateways; no pull request).

**The run.** One whole scripted comparison through the repository's driver, the scripted model of `scripted-model.ts` as upstream, a made-up workflow of six tasks (`outside/h318-what-else-changed/world.ts`), the tracked harness file of OpenCode 1.19.6 under an invented name, all four means, both ages:

```
cd /data/tsw/checkout
PATH=/opt/node/line-24/bin:$PATH bun outside/h318-what-else-changed/run.ts /data/tsw/tmp/h318.XT9z/r1
{"ended":"the run","arms":8,"ms":246939,"requests":262,"existed":true}
```

**What I saw.** The driver gives each arm a directory `<out>/arms/<place>` with `place` = `<index of the harness>-<age>-<means>` (`runArm`, `packages/e2e-tests/src/ab-eval/compare.ts`: `const place = ...`), and the harness prints its working directory into the system text of every request. Lines 100 and 101 of the system text of the first request of three arms, word for word:

```
  Working directory: /data/tsw/tmp/h318.XT9z/r1/arms/0-fresh-none/work
  Workspace root folder: /data/tsw/tmp/h318.XT9z/r1/arms/0-fresh-none/work
  Working directory: /data/tsw/tmp/h318.XT9z/r1/arms/0-fresh-eidnara_off/work
  Workspace root folder: /data/tsw/tmp/h318.XT9z/r1/arms/0-fresh-eidnara_off/work
  Working directory: /data/tsw/tmp/h318.XT9z/r1/arms/0-aged-none/work
  Workspace root folder: /data/tsw/tmp/h318.XT9z/r1/arms/0-aged-none/work
```

So the model of every arm is told, twice a request, whether its project is `fresh` or `aged` and which means it runs under (`none`, `keyed`, `eidnara`, `eidnara_off`). The row's name is the one thing a comparison must not hand to the thing it compares.

Counts from the run (`bun outside/h318-what-else-changed/table.ts <out>`, fresh cell, the agent's requests at the main gateway):

| | none | keyed | eidnara | eidnara_off |
| --- | --- | --- | --- | --- |
| system text as sent, bytes | 9813 | 9815 | 19129 | 19137 |
| system text as sent, digest | 938c179648 | db7b4b510d | ca1ae32113 | 59dc727731 |
| the same without the arm's path, the port and the date | eeaf8988b9 | eeaf8988b9 | aa65a64048 | aa65a64048 |

Without the path, `none` and `keyed` send one system text, and `eidnara` and `eidnara_off` send one. With it, four arms send four.

**The figure that moves.** The scripted model reports `tokens_in` as the request's bytes over 2.4 (`estimateTokens`, `gateway.ts`), so the path's length is in the score `tokens`. `tokens_in` of the means `none` over the six tasks, from `eval_runner compare-score` on each run:

| run directory | fresh | aged |
| --- | --- | --- |
| `.../r1`, `.../r3`, `.../r4` (three runs) | 85959 | 85954 |
| `.../p1a`, `.../p1b`, `.../p1c`, `.../p1d`, `.../p2b`, `.../p6b`, `.../p3a` (seven runs) | 85964 | 85959 |

The six task requests of the `none` arm are the same bytes in the fresh and in the aged project but for the path: `aged` is one byte shorter than `fresh`, twice a request, twelve bytes over six requests, five tokens. One more byte in `--out` (`p1a` against `r1`) adds five tokens to every arm. Ten runs gave these two rows with no spread at all, so the difference is the names and nothing else. Under a real model the same happens in the tokenizer's units: `eidnara_off` is charged for its own name in every request and `none` is not. The size is small (5 of 85,959); the point is that the cell's two ages and its four means do not receive the same bytes where their names say nothing should differ, and that the record cannot tell: the heads state one `evidence` digest a cell and `cell_agreement` compares prompts by `prompt_digest` alone.

**What I would change.** Give an arm a place that names neither its age nor its means and is equally long for every arm, and keep the readable name where no request sees it (`results/<name>` and the record's file already carry it). A prototype stands on the seat's branch, commit `7caeb4495` (`armPlace` in `compare.ts`, with a test that rejects a place holding a word of an age or a means, or one longer for one arm than for another): `place` becomes the harness's index and eight hex digits of the arm's name. Run `q1` with it, all four means and both ages: `tokens_in` of `none` 86032 in the fresh and 86032 in the aged project, of `eidnara_off` 134884 and 134884 (before: 85959 and 85954, 134848 and 134842); the other scores as before. It leaves `--out` itself in the request, which a run of record could hold to one length or state in the manifest.

Limits: one harness (OpenCode 1.19.6), the scripted model, ten runs on one host. Pi's requests were not lived by this seat. The seat h272 laid the arms' requests side by side on 29 December; I could not read its requests, so this may repeat a part of it for the tip of today, with the fourth arm and the tokens figure added.

Beside the open ticket: on the branch `eid/eid-1/2258-eval-compare` (read at `ee58ddc55`) `runArm` names the place the same way, and its bound on `--out` (`MAX_DIR_BYTES = 47`) is computed from the longest such place, `/arms/0-fresh-eidnara_off/host-data`. A place of ten bytes for every arm gives `--out` nine bytes more.
