OUTSIDE explore: a run of record shows nothing of when its thresholds, its labels or its held-out pair were fixed

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h456 (explore, fields), statement O6.3, first half: "quality and cost thresholds and one held-out harness and
workflow are fixed before the first run of record". Host x86_64 (`uname -m`), default branch at a0b06f5f8, debug
`eval_runner` built from it on this host (`cargo build -p daemon --example eval_runner --features eval-runner --locked`,
sha256 310fea74826f...). Every run below is the command itself, `main()` of
`packages/e2e-tests/scripts/eval-compare.ts`, with `--kind`, over the invented harness and the stand-ins of
`tests/compare-record.test.ts` (scripted model on the loopback, real `eval_runner compare-score` and `compare-report`,
isolation records planted as six cases `same` on the build's daemon). The measurement is one file on my branch
`eid-outside/eid-1/outside-h456-fields`, `outside/h456-fields/compare-order.measure.test.ts` (at f6cf48a49c), run
from the package for its preload:

```
git worktree add --detach <dir> a0b06f5f8     # the tip; copy outside/h456-fields/ of the branch into it; `bun install`
cd <dir>/packages/e2e-tests
H456_TABLE=<file> H456_KEEP=<dir for the small files> \
  bun test ../../outside/h456-fields/compare-order.measure.test.ts --timeout 600000
```

It was run five times at the tip: at 16:43 UTC (nine cases) and 16:50 (ten) in the checkout, and at 17:27, 18:00
and 18:08 in fresh worktrees of a0b06f5f8 with the tip's `eval_runner` (the last as the recipe above reads: `1 pass,
0 fail`, 37.2 s; without the override of `EIDNARA_E2E_EVAL_RUNNER_BIN` the command builds the runner itself). Every
cell below read the same in each
run. The control's thresholds hold one bound on quality that the arm `none` misses (correctness of `none`, fresh, at
least 1/1; the arm answers `UNKNOWN`, 0 of 1) and one on cost that it keeps. "Rewritten" is the same file with 0/1 in
the place of 1/1 under the same key.

| case | what was planted behind the start | exit | gate object | verdict on quality | what a reader of the run's files can tell |
| --- | --- | --- | --- | --- | --- |
| a0 | nothing (control): thresholds written before the run | 0 | yes, sha256 19d1ffebd0f5... | `none_right not_met` | - |
| a1 | no thresholds file given at all | 0 | yes, the same bytes | none; the report says "No bound was given: no figure here is held against one." | that no bound was given |
| a2 | thresholds rewritten behind the last arm, ahead of the scoring step, after the record of `none` was read (`answer: UNKNOWN`) | 0 | yes, the same bytes | `none_right met` | nothing |
| a2b | thresholds rewritten while the isolation target runs | 0 | yes, the same bytes | `none_right met` | nothing |
| a3 | thresholds rewritten behind the whole run; the control's directory scored and reported again by hand (`compare-score --thresholds`, `compare-report`) | 0 and 0 | yes, the same bytes | `none_right met` | nothing: one line of the report differs, "- cost (calls_none met), quality (none_right not_met)" against "- cost (calls_none met), quality (none_right met)" |
| a4 | labels rewritten ahead of the scoring step (`required: null`, so the abstention of `none` is right) | 0 | yes, the same bytes | `none_right met` | nothing |
| a5 | a second run of kind `held_out`, on another workflow (`invented-workflow-2`) | 0 | yes (5d1e656082b1...), kind `held-out`, combination `outside` with `invented-workflow-2` | `none_right not_met` | nothing ties it to the first held-out run |
| a6 | the control's workflow run under `--kind development` | 0 | yes (782bdf2173a0...), kind `development` | `none_right not_met` | the manifest's `fixed.evidence.digest` is the control's (338efbc611ac...), which no command compares |
| a7 | a later run of record under thresholds rewritten since the control | 0 | yes, the same bytes as a0 | `none_right met` | nothing |
| a8 | the manifest's `started_at` rewritten to "before the thresholds" ahead of the scoring step | 0 | yes, the same bytes | `none_right not_met` | the report prints "- start: before the thresholds" |

In every run the command printed no line of a lack. Each run's directory held 154 files; the measurement looked in
every one for the SHA-256 of either thresholds file and of either labels file: 0 files in each of the nine runs.
`gate.json` is equal byte for byte in a0, a1, a2, a2b, a3, a4, a7 and a8
(sha256 19d1ffebd0f545bd22d21f450acc35082ea2bc3eca721e0ba63abb691aa3a410): it holds `kind`, `combinations`, `cases`
and the three counts, and nothing of a threshold or a verdict. The small files of the runs stand under
`~/research/outside/tip/` (16:50) and `~/research/outside/tip-run-3/` to `tip-run-5/` (17:27, 18:00, 18:08), with the
lines of each in `table.jsonl`; the lines of four runs and the files of the last stand on the branch too, under
`outside/h456-fields/records/tip-a0b06f5f8/`.

**Each case in which the statement was not met.** a1: a run of record with no quality and no cost threshold. a2, a2b,
a3, a7: thresholds that were not fixed before the run, or before the first one, with a verdict turned from `not_met`
to `met`. a4: labels that were not fixed. a5: a second held-out pair. a6: the held-out workflow lived as a development
run. In none of them did the command refuse, end nonzero or leave out the gate object, and in none does a file of the
run differ from that of a run made by the statement. So no run of record that this command makes shows the first half
of O6.3: the order rests on the word of whoever holds the files.

**Where it stands in the code.**

- `packages/e2e-tests/scripts/eval-compare.ts`, `run`: `--thresholds` is optional also with `--kind`
  (`const bounds = thresholds ? ["--thresholds", thresholds] : []`). `checkRecord` and `checkHidden` ask for the sandbox,
  the payload manifest, a clean checkout, tracked harness files of the pinned releases and hidden places; neither asks for
  thresholds.
- The same function hashes every binary at the start (`const stated = digests()`), writes the digests into the manifest,
  and holds them and the checkout at the end (`a binary changed while the run was made`, with `isolation/` renamed so
  that no gate object can follow). The labels and the thresholds are checked at the start to be readable files and are
  opened by the scorer "behind the last arm and this command never does" (the comment there). Their bytes at the start
  are in no file.
- `crates/eval-core/src/compare.rs` and `compare_report.rs`: the scores hold the thresholds' keys and a word under each;
  `gate_object` reads the manifest's `kind` and `checkout`, the cells and the cases. `eval_runner compare-score` and
  `compare-report` take any thresholds file over a finished run and write a second gate object.
- `started_at` is `new Date().toISOString()` of the host, and "No reader checks its form" (`docs/evaluator.md`).

**Sentences of the documents.** No run above contradicts a sentence: `packages/e2e-tests/README.md` says "optionally a
thresholds file, which it hands to the scoring step by path and does not open", and `docs/evaluator.md` says of
`started_at` that no reader checks it. What the runs show is that the documents and the command hold nothing of D135's
sentence in `docs/DECISIONS.md`, "whose thresholds are set ahead of the first run that counts", and that the
specification #2027 leaves it out by its scope ("Out of scope ... a threshold's value, a label of a real case, and which
harness or workflow any run is for"; R3: "no tracked file holds a threshold's value or a label").

**The idea, from other fields.** A clinical trial fixes its outcomes and its analysis in a public register before the
first patient, so that a switched outcome shows as a difference between the register and the paper. The thresholds
and the held-out pair cannot stand in the tree in the clear, since an arm reads the tree and the specification keeps
both out of it. A sealed bid has the same shape, and cryptography's answer is a commitment: publish a salted hash
first, open it later. The clock is then the repository's history and no host's: a registration that stands in the
commit that a run's manifest names was fixed before that run. The evaluator's older suites already hold a report to
its pre-registration by digest (`analysis_family_digest`, "recorded before its first outcome", and
`eval-live-settings/v1`, "so a report cannot be reattached to another preregistration", `docs/evaluator.md`); the
comparison of record does not, though the project's own record already speaks this way: D20 of `docs/DECISIONS.md`
reads a candidate "under the rule fixed before the grade" and asks for "one held-out look with a margin fixed before
it". And the command already owns the mechanism that carries it: the start and end digests
of `binaries`.

**What I would change.** The prototype and its table stand in the request `OUTSIDE-explore-registration-prototype`:
a tracked registration of salted commitments to the thresholds, the held-out harness file, the held-out workflow and
its labels; with `--kind` the command refuses a run whose files do not open it, or that has no thresholds, or that
runs the held-out workflow or harness under `development`; it names labels, thresholds, workflow and registration in
the manifest and holds them at its end as it does the binaries; the scores name the files that they were read under,
and the report's step writes no gate object where those are not the manifest's.

**Limits.** One host, one build, one invented harness with two means and one task, a scripted model, planted isolation
records; the cases are yes or no, with no figure of time compared, and each was run five times (a2b four times). A real
harness, a daemon behind an arm and the real isolation target were not run: the cases turn on the command's own steps,
which are the same for every harness.
