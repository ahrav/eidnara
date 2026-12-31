# The wait behind a turn, and a run lived at a pace

Outside seat h437 (explore, fields) of the campaign eid-1. Nothing here is for a ticket, and no check of the
repository reads this directory. The runs are the seat's own: invented tasks and facts, the repository's scripted
model, no provider, no run of record. The findings and the tables stand in the seat's requests
(`OUTSIDE-explore-*`), the runs' files under `results/` here and under `~/research/outside/h437/` on the seat's host.

The question, taken from how a database benchmark reads replication lag (the read-after-write lag of YCSB++, the
t-visibility of probabilistically bounded staleness): the driver of the comparison of memory means waits behind every
turn of an arm that runs Eidnara until the product has finished the work that the turn left (`settled`, `indexed` in
`src/ab-eval/compare.ts`), and states that wait nowhere. What do stale answers, missed evidence and correctness read
where the same workflow is lived at a pace with that wait taken out?

| file | what it is |
| --- | --- |
| `lag-compare.ts` | Lives a scripted comparison through `compare()`: the invented workflow of `tests/compare-scripted.test.ts` (`--workflow invented`) or the seat's own (`--workflow lag`: three sessions state three facts each in their last three turns, the last a correction, and the next session asks for them in its first three turns). `--wait paced` takes the driver's wait out, `--pace-ms` and `--gap-ms` are the run's two pauses, `--product-delay-ms` holds every answer to a call of the product's own back, `--harness pi` lives it in Pi, and `--workflow gen:<seed>:<tier>` takes a pair of the repository's generator. It scores and reports the run with `eval_runner` and writes `lag.json`: each turn's two times, each step of an arm and each call that the gateways forwarded, on one clock. |
| `table.sh <dir>` | One line an arm of every run under `<dir>`, from `lag.json` and `scores.json`. |
| `timeline.jq` | A run's Eidnara arms as one timeline of steps, turns and the product's calls. |
| `lagstat.jq` | For a waited run: of each turn, the time from its end to the end of the capture call behind it. |
| `late.sh <run>` | Of each Eidnara record of a run: the tasks whose `capture` text lacks their value, and those of them whose value a later row's `capture` text holds. |
| `curve.sh <run>` | Of each task of the seat's workflow in a paced run: the time since the turn that stated its evidence ended, the part of it in which a harness process was alive, and the grade. |
| `calls.jq`, `reads.jq` | Of each Eidnara arm of a run: the extractor's calls in its life, their request bytes, those that a session's close cut, and how many messages of the user they read once, twice and more often. |
| `opening.jq` | Of each later session of a paced run: the time from the end of its first turn, and from its open, to the extractor's first call in it. |
| `firstcall.jq` | Of each later session of a run: the time from the end of its open to the extractor's first call in it, and to its first prompt. |
| `pertask.sh <run>` | Of each task of the seat's workflow in a run's Eidnara arms: the time since the turn that stated its evidence ended, how many messages capture still held when the task began, the answer and its grade. |

```
cd packages/e2e-tests
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release
cargo build -p daemon --example eval_runner --features eval-runner --locked --release
bun run --cwd ../shm-native build:native && bun run eval:ab:build
PATH=/opt/node/line-24/bin:$PATH bun outside-h437/lag-compare.ts --out "$S/lw1" --workflow lag
PATH=/opt/node/line-24/bin:$PATH bun outside-h437/lag-compare.ts --out "$S/lp0" --workflow lag --wait paced --means eidnara
outside-h437/table.sh "$S"
jq -r -f outside-h437/timeline.jq "$S/lp0/lag.json"
```

The pinned Node 24 and OpenCode 1.19.6 have to stand first on the PATH, as for `eval:ab`. A run of three means takes
about two minutes in OpenCode and one in Pi; `--out` is at most 56 bytes long.

## The prototype in the driver

`src/ab-eval/compare.ts` and `src/ab-eval/harness-file.ts` (a test in `harness-file.test.ts`):

- `time.wait` is a member of a run's inputs, `settled` or `paced`, and left out it is `settled`. With `paced` the
  driver does not wait behind a turn: the next turn starts `pace_ms` behind the last one's end, and the next session
  `session_gap_ms` behind the last one's close. The member stands in the digest of `fixed.time`, so a paced record
  and a settled one are of two cells.
- `work.json` holds for each arm `waits`: for each turn its start on the driver's clock, how long its prompt took,
  how long the driver then waited, whether capture took its message, and how many messages capture still held when
  the turn began (`waiting`, from the read of `memory.capture.status` that the driver makes ahead of each turn
  anyway), and how long behind the turn's end the last call of the product's own ended that the driver heard by the end
  of its wait (`product_ms`, from the gateways' records, with no further ask of the daemon). No record's form changes.
- `work.json` holds for each arm `product`: the product's own calls of the arm's whole life and their tokens, those
  behind a turn of history and those that no wait heard among them.

What the prototype does not do: a paced run reads a task's stages and upkeep at once behind the task, so `capture`
and `retrieval` are what stood then; a call of the product that ends behind the turn that caused it stands in no row,
so `product_calls` and `upkeep_tokens` of a paced record are a lower bound; and the wait is read with the driver's
poll of 250 ms, which is three polls where the product needed 42 ms. It puts no pause between a session's open and
its first prompt, where the product reads what the last session left: the runner's `--open-pause-ms` does.

## The results

`results/table.tsv` holds one line an arm of the seat's 107 runs (`table.sh`), `results/curve.tsv` one line a task of
the 48 paced runs of the seat's workflow that `results/curve-runs.txt` names (`curve.sh`; five later paced runs stand in the table alone, and the eight of `results/curve-table-5.tsv` beside it), `results/calls.tsv` and
`results/reads.tsv` the extractor's calls by arm, and `results/runs.tar.xz` each run's records, scores, report,
labels, workflow, `lag.json` and logs with the runner's print of each run. `requests/` holds the seat's requests to
the campaign's lead as they stood at its end, which say what the lines mean and what they do not establish.
`results/table-open-pause.tsv`, `results/curve-open-pause.tsv` (its last column is the pause) and
`results/runs-open-pause.tar.xz` hold eleven later runs with a pause behind each session's open (`--open-pause-ms`),
which stand in none of the other files.
