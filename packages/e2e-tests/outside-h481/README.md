# The measurement of outside seat h481 (explore, fields)

What the seat's findings on the comparison's `stale_answers` score were measured with. It is no part of the prototype
in the commits beside it and belongs to no tree that a ticket lands: a ticket that takes the prototype leaves this
directory. The findings stand as requests to the campaign's lead (`OUTSIDE-explore-*`, 31 December 2026), and their
text is kept in `requests/` here as it stood at the seat's end.

The idea is a model checker's and a compiler's reading of a choice that the program under test does not make itself.
The scripted model of a comparison names the right value wherever a request shows it: it resolves the model's choice
for the means (an angelic reader, a may-property). A second reader resolves it against the means (a replaced value
wherever the request shows one, a must-property). The two ends are a function of a record's `model_input` and the
labels, so the scorer can state them from one run.

Run each program from `packages/e2e-tests`, with the Node of line 24 first on the PATH, the daemon's
`direct_host_fixture` and `eval_runner` examples built (`cargo build -p daemon --example <name> --features <its
feature> --locked`), and both plugins built (`bun run --cwd ../opencode-plugin build`, `bun run ensure:pi-dist`).

- `reader-compare.ts`: one scripted comparison through the driver `compare()`. `--out` names its directory.
  `--workflow invented` is the invented workflow of `tests/compare-scripted.test.ts`, copied; `versions` is the seat's
  own, six tasks whose values came to be in six ways (see the file); `insession` states and corrects a value in the
  session that asks for it; `gen:<seed>:<tier>` is the repository's generator.
  `--reader current|replaced|first|last` makes the scripted model with that reader. `--captures plain` scripts the
  extractor as the default branch's test does (it names no correction), and `replaces` lets it name the rule that a
  sentence corrects.
  `--harness opencode|pi`, `--means`, `--search last|every|never` (the model's search of Eidnara's memory),
  `--keyed subject|question|never` (the model's use of the keyed search: the subject's words as the repository's
  model takes them, the question's words, or no search). It scores the run with `eval_runner`, writes
  `reader.json` (one object a task: its kind, the lived answer, what each stage shows of the task's values and of the
  replaced sentence, each reader's answer from the model input) and prints one line an arm.
- `table.sh <directory of logs>`: those lines as `results/table.tsv`, one line an arm.

`results/table.tsv` holds the 47 runs of the seat on an x86_64 host, default branch at `ea0815e01d`, debug builds,
OpenCode 1.19.6 and the pinned Pi 1.10.0, no provider, no run of record. `results/runs.tar.xz` holds each run's
`reader.json`, `scores.json` (what the run's own scoring step wrote: the tip's scorer in the first 18 runs, the
prototype's from then on, which adds two members and changes none), `scores-proto.json` (every run scored again by
the branch's head), labels, workflow, `work.json`, log and records; the records of the two `gen3s` runs, 130 MB
each, stayed on the seat's host.

`thresholds-invented.json` is an invented thresholds file that holds one bound twice, on `stale_answers` and on
`stale_evidence`, to check that `eval_runner compare-score --thresholds` gives the new score a verdict on the seat's
records. It proposes no bound.

`plant-daemon-forgets-replaces.patch` is the planted defect of one check, never committed to a tree that builds: a
daemon that drops the names of the rules that a sentence corrects. On it the default branch's
`tests/compare-scripted.test.ts` passes and the branch's fails in three tests.
