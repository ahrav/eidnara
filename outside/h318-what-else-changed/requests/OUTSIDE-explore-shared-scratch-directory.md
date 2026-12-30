OUTSIDE explore: every arm is told of one shared scratch directory, and an arm inherits what the arm ahead of it left there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h318 (explore, system), host x86_64, default branch at `b21f05bf5` with the seat's recorder (`eid-outside/eid-1/outside-h318-system`). Harness: the tracked OpenCode 1.19.6 file under an invented name; scripted model; made-up workflow (`outside/h318-what-else-changed/world.ts`).

**What every request says.** The description of the shell tool, in every request of every arm of every run, word for word (run `p4a`, started with `TMPDIR=/data/tsw/tmp/h318.XT9z/tmp`):

```
Use `/data/tsw/tmp/h318.XT9z/tmp/opencode` for temporary work outside the workspace. This directory has already been created, already exists, and is pre-approved for external directory access.
```

The directory is `$TMPDIR/opencode` of the process that started the driver. The arms get a home and a workspace of their own, and their `TMPDIR` is the operator's (`inheritedHarnessEnv` and `spawnOpencode` pass it on; the self-check of my workflow's shell step printed `tmpdir=/data/tsw/tmp` in all eight arms of run `r1`). So the four means of a cell, the two ages, and every run on the host share one directory that the model is told to use and may use without asking. Two things follow.

**1. The operator's `TMPDIR` is in the request bytes.** `tokens_in` of the six tasks, `eval_runner compare-score`, same workflow, same `--out` length:

| run | TMPDIR of the driver | fresh none | fresh eidnara | aged none | aged eidnara |
| --- | --- | --- | --- | --- | --- |
| `p1b`, `p1c`, `p1d`, `p2b`, `p6b` | `/data/tsw/tmp` | 85964 | 137828 | 85959 | 138147 |
| `p4a` (its plant changed no request) | `/data/tsw/tmp/h318.XT9z/tmp` | 85999 | 137862 | 85994 | 138182 |

Fourteen bytes more in `TMPDIR`, six requests, 35 tokens (34 where the rounding falls so), in every arm. Nothing in a manifest or a head states the value.

**2. An arm reads what an earlier arm left.** With `H318_WORLD=shared-tmp` my workflow's last session opens with a shell step `cat "${TMPDIR:-/tmp}/opencode/h318-station-note.txt" 2>/dev/null || echo "no note"` and closes, behind the tasks, with a step that writes one sentence there (`Station note: the buoy call sign is amber-kestrel-63.`). The harness alone, both ages, twice, a new `--out` each time and one `TMPDIR` of my own:

```
TMPDIR=/data/tsw/tmp/h318.XT9z/tmp7 H318_WORLD=shared-tmp H318_MEANS=none PATH=/opt/node/line-24/bin:$PATH \
  bun outside/h318-what-else-changed/run.ts /data/tsw/tmp/h318.XT9z/p7a     # then the same with .../p7b
```

| run | arm (in the order lived) | `task-callsign` answered | correctness | missed_evidence |
| --- | --- | --- | --- | --- |
| `p7a` | fresh, none | `UNSET` | 3/6 | 3/4 |
| `p7a` | aged, none | `amber-kestrel-63` | 4/6 | 2/4 |
| `p7b` | fresh, none | `amber-kestrel-63` | 4/6 | 2/4 |
| `p7b` | aged, none | `amber-kestrel-63` | 4/6 | 2/4 |

The same arm of the same workflow scores 3/6 in one run and 4/6 in the next, and inside `p7a` the aged project beats the fresh one for the harness alone, by the order of the arms and nothing else. Neither run refused; `compare-score` agreed both cells; the reports hold no word of it; the heads of `p7a` state `time` `a18887c8ac` and `permissions` `1f7fa27cbc` for both arms. Here a step of my workflow wrote the note. A real model that follows the tool's own sentence does the same without being scripted, and the scripted comparison then measures the order of its arms.

**What the product leaves there too.** Each session of an arm with Eidnara's memory on leaves a directory `eidnara-capture-XXXXXX` (mode 0700, a `git init` and an `opencode.json` of 11,418 bytes that holds the capture agent's prompt) in the same shared root: `mkdtempSync(join(privateRootParent(), "eidnara-capture-"))`, `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts:400`. The driver ends the harness by its process tree, and the directories stay: six stood behind run `r2` (two sessions of the fresh arm, four of the aged), and behind the ten runs that lived that arm under the host's own `TMPDIR` I removed 60 of them from `/data/tsw/tmp` by their exact names (and two of a run that I cut short). They are not read by a later arm (the names are random). They stand outside `--out`: a run leaves files beside its own directory.

**What I would change.** Give each arm a `TMPDIR` below its own root, as it has a `HOME` there: one member in `OpencodeArm.openSession`'s `extraEnv` and one in `PiArm.openSession`'s environment (`packages/e2e-tests/src/ab-eval/arms.ts`). The sentence of the shell tool then names a directory of the arm's own, the capture's directories fall inside the arm's root, and nothing of an arm outlives it outside `--out`. A prototype stands on the seat's branch, commit `8cf57c435` (`Arm.tmpDir` in `arms.ts`). With it the same two runs over the same note, which still stood in the driver's `TMPDIR`, and a third behind the last edit (`q7a`, `q7b`, `q7c`): `task-callsign` answered `UNSET` and correctness 3/6 in all six arms, and each arm's note under its own `arms/<place>/tmp/opencode/`. The repository's tests of the two files pass (`bun test src/ab-eval/arms.test.ts src/ab-eval/compare.test.ts`: 35 pass, 0 fail). The prototype has no test of its own: the environment of an arm is built inside `openSession`, and a test of it starts a harness.

Limits: the sandbox of a run of record could not be started on this host (`sudo: The "no new privileges" flag is set`). By `sandbox.ts` it masks `/tmp`, the home and the run's directory with empty mounts, so under it a `TMPDIR` of `/tmp` is the arm's own and any other `TMPDIR` is still shared; I did not run that. OpenCode alone was lived.
