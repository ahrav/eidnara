OUTSIDE use: a comparison's report prints the fault registry under "The scores" with a column `runs` and no sentence that the run ran none of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h483 (use, ergonomics; O6.4). Build: `origin/main` at `ef6c644f22`. I read the report as its reader does: the page that the default branch keeps as the step's expected output, `crates/eval-core/testdata/compare/run-invented-report/report.md` (225 lines), beside the code that writes it.

**What I saw.** The report holds this, and nothing else, of the fault cases (lines 193 to 199, under the second-level heading "## The scores", between the last cell's score table and "### Verdicts"):

```
### Fault cases

| case | evidence | runs | exercises | gap | closes |
| --- | --- | --- | --- | --- | --- |
| invented-crash | invented/tests/crash.rs::a_killed_child_recovers | gates | Kills an invented child \| and opens its store again. | - | - |
| invented-crash | invented/tests/crash.rs::a_lost_reply_is_read_back | budget | Loses an invented reply. | - | - |
| invented-replay | - | none | - | No invented test replays a turn. | #0 T0 |
```

1. No sentence says what the table is. The rows are a copy of `crates/eval-core/fault-cases.tsv`, which `packages/e2e-tests/scripts/eval-compare.ts:340` copies from the checkout into the run's directory ahead of the arms, and `crates/eval-core/src/compare_report.rs:652` prints field by field. The run starts none of the named tests; of all 45 rows the run's own records bear on the probe rows alone, through `isolation/`. The page's other sections say such limits in words ("this run does not measure how far two runs of one arm differ", "The step does not measure what an arm did with those inputs"), and "## Limits" has four lines, none on the fault cases. `docs/evaluator.md` says it to the engineer ("`fault-cases.tsv`, a copy of the fault registry", line 5014); the page does not say it to its reader.
2. The column is headed `runs` and holds `gates`, `budget`, `scripted+build`, `scripted` and `none`, in a section of a run's scores, two sections below "## What ran". The registry's head explains the words (`gates`: "a job that gates a pull request, where a changed path starts it"); the page carries no head, so a reader meets `runs: gates` beside each row with nothing that says "in the repository's jobs, not in this run".
3. The table is 45 rows in file order with six fields. It gives no count by case and does not say which of the eight cases has an open gap; at the tip four rows have one (rows 7, 21, 42, 45: `#2150`, `#2285`, `#2381`, `#2381`), and a reader finds them by reading the fifth column of every row.
4. Where the run's directory holds no copy, the section reads "- not stated" and the step ends at status 0 (`compare_report.rs:654`; "the last two may be absent", `docs/evaluator.md` line 5014). A report of record can therefore say nothing of the seven conditions and still carry a gate object, as far as this section goes: the gate's causes for no object are the manifest's kind, the checkout, a short case and a pair that is not whole (`docs/evaluator.md`, "The report of a run"), and the registry is not among them.
5. The run's own arm with Eidnara switched off (`eidnara_off`, landed with #2358) is this run's exercise of the seventh condition. The table's `disabled` rows name four tests and do not name that arm, and the arm's section does not name the case; the page holds both and joins them nowhere.

**Against O6.4.** The report is the one published place where a maintainer who was not in the tree reads "are each exercised". What it prints for that is a file's rows without their head. A reader can take `runs` for what this run did, and cannot tell from the page that a missing or stale copy changes no verdict.

**Where it stands.** `crates/eval-core/src/compare_report.rs:652-662` (the section), `:91-102` (`parse_fault_registry`, which passes over the comment lines), `crates/eval-core/tests/compare_report.rs:652-666` (the test of the section), `packages/e2e-tests/scripts/eval-compare.ts:340-341` (the copy), `docs/evaluator.md:5014,5036`.

**What I would change.** (1) Two sentences under the heading, written by the step: that the rows are the registry of the run's checkout, copied and not run by this run, and what the five words of `runs` mean. (2) One line a case ahead of the table: the case, its rows by `runs` word, and its open gaps with their closers. (3) For a run of record, name an absent registry among the `no_gate` causes, or say on the page that the gate does not look at it. (4) Name the `eidnara_off` arm beside the `disabled` rows where the run has one.

**Added at 23:25 UTC: the step run on this host, behind points 1, 3 and 4.** `target/debug/examples/eval_runner compare-report --run <dir> --scores <file> --out <dir>` over a copy of the tree's sample run of record (`crates/eval-core/testdata/compare/run-invented-report`: `records/`, `isolation/`, its scores), three times:

| the run's directory holds | status | "### Fault cases" in the report | `gate.json`, sha256 |
|---|---|---|---|
| the sample's `fault-cases.tsv` (3 rows) | 0 | the table above; the report is byte for byte the tree's page | `573eb2349c42…` |
| no `fault-cases.tsv` | 0 | `- not stated` | `573eb2349c42…` |
| the tip's `crates/eval-core/fault-cases.tsv` (45 rows) | 0 | 47 table lines, 13,080 bytes, the longest line 518 characters, no line of text ahead of it or behind it | `573eb2349c42…` |

The gate object is the same file in all three: a run of record whose directory holds no registry, or any registry, gets the same object, and its page says "not stated" in the one case. The records: `outside-h483/records/report/` on the seat's branch (`step-with.txt`, `step-without.txt`, `step-tip.txt`, `fault-section-tip.md`, `report-without-registry.md`, `sums.txt`).

**Added at 23:35 UTC: changes (1) and (2) as a prototype, with its page.** On the branch `eid-outside/eid-1/outside-h483-ergonomics` (commit `525e34c17b`, `crates/eval-core/src/compare_report.rs`, its test, the stored page and one sentence of `docs/evaluator.md`) the section opens with one paragraph and one line a case. Over the tip's registry the step now writes, ahead of the 45 rows:

```
These rows are a copy of the fault registry of the run's checkout. This page prints them as they stand and holds no result of the tests that they name, but for the isolation cases below. `runs` says where the repository's jobs run a row, and not what this run ran: `gates` is a job that gates a pull request, `budget` the budgeted step of the campaign job, `scripted+build` the conformance suite on its scripted provider and on a real build, `scripted` that provider alone, and `none` no job.

- crossed-identities: 7 rows (5 gates, 2 scripted+build); 1 open gap, closed by #2150
- access-revoked-during-retrieval: 3 rows (3 gates); no open gap
- stale-updates: 6 rows (2 scripted+build, 2 scripted, 2 gates); no open gap
- crashes: 6 rows (2 budget, 4 gates); 1 open gap, closed by #2285
- cancellation: 7 rows (7 gates); no open gap
- replay: 6 rows (5 gates, 1 scripted+build); no open gap
- disabled: 4 rows (4 gates); no open gap
- adapters-and-old-stores: 6 rows (5 gates, 1 none); 2 open gaps, closed by #2381
```

The gate object is the same file as before (`573eb2349c42…`), and a run without a registry still reads `- not stated`: changes (3) and (4) are not in the prototype. The line of `crashes` shows the closed closer of finding `OUTSIDE-use-row-21-closed-closer` to a reader in one place. Checks run at that commit: `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` (0), `cargo test --locked -p eval-core` (0), `cargo test --locked -p daemon --example eval_runner --all-features` (0, 29 passed, the stored page among them), `bun scripts/check-doc-anchors.ts origin/main` ("no citation fails"). The whole workspace's test shards were not run for it.
