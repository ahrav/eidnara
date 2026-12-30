OUTSIDE use: a run of record wants its directory below `/tmp` or the home in at most 47 bytes, and leaves 1.1 GB there of which 0.7 MB is the record

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**What I saw.** Three rules on the place of a run of record meet a host like the campaign's workers badly, and the README names one of them. (1) `--out`, the labels, the thresholds and the workflow must stand below `/tmp` or the home directory, by those two names alone: the worker's scratch space, `$TMPDIR` (`/data/tsw/tmp`), where the README's own example of `eval:ab` puts a run (`"${TMPDIR:-/tmp}/ab-eval/runs/m1"`), is refused. (2) With an arm of Eidnara, `--out` may be 47 bytes long at most; no document says so. (3) A run of one harness leaves 1.1 GB in that place, on this worker a RAM-backed `/tmp` or a RAM-backed home; 1.1 GB of it is `arms/` and all that the scoring and the report read is 0.7 MB. No document says which part is the record and which may go.

**The runs that show it.** Clone at `bd29b007b` (the head of pull request #2366) below `$TMPDIR`, my own workflow, the scripted model, on the seat's worker (x86_64), stand-ins for the sandbox (see `OUTSIDE-use-no-sandbox-on-worker`):

```
--out /data/tsw/tmp/h304.Ley7/runs/record-3
eval:compare: a run of record needs --out below `/tmp` or the home directory, where the sandbox hides earlier runs. Nothing was started.

--workflow /data/tsw/tmp/h304.Ley7/mine/workflow.json   (then the labels, then the thresholds, one refused start each)
eval:compare: a run of record needs /data/tsw/tmp/h304.Ley7/mine/workflow.json in a place that the sandbox hides (`/tmp` or the home directory, and outside the checkout). Nothing was started.
eval:compare: a run of record needs /data/tsw/tmp/h304.Ley7/mine/labels.json in a place that the sandbox hides (`/tmp` or the home directory, and outside the checkout). Nothing was started.
eval:compare: a run of record needs /data/tsw/tmp/h304.Ley7/mine/thresholds.json in a place that the sandbox hides (`/tmp` or the home directory, and outside the checkout). Nothing was started.

--out <home>/runs/a-first-run-of-record-of-the-comparison-of-memory-means-on-the-tide-gauge-workflow-by-the-operator-of-seat-h304-in-december --means eidnara
eval:compare: --out is 154 bytes long, and an arm with Eidnara has room for 47. Nothing was started.
(the same --out with --means none ran whole, 38 s, status 0)

$ du -sh <home>/runs/record-7/*      (one harness, eight arms, 13 turns at most)
1.1G arms    588K records    28K report    28K isolation    24K results    24K work.json    16K scores.json    12K fault-cases.tsv
$ du -sh <home>/runs/record-7/arms/*
233M 0-fresh-eidnara   233M 0-aged-eidnara   231M 0-fresh-eidnara_off   231M 0-aged-eidnara_off   38M 0-fresh-keyed   35M 0-fresh-none   30M 0-aged-keyed   21M 0-aged-none
$ df -h /tmp /home
tmpfs 185G ... /tmp        tmpfs 185G ... /home
```

I kept the campaign's bound (a daemon's data root below `$TMPDIR`) by giving the command a home of its own below `$TMPDIR` (`HOME=/data/tsw/tmp/h304.Ley7/h`); the command takes "the home directory" from `HOME`. With a home that is a link to that directory the run went through as well (log c12-linked-home).

**Where it stands.** `isHidden` and `maskedPaths` in `packages/e2e-tests/src/ab-eval/sandbox.ts` (the masks are `/tmp` and `realpathSync(homedir())`); `checkRecord` in `scripts/eval-compare.ts`; `MAX_DIR_BYTES = 47` and `checkDir` in `src/ab-eval/compare.ts` ("a root of 82 bytes, and `/arms/0-fresh-eidnara_off/host-data` is the longest one below a run's directory"). The README's "A comparison of record" names the first rule in its list of refusals and says "Keep a run's report outside the repository".

**What it costs.** On a worker whose `/tmp` is RAM and whose owner's rule keeps `/tmp` for files under 1 MB, the documented place of a run of record is the place that the host's rules forbid, and a second harness doubles it. A home such as `/home/<a long login>/work/eidnara-runs/2026-12-30-first-run-of-record` is past 47 bytes.

**What I would change.** In the README: the 47 bytes, beside the rule on the place; that `records/`, `isolation/`, `fault-cases.tsv`, `scores.json` and `report/` are the record and `arms/` and `results/` may be deleted once the command has ended; and that the home is read from `HOME`. In the command: name the three files of a refused place in one refusal. Whether the masks should take `$TMPDIR` beside `/tmp` is the ticket's to weigh; on the campaign's workers it is where everything else lives.

**Seen again at the pull request's newer head `323874e21`** (logs r14, r15, r18): the sentence on `--out`, the sentence on the workflow's place, and `--out is 154 bytes long, and an arm with Eidnara has room for 47. Nothing was started.` Two rows of the checks alone, with stand-ins: a clone below the home with `--out` and the files beside it went through (c17), and `--out` inside the clone is refused with its cure (`... is inside .../eidnara, which every sandboxed arm can read; pass --out outside it`, c18).
