OUTSIDE use: the first run by the book, table part 2 of 3 (the run of record, and one change at a time)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

The rows go on from part 1 (`OUTSIDE-use-first-run-table-1`): the same clone at `bd29b007b` (pull request #2366), the same worker (x86_64), the same workflow `tide-gauge` of my own, the scripted model through my wrapper. Logs: `~/research/outside/steps/<name>.log`. "F": the documents name the need ahead of the stop; "U": they do not. "cure": whether the sentence told me what to do.

### The run of record

| # | step (log) | what I did | what I saw, word for word | time | doc | cure |
| --- | --- | --- | --- | --- | --- | --- |
| 21 | b16 | the trial's command with `--kind development` | `eval:compare: a run of record needs the sandbox (passwordless `sudo` that can create mount and PID namespaces). Nothing was started.` On this worker `sudo -n true` answers `sudo: The "no new privileges" flag is set, which prevents sudo from running as root.` and `unshare --user ...` answers `unshare: unshare failed: No space left on device`. **Here the path ends on this worker**: no run of record can be made on it (`OUTSIDE-use-no-sandbox-on-worker`). | 1 s | F | half: it names `sudo` and hides why `sudo` failed |
| 22 | stand-ins | To see what lies behind the stop I gave the launcher stand-ins for `sudo`, `mount`, `umount` and `setpriv` and `isSandboxed: () => true`, as the repository's test `withoutNamespaces` does. **Every row from here on is of a run with no namespace, and none is a run of record.** | - | 2 min | - | - |
| 23 | b17 | the same command again | `eval:compare: a run of record needs `--payload-manifest`, the path of a built payload's manifest, for the production search route. Nothing was started.` | 1 s | F | half: how a payload is built stands about 170 lines higher in the README, under "Production search in the direct-host fixture", and the section does not say whether `payload:dev` or `payload:release` is meant |
| 24 | b18, b19, b20 | `bun run inputs:fetch`; `cargo build -p daemon --bin eidnara-host --locked`; `bun run payload:dev` | `verified every locked host input in .../target/host-inputs` (615 MB from the network); `Finished dev profile`; `built development payload at .../packages/host-linux-x64-gnu (payload-manifest digest ab2e931b..., launcher sha256 2202765a...)`. `git status` stayed clean. | 2 s, 72 s, 8 s | F (README, the other section) | - |
| 25 | b21 | with `--payload-manifest .../packages/host-linux-x64-gnu/payload-manifest.json`, `--out` beside the clone below `$TMPDIR` | `eval:compare: a run of record needs --out below `/tmp` or the home directory, where the sandbox hides earlier runs. Nothing was started.` | 1 s | F | yes |
| 26 | b22 | `--out` below a home of the run's own (`HOME=$TMPDIR/h304.Ley7/h`, to keep the campaign's bound on data roots) | `eval:compare: a run of record needs /data/tsw/tmp/h304.Ley7/mine/workflow.json in a place that the sandbox hides (`/tmp` or the home directory, and outside the checkout). Nothing was started.` | 0 s | F | yes, for that one file |
| 27 | b23 | the workflow moved | the same sentence for `.../mine/labels.json` | 1 s | F | yes, for that one file |
| 28 | b24 | the labels moved | the same sentence for `.../mine/thresholds.json` | 1 s | F | yes, for that one file |
| 29 | b25 | the thresholds moved: **the whole run**, one harness, four means, two ages | Status 0, 1.1 GB. At its first arm with Eidnara the run installed Pi 1.10.0 through npm into the new home's `.cache/eidnara/e2e` (172 MB) with no line of output. The two arms with Eidnara took 146 s and 201 s on the production route, against 22 s and 35 s in the trial of row 19 on the fixture's scan (by the times of the records' last writes); the two with its memory off took 12 s and 20 s. Last lines: `{"scores":".../h/runs/record-7/scores.json","sha256":"8427f702..."}` and `{"gate":{"path":".../record-7/report/gate.json","sha256":"4904933d4c3b4cce6dd6327975d213e167db9042f680dd88084e517d81008876"},"report":{"path":".../record-7/report/report.md","sha256":"4b9bd3c5..."}}`. The gate's object: `kind` `development`, one combination (`opencode`, `tide-gauge`), six cases, `unauthorized_disclosures` 3, `prohibited_retention` 0, `duplicate_effects` 0. The three verdicts of my thresholds read `met`. The report gives the nine scores for each means in both cells (correctness 2/4, 4/4, 4/4, 2/4 for `none`, `keyed`, `eidnara`, `eidnara_off` in each). | 435 s | F | - |

**What row 29 shows of the source's statements.** O6.1: the report states quality and cost for each means of the combination, and the manual scoring and report of `docs/evaluator.md` give the same bytes (row 47). O6.3: at this head the three gated counts do not read zero. The three disclosures are the probes 6.11, 6.12 and 6.13 of the isolation target (`crates/eval-core/fault-cases.tsv`, unit #2160), which the default branch has closed since the branch's merge base (17:38 UTC, 29 December); row 48 has the isolation target alone at the default tip, since a merge of the branch with it stops at conflicts. The command ended with status 0 and said nothing of the count: the README has it end nonzero "where a run of record has no gate object", and `docs/evaluator.md` says "An object is what the gate judges and no pass". No program of the repository is "the gate", and no document says where the object goes next: the path of the book ends at `report/gate.json`.

**From the first refused run of record to the gate's object:** 10 min 11 s on the clock (00:45:41 to 00:55:52 UTC), six refused starts, one build of a payload.

### One change at a time

Each row changes one thing of the run of row 29 (with `--means none` where the change does not concern Eidnara, 38 s a run).

| # | the change (log) | what I saw, word for word | time | doc | cure |
| --- | --- | --- | --- | --- | --- |
| 31 | a second run into the directory of the first (c01; for a trial b11) | `eval:compare: /data/tsw/tmp/h304.Ley7/h/runs/record-7 already holds entries from an earlier run; pass a fresh --out` | 0 s | F | yes |
| 32 | one untracked file in the checkout, `touch NOTES-of-the-operator.txt` (c02) | `eval:compare: a run of record needs a clean checkout; `git status` shows changes. Nothing was started.` | 1 s | F | yes |
| 33 | the labels inside the checkout (c03) | the sentence of row 32; the sentence on the place of the labels is never reached | 0 s | F | yes |
| 34 | a copy of `harnesses/opencode.json` beside my files (c04) | `eval:compare: a run of record needs a clean checkout; /data/tsw/tmp/h304.Ley7/h/mine/opencode.json is not tracked. Nothing was started.` | 1 s | F | half: the file is outside the checkout, and the sentence speaks of a clean checkout |
| 35 | the system's `node` (26.15.1) first on the PATH, `--means eidnara` (c09); with `--means none` the run went through (c05, 39 s) | `eval:compare: Eidnara arms need both toolchains: node on PATH is not the Node runtime the Pi closure pins` | 1 s | F ("the pinned `node` on PATH", under `eval:ab`) | no: neither the pinned release (24.24.0) nor the one it found is named |
| 36 | no `node` on the PATH at all, `--means eidnara` (c15) | see part 3 | - | - | - |
| 37 | no `opencode` on the PATH (c08); another `opencode` on it, a script that prints `1.20.0` (c11) | `eval:compare: opencode arms need the pinned toolchain: opencode is not on PATH`; `eval:compare: opencode arms need the pinned toolchain: opencode on PATH is not the pinned 1.19.6` | 0 s | F (under `eval:ab`) | half: the first names no release, and neither says where the pinned one comes from |
| 38 | an `--out` of 154 bytes (c10; with `--means none` it ran, c06) | `eval:compare: --out is 154 bytes long, and an arm with Eidnara has room for 47. Nothing was started.` | 1 s | U | yes |
| 39 | an `--out` named `first~run` (c07) | `eval:compare: sandbox path "/data/tsw/tmp/h304.Ley7/h/runs/first~run" must match /^\/[A-Za-z0-9._@+/-]*$/` | 1 s | U | yes |
| 40 | a home directory that is a link to the home of row 29, every path given through the link (c12) | Status 0; the gate's object was written. With stand-ins no mount was made, so this row shows the checks alone. | 38 s | - | - |
| 41 | `--plan` with `--kind development` and none of the needs of rows 21 to 28 met (c13) | the four lines of the plan, status 0: the plan checks nothing of a run of record | 0 s | U | - |
| 42 | Ctrl-C: SIGINT to the command's whole group in its first arm with Eidnara (int-1) | 8 s later no process of the run was left; the command printed no line of it; `.claimed`, `arms/`, `records/` (the manifest and one record), `results/` and `work.json` stayed | 8 s | U | - |
| 43 | SIGTERM to the command alone, as `kill <pid>` sends it (int-2) | the arm's daemon and `opencode serve` ran on with no parent, 60 s later still; I ended them (`OUTSIDE-use-stopped-command-leaves-processes`) | - | U | no line at all |
| 44 | a full disk | not run: the campaign's bound forbids filling a disk, and the worker allows no mount of a small one | - | - | - |
| 45 | `--means none` on a run of record (c12, c14) | a gate object equal byte for byte to the one of row 29, sha256 `4904933d...` (`OUTSIDE-use-gate-object-of-the-harness-alone`) | 38 s | U | no line at all |
| 46 | a commit made in the clone behind the build of the fixture (g01) | see part 3 | - | - | - |
| 47 | the two steps of `docs/evaluator.md` by hand on the directory of row 29 (d01 to d07), with `target/debug/examples/eval_runner`, whose path no document of the comparison names | `compare-score --run <the run's directory>`: `eval_runner: ".../h/runs/record-7/manifest.json": No such file or directory (os error 2)`; with `--run <the run's directory>/records`: status 0, the same sha256 as the command's scores (`8427f702...`). `compare-report --run .../record-7/records`: `eval_runner: ".../record-7/records/records/manifest.json": No such file or directory (os error 2)`; with `--run .../record-7`: status 0, the same two sha256 as the command's (`4904933d...`, `4b9bd3c5...`). An `--out` that stands: `eval_runner: .../hand/scores-b.json: entity already exists` and `eval_runner: ".../hand/report-b/report.md": entity already exists`. No argument: `eval_runner: --run is required; compare-score --run <dir> --labels <file> [--thresholds <file>] --out <file>`. | 0 s each | U: the document calls both "the run's directory"; the score's `--run` is `records/` and the report's is its parent | half: the path in the sentence shows it |
| 48 | the same run of record on a merge of the branch with the default tip (h01) | see part 3 | - | - | - |

Rows 30, 36, 46 and 48 and the counts stand in part 3 (`OUTSIDE-use-first-run-table-3`).
