# Outside seat h487 (use, usability; statement O6.2)

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h487-usability`, and on no branch that
a ticket lands. It holds the programs that the seat wrote in a person's place, and the small records of its runs
on the default branch at `103c6626f2` (host x86_64, 31 December 2026 to 1 January 2027, UTC).

- `prog/pair-files.ts`: a workflow file and its labels file by `buildPair` and `splitPair`, which no command writes.
- `prog/make-files.ts`: an invented pair of 8 tasks whose misses lie at stages that the seat knows, with the file of
  fixed inputs and the truth for the scripted model. A fourth argument adds statements to the aged project.
- `prog/run-compare.ts`, `prog/run-ab.ts`: `eval:compare` and `eval:ab` by the scripts' own `main`, with the
  repository's scripted model in the provider's place.
- `prog/guess-loop.sh`: the trial started again behind each refusal of `permissions.tools`.
- `prog/misses.sh`: the labels held against a run's records, one line a miss with its task and its stage.
- `in/`: the files of run r1. Run r2 took `make-files.ts <checkout> <dir> full 260`.
- `r1/`, `r2/`: the report and the scores as the tip wrote them, the run's log, the records (`records.tar.gz`, with
  `work.json` and `results/`), `misses.tsv`, and the report and the scores of the prototype in the first commit of
  this branch (`report-prototype.md`, `scores-prototype.json`).
- `ab1/`: the report and the log of the `eval:ab` run, and what `--help` and `--plan` printed.
- `refusals/`: the four starts that ended at a refusal of the tools.

The findings went to the lead as requests `OUTSIDE-use-*`.

Added behind the first push:

- `prog/refusal-loop.sh`: the same walk as `guess-loop.sh` for any harness file, with the refused list put into the
  file of inputs by the loop itself. `prog/pair-truth.ts`: the scripted model's truth for the pair of `pair-files.ts`.
- `pi/`: the five starts for `harnesses/pi.json`, the lists of tools that they gave (`inputs.json`), and the run.
- `r4/`, `in-pair/`: the run over the generator's own pair (16 tasks), its labels and the scripted model's truth.
- `diary.md`: each step of the seat with its time and what it printed.
- `prog/run-compare-search.ts`, `r5/`: a trial on this branch's head with a scripted model that asks
  `eidnara_search` before it answers, so its report and scores are the prototype's own.
- `prog/run-compare-late.ts`, `r6/`: a trial in which one answer comes behind the task's deadline. `report-tip.md`
  and `scores-tip.json` are the tip's steps over the run's directory; `r5/report-tip.md` likewise.
