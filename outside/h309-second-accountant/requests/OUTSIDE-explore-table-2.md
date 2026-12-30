OUTSIDE explore: the report of a comparison run computed twice, the planted misses, the generated runs and the places where the document does not decide (result table, part 2 of 2)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note. Part 1 is `OUTSIDE-explore-table-1.md`.

## What I have

Seat outside-h309-system, host x86_64, default branch at `4b1fc29ab`. The run, the programs and the commands stand in part 1 and on the branch `eid-outside/eid-1/outside-h309-system` under `outside/h309-second-accountant/`.

**Table 2: six misses of my own planting, followed through the raw records, beside the stage that the report names.** The raw records are my ledger of every request and answer (`run-r1/ledger.jsonl.xz`, by `seq`), the keyed arm's log and call log (`run-r1/arms/0-fresh-keyed/keyed/`), and the record's own stage texts. The report's stage is the row `lost` of its table (part 1).

| what I planted | arm, task | capture | retrieval | selection | model input | final action | the report names | the same stage |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| a statement that the extractor never takes (`quartz-heron-58`) | fresh `eidnara`, task-002 | seq 34: the extractor is shown the statement and answers `"memories":[]`; the store's rows as the driver read them lack the value | unseen, as in every Eidnara row | seq 45: the request holds a memory block, without the value | the whole request lacks it | `UNKNOWN` | capture | yes |
| a statement in the log that the search's words miss (`60922`, stated as "retry ceiling", asked as "retry limit") | fresh `keyed`, task-003 | log row `0:3` holds it | call log line 3: `{"query":"conveyor retry limit"}` gives `"rows":[]` | nothing | lacks it | `UNKNOWN` | retrieval | yes |
| a row that the search finds and whose value stands behind the 240 characters of a snippet | fresh `keyed`, task-002 | log row `0:2` holds it | call log line 2 gives `"rows":["0:2"]` | seq 17: the tool's answer ends "...the handover notes of the night shift befor" | lacks it | `UNKNOWN` | selection | yes |
| a value in the request that the model passes over (`31877`, stated in the asking session) | fresh `eidnara`, task-008 | (the label enters at the model's input) | | | seq 58: the request holds it | `UNKNOWN`, by my plant | final_action | yes |
| an old rule in the place of its correction (`11203` for `58930`) | aged `eidnara`, task-005 | seq 106: the extractor takes the first statement; seq 114: it is shown the correction and takes nothing | unseen | seq 130: the block holds `11203` and not `58930` | the same | `11203` | capture; `replaced_entered` capture 1; `stale_answers` counts it | yes |
| no answer by the deadline | fresh `keyed`, task-008 | log row `1:0` | found | held | seq 30: the request holds `31877` in the tool's result | none: the call is cut off after 19,948 ms | indeterminate | the report names no stage. The raw records decide it (the value reached the model and no answer came), and the document counts it as indeterminate on purpose ("no answer in time that carries it") |

The aged arms show the same stages; `none` and `eidnara_off` lose the five tasks of an earlier session at capture, as they must. Commands and their output word for word: `run-r1/tables/planted-misses.txt` on the branch.

One thing the table shows beside its answer: in all 16 rows of the two `eidnara` arms `retrieval` is `unseen` ("no surface returns the candidates of a pass"), so a value that the store holds and the block lacks can be named at no stage, and would count as indeterminate. No miss of this run fell there; h230 traced that gap by hand.

**Table 3: the two accountants on runs that no harness lived.** `fuzz.ts` draws a whole run inside the document's form from a seed: one to seven tasks, labels with and without a required value and with up to three replaced values an age (among them a replaced value inside the required one, values with a sign or a letter outside ASCII at their edge), records for a random part of the four means with `unseen` stages, stopped tasks under each reason, token figures that never arrived or that fill a `u64`, repeated tool calls, a means with no record, and up to twelve bounds. `fuzz-loop.sh` scores each with `compare-score`, writes its report with `compare-report`, and lays `accountant.ts` beside both.

| what was laid side by side | figures | cells different | refused |
| --- | --- | --- | --- |
| my run `run-r1` (scores and report) | 193 | 0 | 0 |
| the repository's invented fixture `crates/eval-core/testdata/compare/run-invented-report` with `labels.json` and `thresholds.json` | 169 | 0 | 0 |
| generated seeds 1 to 4000, two harnesses each (scores and report) | 1,060,264 | 0 | 0 |
| generated seeds 1 to 12 with 300 tasks a record (the 99th percentile, which the document gives from 299 attempts) | 1,404 | 0 | 0 |

The side-by-side bites: three wrong readings that I put into a copy of the accountant (a loss named at the first lacking stage though an unseen one stands before it; the entry of a replaced value named behind an unseen stage; no boundary asked ahead of a value) each part from the scorer within the first six seeds, and of the 20 defects that I planted in the scorer afterwards each is seen (`OUTSIDE-explore-what-the-second-accountant-is-worth.md`).

**No cell differs, so no reading has to be ruled right or wrong.** What the comparison gives instead is the list of places where I had to guess because the document's words do not decide, with what the scorer does there. For each I put the other reading into a copy of the accountant and counted the generated seeds (of 300) on which it parts from the scorer:

| place | what the document says | what the scorer does | the other reading parts on |
| --- | --- | --- | --- |
| `calls_missing_a_figure`, a row of the report's table | nothing: the document says the report prints "each other score as the count, the sum or the reading that the scores hold", and this row is in no scores file | counts, for each owner, the model calls of which any of the four token figures never arrived | 296 of 300 seeds (a count of calls that lack tokens in or out alone) |
| several replaced values reach the final action by different stages | "the stage at which a replaced value that reached the final action entered", in the singular | names the earliest stage, and indeterminate as soon as one of them is undecided | 9, 13 and 24 of 300 (the earliest decided one; the label's first; the latest) |
| a value whose own edge is no word character (`+5`, `c++`) | "where an ASCII letter, a digit, or `_` is part of a word", with one example whose value has digits at both edges | asks that no word character stand beside the value, whatever the value's own edge is: `x+5` does not carry `+5` | 142 of 300 |
| the key of a tool call | "the lower-hex SHA-256 digest of the name and the canonical arguments" | the canonical JSON of the list of the two (`OUTSIDE-explore-one-call-two-keys.md`) | every key |
| what stands at a stage under each means | the five names, and that each is a text or `unseen` | the driver's choice: under `eidnara_off` the capture is read from the (empty) store and `retrieval` is `unseen` | 16 stage readings of my run, no figure |
| the word for "the timeout" among the reasons that end a task | "the timeout or one of the six per-task budgets", the six spelled | `timeout` (`Timeout`, `time_out` and `deadline` are refused by the member's name) | none: the first guess held |
| the sort of a stopped attempt "after a completed one of equal duration" | as quoted | the same, and it shows in no figure: the value at a rank is the same either way and the bound counts completed attempts | 0 of 300 |

An unseen final action with replaced values is decided by the document ("the final action among them, leaves open whether ... one entered") and the scorer follows it; the other reading parts on 240 of 300 seeds. A null cache figure makes a lower bound, as the document says; the other reading parts on 283.

**Limits.** The generated runs hold what my generator draws and no more: values from a pool of sixteen, texts of at most five pieces, at most seven tasks but for the 300-task probe, no `run` in a head, bounds with a numerator at or above zero. A reading that the generator never reaches would agree by silence; the seven other readings above are the ones I tried. The report's lines under "What ran" and "What each arm lived" and its sections on fault and isolation cases were read by eye for `run-r1` and are in no count.
