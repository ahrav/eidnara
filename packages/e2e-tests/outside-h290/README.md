# Outside seat h290: every default, and what it earned

Nothing in this directory, and no change of this branch to `src/ab-eval/`, is meant to land. The seat (explore,
system; 29 December 2026; for the source's statement O6.5) listed every setting that the product reads when a person
has changed nothing, looked for the measured figure behind each default in the documents, and lived one invented day
through the repository's comparison driver (`src/ab-eval/compare.ts`) under its scripted model: at the defaults, and
with one default turned off or halved at a time.

- `day.ts` lives the day once with one variant and scores it with `eval_runner compare-score`. The day's fresh project
  is a short morning (2 sessions, 9 turns, 4 tasks); its aged project is the day (4 sessions, 47 turns, 4 tasks):
  yesterday, the morning, a long midday that reads 32 files of 3,200 bytes each and passes the default threshold once,
  and the evening. `variants.ts` holds the variants. A variant lays its keys over the file of a person who changed
  nothing but to name the summarizer's model, in the plugin's file and in the daemon's.
- `batch.sh` runs the named variants, some at a time, each in a directory whose name has one length (a request carries
  the path of the arm's project). `sum.ts <runs root>` prints one line a run and age; with `--deltas`, each variant
  against the range of the runs of `base` of its harness and age.
- The hooks that the driver needed stand behind variables that no run of the tree's own sets: `H290_USER_CONFIG` and
  `H290_DAEMON_CONFIG` (the two files), `H290_NO_CAPTURE_WAIT` (a variant with capture off has no queue to wait for),
  `H290_TURNS`, `H290_OFFERED`, `H290_DISK` (side files of a run), `H290_LOG_LEVEL` and `H290_PAUSE_AT`/`H290_PAUSE_MS`.
- `../../../outside/h290/tables/` holds what the runs printed, and `../../../outside/h290/rig/schema-leaves.ts` lists
  the schema's keys.

To run one again, with the pinned OpenCode and Node on the path, the plugins built, and the fixture and the scorer
built in release mode from this branch:

    cd packages/e2e-tests
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of the run> bun outside-h290/day.ts <run dir> --variant threshold-half
    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of the run> bun outside-h290/day.ts <run dir> --variant base --harness pi --window 80000

What a run does not show: the scripted model answers from what a request shows it and reads no guidance, so a default
that works through the model's judgement (the guidance text, the search hint's advice, the to-do list) can cost here and
cannot earn; the gateways report no cache figure, so a default whose trade is the provider's cache (the threshold, the
cache's lifetime) shows its bytes alone; the daemon is the test fixture, whose search is the fixture's scan and not the
ranked route of an installed payload.

Later additions of the same day:

- `day.ts --day budget [--statements 150]` is a second day, for the memory block's budget: 150 one-line decisions stated
  in two sessions and eleven of them asked in a third. `--judge` has the model answer the product's sorting call (every
  statement standing), which the tree's scripted model takes for a conversation; `--searching` has the reader search
  once in a turn whose request does not show the task's value. `--pause <ms>` holds the long session of the first day
  once, behind its tenth reading.
- `table.ts <runs root> <opencode|pi> [aged|fresh]` prints one line a variant against the range of the runs of `base`.
- `tool-only-look.ts` is `scripts/run-tool-only-harness.ts` with five lines that print what the harness left where the
  script looks for the tool server's log.
- The gateway's count of what a request repeats from the one before it stands behind `H290_CACHE`
  (`src/ab-eval/gateway.ts`), and `outside/h290/tables/day3-cache.txt` holds it for each variant.
- `outside/h290/requests/` holds the seat's requests to the lead as they were filed.
- A prototype outside this directory: `src/bedrock-peer/answers.ts` knows the product's sorting call (`block_order`) and
  answers every numbered statement as standing, and `src/ab-eval/gateway.ts` counts that caller as the product's. With
  it `day.ts --day budget` needs no `--judge`.
- `day.ts --bucket` makes the long session's note a fact that a fifth task asks for in the note's own words, and
  `--hinted` has the reader search once where the request lacks the value and the message it answers carries the
  product's search hint; with `--reads 48` and the threshold halved the note has left the request, which is the case the
  hint is for. `--dump` writes the first request of each caller beside the run.
- A second prototype outside this directory: `crates/daemon/src/transform.rs` (`maybe_decide_live_user_hint`) leaves out
  a search hint for a segment whose first paraphrase the history of the request still renders whole, where the daemon's
  environment sets `EIDNARA_H290_HINT_FILTER`; the driver hands its environment to the fixture, so
  `EIDNARA_H290_HINT_FILTER=1 bun outside-h290/day.ts <run dir>` runs it. `outside/h290/tables/hint-filter-prototype-runs.tsv`
  holds its runs beside one of the same build without the variable.
