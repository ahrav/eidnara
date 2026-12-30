OUTSIDE use: a slip in the labels or the thresholds is told when every arm has been lived, in a sentence that names no cure

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** A first-time operator writes the labels and the thresholds by hand. The command "hands [them] to the scoring step by path and does not open" them (the README), so a slip in either is read for the first time behind the last arm and the isolation target: the whole run has been lived, and with a provider paid for, when the refusal comes. The refusal is a Rust debug print. It leaves the directory with its records and with no scores and no report, a second start into it is refused, and nothing says that the two steps can be run by hand on what stands. I tried that: they can.

**The runs that show it.** Clone at `bd29b007b` (the head of pull request #2366), my own workflow `tide-gauge`, the scripted model, trials with `--means none` on the seat's worker (x86_64). With every means the same refusals would stand behind 5 min of a trial and 7 to 13 min of a run of record (table part 1, row 19; part 2, row 29; part 3, row 30).

```
k02: labels whose "workflow" reads "tide-gage" where the workflow file's id is "tide-gauge"
eval_runner: "/data/tsw/tmp/h304.Ley7/mine/labels-wrong-workflow.json": Labels { member: "workflow" } beside "/data/tsw/tmp/h304.Ley7/runs/k02/records"
(status 2, 171 s; .../runs/k02 holds arms/ fault-cases.tsv isolation/ records/ results/ work.json)

k03: thresholds whose one bound reads {"numerator": 6, "denominator": 8} where the form wants lowest terms
eval_runner: "/data/tsw/tmp/h304.Ley7/mine/thresholds-not-lowest.json": ComparisonRefused { row: 0, member: Some("quality"), fault: Value }
(status 2, 48 s; the same entries)

k07: the cure that no line names, on the directory of k03 with the mended file
$ eval_runner compare-score --run .../runs/k03/records --labels .../labels.json --thresholds .../thresholds.json --out .../runs/k03/scores.json \
  && eval_runner compare-report --run .../runs/k03 --scores .../runs/k03/scores.json --out .../runs/k03/report
{"scores":".../runs/k03/scores.json","sha256":"f8f0c602..."}
{"no_gate":["kind_not_stated"],"report":{"path":".../runs/k03/report/report.md","sha256":"925aafd0..."}}
(status 0, under 1 s)
```

The first sentence names the member and not the fault (the manifest has no workflow of that id). The second names the section `quality`, which holds two bounds, and `fault: Value`; it names neither the key nor the rule, which `docs/evaluator.md` states ("A `Ratio` in lowest terms").

By contrast the two ends that the README foresees speak plainly, with the report written and status 1: `opencode-fresh-none: 4 of 4 probes got no answer; task-001: stopped at the deadline; ...` (k04, a task deadline of 5 ms) and `opencode-fresh-eidnara: Eidnara stored no memory` (k05, a scripted extractor that quotes nothing).

**Where it stands.** `run` in `packages/e2e-tests/scripts/eval-compare.ts` checks that the two files exist (`${path} is absent`) and starts `compare-score` behind the arms; the refusals are printed by `crates/daemon/examples/eval_runner/compare.rs` from `ComparisonRefused` and `ScoreRefused::Labels` of `crates/eval-core/src/compare.rs`, whose printed text is the Rust form of the value.

**What I would change.** (1) Ahead of the first arm the command starts `eval_runner` once over the labels, the thresholds and the workflow's ids alone (a verb of its own, or `compare-score` with a flag that reads no record), so that the driver still reads no label and a slip costs a second. (2) The scoring step prints a sentence for a person: the file, the task or the key, the member and the rule that it broke. (3) Where the scoring step refuses behind a run, the command's last line says that the records stand and names the two commands that finish the run by hand.

**Seen again at the pull request's newer head `323874e21`** (logs r09, r10): the same two sentences, status 2, 48 s each.

**The two sentences are of landed code.** `eval_runner` built at the default tip `4b1fc29ab` prints them word for word over the same records (logs q09, q10). The step that reads the files only behind the last arm is the ticket's (`eval:compare`); the sentences can be mended on the default branch today.
