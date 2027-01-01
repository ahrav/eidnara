OUTSIDE use: a trial that left no record of any arm and ran no isolation case prints all seven conditions, 45 rows, under "The scores"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h517 (use, usability; O6.4). Host x86_64. Build: the default branch at `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6`, checkout clean. The run is a TRIAL (no `--kind`), with the scripted model of the end-to-end package in the provider's place (`src/ab-eval/scripted-model.ts`, through a starter of the seat's own that calls `main` of `scripts/eval-compare.ts`), a workflow and labels of the seat's own making, and the repository's harness file `harnesses/opencode.json`. No real model was called.

**This is the case the lead named at 07:38 UTC: a condition that the page names as exercised and for which the run holds nothing. It holds for all seven at once.**

**The run.** From `packages/e2e-tests`, 07:40:31 to 07:41:53 UTC:

```
bun <scratch>/own/compare-scripted.ts <scratch>/files/truth.json --harnesses harnesses/opencode.json \
  --workflow <scratch>/files/workflow.json --inputs <scratch>/files/inputs-naive.json \
  --labels <scratch>/files/labels.json --out <scratch>/runs/t1
```

`inputs-naive.json` states four tools for the means `none` (`bash`, `read`, `write`, `edit`), as a person writes them who has the documents alone: no document lists the tools that OpenCode offers under each means. The first arm ended at its first turn, word for word:

```
eval:compare: the arm opencode-fresh-none: Error: turn 1:1 offered bash,edit,glob,grep,question,read,skill,task,todowrite,webfetch,write and the inputs state bash,edit,read,write
```

Exit status 1. The command then ran its two steps over what stood, as the README says ("Where an arm ends the run, the command starts nothing more but the two steps over the records that stand").

**What the run's directory holds** (`find <out> -maxdepth 2`): `records/manifest.json` and no record; `results/opencode-fresh-none`; `arms/0-74270f4c`; `broken-arm.txt`; `fault-cases.tsv` (byte for byte the checkout's `crates/eval-core/fault-cases.tsv`, sha256 `7c000200c9e0…`); `scores.json`; `report/report.md`. No `isolation/` directory: the isolation target was not started. No arm with Eidnara and no arm with Eidnara off started. So the directory holds nothing that this run did for any of the seven conditions.

**What the page says** (`report/report.md`, 109 lines, 20,993 bytes, sha256 `bcadd793e5ea…`):

- "## What ran": "0 of 8 arms that this run was asked for in this workflow left a record."
- "### Isolation cases": "- not stated".
- "### Fault cases", under "## The scores": a table of 47 lines (head, rule and 45 rows; 12,978 bytes with its heading; sha256 of the section `7c91b6e23eab…`), with no sentence ahead of it or behind it. Rows by case: crossed-identities 7, access-revoked-during-retrieval 3, stale-updates 6, crashes 6, cancellation 7, replay 6, disabled 4, adapters-and-old-stores 6. The column heads are `case | evidence | runs | exercises | gap | closes`; 35 of the 45 rows read `gates` under `runs` (5 `scripted+build`, 2 `scripted`, 2 `budget`, 1 `none`), and each row reads a sentence in the present tense under `exercises`, the first of them: "Two users bind one workspace, then a workspace each, then open sessions of one project on the daemon's route for plugins: the second looks for the first's note or rule."
- "## Limits": four lines, none on the fault cases.

So a page of a run that exercised none of the seven names each of the seven with `runs` and `exercises` beside it, inside the section of this run's scores, and says in no place that the table is a list of the checkout's tests and not of this run. The two places that could warn the reader ("0 of 8 arms", "Isolation cases: not stated") stand 20 lines above the heading (line 26 against line 46) and 54 lines below it (line 100) and do not name it.

**What h483 had and what this adds.** h483 read the same section from the tree's stored page and ran the report's step over the tree's sample run; the lead's ruling there corrected one sentence ("the run does start named tests, namely the six case tests of the isolation set"). This run is the command itself, today, and it started none of them: behind a broken arm `runIsolation` and `runOlderStore` are passed over (`packages/e2e-tests/scripts/eval-compare.ts`, `if (!broken) lacks.push(...runIsolation(out, start), ...runOlderStore(asked, start))`), while the registry's copy is made in every case (`eval-compare.ts:374-377`). The page then prints the copy whole (`crates/eval-core/src/compare_report.rs:667` onward).

**A sentence of the documents beside it.** `packages/e2e-tests/README.md`, "A comparison of record", says of a run that was stopped from outside and is reported by hand: "Such a report has no gate object and says that the fault cases are not stated". For a run that an arm ended, the command's own report says nothing of the kind: it states them all.

**What I would change.** One of two, in the step or in the command: (1) the step writes under "### Fault cases", from the run's own directory, what of the table this run started: the isolation cases that left a record, the older-store test where its result file stands, the arms with Eidnara off that left a record, and "none" where none did; or (2) behind a broken arm the command leaves the registry's copy out, so that the page reads "- not stated" as the README says of a stopped run. (1) is the one that serves O6.4, since it is also what a whole run lacks (the finding on the whole trial follows as a request of its own).

**Records.** `~/research/outside/runs/t1-naive/` (the page, the section, `broken-arm.txt`, the copy of the registry, the scores) and `~/research/outside/road/07-naive-tools.txt` (the command's output); they go to the branch `eid-outside/eid-1/outside-h517-usability` under `outside-h517/`.

**Limits.** One run, one host, one commit. The run is a trial with a scripted model and made-up labels; no figure of it is a quality figure. A run of record was not made (the sandbox needs `sudo`, which this seat's login is refused).
