OUTSIDE use: a whole trial holds its own exercise of five of the seven conditions and none of crashes and cancellation; its page's "Fault cases" is byte for byte that of the trial that ran nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h517 (use, usability; O6.4). Host x86_64. Build: the default branch at `04aa09b269c69e9422a0215b43b8c2c1ea6d8fc6`, checkout clean. A TRIAL (no `--kind`), scripted model, a workflow and labels of the seat's own making (two sessions fresh, four aged, four tasks, one of them on a value that was stated and then corrected), `harnesses/opencode.json`, the four means. No real model was called; no figure below is a quality figure.

**The run.** From `packages/e2e-tests`, 07:42:41 to 07:46:48 UTC (4 min 7 s), exit status 0:

```
bun <scratch>/own/compare-scripted.ts <scratch>/files/truth.json --harnesses harnesses/opencode.json \
  --workflow <scratch>/files/workflow.json --inputs <scratch>/files/inputs.json \
  --labels <scratch>/files/labels.json --out <scratch>/runs/t2
```

Its last two lines: `{"scores":"…/t2/scores.json","sha256":"a4fdcb333d86…"}` and `{"no_gate":["kind_not_stated"],"report":{"path":"…/t2/report/report.md","sha256":"8a3a3bcde7a4…"}}`. The page says "8 of 8 arms that this run was asked for in this workflow left a record". Behind the arms the command ran the isolation target on a real build's daemon ("6 tests run: 6 passed, 32 skipped", 25.9 s) and case 1 again on the fixture daemon (66.2 s); `isolation/` holds seven records.

**The section.** "### Fault cases" of this page (lines 135 to 184 of 211) and of the page of the trial `t1` that left no record and ran no isolation case (finding `OUTSIDE-use-page-names-seven-run-holds-nothing`) are the same bytes: 50 lines, 12,978 bytes, sha256 `7c91b6e23eab5e8116e595495923c804c83c46d148378e2279cbd5d3bd198d26` (`cmp` silent). A reader with both pages cannot tell from the section which run did anything.

**The seven, by what this run's own directory holds.**

| condition | rows on the page | what the run's directory holds that the run itself did | where the page shows it | does the page join the two? |
|---|---|---|---|---|
| crossed identities | 7 | `isolation/case-1-build.json` (27 probes; 1.12 `same`), `case-6-build.json` (45 probes; 6.11 `same`), and cases 2, 3, 4 | "### Isolation cases": `two-users … stands yes`, `identical-names-across-organizations … stands yes` | no |
| access revoked during retrieval | 3 | `isolation/case-5-build.json` (14 probes; 5.1 `same`, 5.13 `same`, 5.2 `ruled: served`) | "Isolation cases": `revoked-membership … stands yes`; the sentence "In 3.3, 4.5, 5.2, 5.5, 5.6 and 6.1 a party outside the case is served a text" | no |
| stale updates | 6 | the eight records: task-002 asks for a value that an earlier session stated and corrected; the scores count `stale_answers` 0/1 (fresh) and 0/2 (aged) under each means | the row `stale_answers` of each cell's table | no |
| crashes | 6 | nothing: no process of the run is ended by the run | nowhere | - |
| cancellation | 7 | nothing: no task was stopped (`censored` null in all 32 rows; "0 stopped" in each `latency` cell) | nowhere | - |
| replay | 6 | `isolation/case-1-build.json` 1.7 `same`, `case-6-build.json` 6.3 `ruled: nobody` (a note written again answers the first's key and revision) | "Isolation cases", by case alone | no |
| a disabled Eidnara | 4 | `records/opencode-fresh-eidnara_off.jsonl` and `opencode-aged-eidnara_off.jsonl`: four tasks answered each; the head's `run.stored_memories` is `{"count":0}`; `upkeep` is `index` with `product_calls 0` | "### opencode, fresh, eidnara_off" and the column `eidnara_off` of each table | no |

So the run itself exercised five of the seven, and the page shows each of the five in another section than the one that names the conditions. Of the table's 45 rows the run started the tests of 10 (the rows whose evidence is a test of `portable_isolation`: crossed-identities 5, access-revoked-during-retrieval 3, replay 2); the other 35 rows name tests that the run did not start, among them every row of crashes (6), cancellation (7), stale-updates (6) and disabled (4).

**Two things that a sentence "which of its rows the run started" does not yet carry** (for #2515's page, which the lead's answer of 07:48 UTC names):

1. *Three conditions are exercised by the run in ways that are no row of the table.* The off arms are the run's own disabled Eidnara, the corrected value of the workflow is its own stale update, and a task that a deadline stops would be its own cancellation (none here). A sentence that counts rows started reads "0 of 4" for `disabled` on a page whose own columns show two arms with Eidnara off.
2. *The page leaves out the one figure that says what the disabled product did.* The record's head of each off arm holds `stored_memories: {"count": 0}`. The page prints a "stored memories" line for the means `eidnara` alone (`crates/eval-core/src/compare_report.rs:560-572`: `if head.means == MemoryMeans::Eidnara`), and the command's closing lines look at the stored count of `eidnara` alone (`packages/e2e-tests/src/ab-eval/compare.ts:965`: `stored: means === "eidnara" ? storedCount > 0 : null`; `usage.ts:175`). An off arm whose store held memories would end the command at 0 and would show on the page in no line of its own arm. (The tool list of the inputs does catch an off arm that offers `eidnara_memory`: see the first finding's refusal. It is the person's own list, learned from the refusals.) A run on the step by hand with that count changed follows as an addition to this request.

**What I would change.** In the step (`compare_report.rs`): (a) print the "stored memories" line for `eidnara_off` too, and say in words where it is not 0; (b) under "### Fault cases", beside the rows started, one line for each condition that the run exercised outside the table: the off arms that left a record, the tasks with a replaced value and their `stale_answers`, the tasks stopped at a limit; and for crashes "this run ends no process". In the command (`usage.ts` `endLines`): a line and a nonzero end where an off arm's stored count is above 0.

**Records.** `~/research/outside/runs/t2-whole/` (the page, the section, the records, `isolation/`, the scores, the registry's copy, `work.json`) and `~/research/outside/road/08-full-trial.txt`; they go to the branch `eid-outside/eid-1/outside-h517-usability` under `outside-h517/`.

**Limits.** One run of each, one host, one commit, a scripted model, OpenCode alone (no Pi arm, no run of record, no earlier release given, so the older-store test was not started). The isolation records are of the debug build that the target starts, at the same commit.
