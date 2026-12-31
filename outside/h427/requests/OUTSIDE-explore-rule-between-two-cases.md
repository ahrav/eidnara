OUTSIDE explore: a rule between two cases' answers fails whichever case ran later, and no case alone; prototype, the run names both cases and every case keeps its verdict

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h427 (explore, fields), for the source's statement O4.4; the second half of the bet (the arrangements over planted faults). Host x86_64, default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`, branch `eid-outside/eid-1/outside-h427-fields` at `8ad5c20312`.

**The rules.** Four checks of `crates/portable-conformance/src/suite.rs` hold an answer to an answer of an earlier case of the same run: a handle is issued once in a run (`issued_handles`), a `work_id` once (`issued_work`), a retention class is a constant of the build (`classes`), and the further operations of `memory` are listed alike for every binding (`further`). A linker has the same kind of rule, one definition for a name across all units; it reports a break as the pair of units that disagree. The suite reports it as a failed step of the case that came later.

**What I saw**, on the scripted provider that passes every case (`ScriptedProvider::optional_operations().with_write()`) with one planted fault each, a rule of the build that reads the request alone, so the same build stands behind every arrangement. Each arrangement on a fresh provider; 20 random orders and 20 random halves.

Fault A, the handles are numbered from one in each store (the contract: "A provider draws a handle's 256 bits from the operating system's random source, independent of Bind's inputs", `docs/portable-contract.md`). Failed cases under `run`:

| directory | whole | reverse | 20 orders | the shared files as a set | every file alone |
|---|---|---|---|---|---|
| `fixtures` (51) | 49 | 49, of other files: 2 verdicts moved | 49 each, 40 verdicts moved | 5 of 6 | **0 of 51** |
| `fixtures-version-2` (83) | 82 | 82, 2 moved | 82 each, 38 moved | 4 of 5 | **0 of 83** |

Of the files with an accepted Bind, the one that passes is the one that ran first; every other reads `{"result":"fail","step":2,"reason":"the binding's handle is one an earlier Bind of the run issued"}` (the step differs by file). A host that runs the files one at a time sees 134 passes over a build that breaks the contract's sentence.

Fault B, the build lists a further operation of `memory` (`write`, `capture`, ...) only where the Bind's `operations` name it. Failed cases of `fixtures-version-2` under `run`:

| whole | reverse | 20 orders | 20 halves | the shared files as a set | every file alone |
|---|---|---|---|---|---|
| 44 | 59 (63 of 83 verdicts are not the whole run's) | 44 to 76 (361 of 1,660 not the whole run's) | 15 to 36 | **0 of 5, and the run passes** | 12 |

The twelve that fail alone hold two bindings that allow different operations (`capture-before-bind.json`, `capture-of-an-alias-binding.json`, `capture-offer-twice.json`, `reference-forms-of-each-source.json`, `reference-under-a-scan-bound.json`, `write-again-put.json`, `write-behind-an-end.json`, `write-correct.json`, `write-of-a-key-out-of-reach.json`, `write-of-memory-not-listed.json`, `write-put.json`, `write-retire.json`). Every other failure is a case whose bindings agree among themselves and differ from the binding of whichever case ran first. `fixtures` shows nothing of fault B in any arrangement: each of its Binds allows the same two operations.

**A report's bytes, by the way.** The reason of that rule prints two `HashSet`s, so the same run twice on the same provider wrote other bytes (1 of 83 verdicts; the reports' SHA-256 `eddfdbcc...` and `7b92024b...`):

    ...and this one lists {Select, Summarize, Edit, Write}, not the run's first {}
    ...and this one lists {Edit, Write, Select, Summarize}, not the run's first {}

A digest over a report, or a comparison of two reports as text, parts on it. On the branch the reason prints the words in their order (`in_one_order`), and the run twice is the same bytes; this is the one change that `run` itself takes.

**The prototype** (`run_asking`, beside the question about versions of the request `OUTSIDE-explore-prototype-run-asks-versions`; `run` is as it was but for the text above). `Run::between(first, later, rule)`: an answer that breaks one of the four rules against an answer of the same case fails that case as before; against an answer of another case it fails the run and no case, stands in the report's new member `across_cases` with both cases' names and the rule, and the later case goes on and is judged by its own answers. `passed` asks for an empty `across_cases`; the member is absent from the JSON where it is empty.

| | `run` | `run_asking` |
|---|---|---|
| fault A, failed cases: whole / reverse / 20 orders / alone, `fixtures` | 49 / 49 / 49 each / 0 | 0 / 0 / 0 / 0, and the run fails in each but alone |
| fault A, verdicts not the whole run's: reverse, orders, halves, shared, alone | 2 + 40 + 12 + 1 + 49 of 1,628 (`fixtures`); 2 + 38 + 10 + 1 + 82 of 2,651 (version 2) | 0 of 1,628; 0 of 2,651 |
| fault B, failed cases of version 2: whole / reverse / 20 orders / alone | 44 / 59 / 44 to 76 / 12 | 12 / 12 / 12 each / 12, the same twelve |
| fault B, verdicts not the whole run's: reverse, orders, halves, shared, alone | 63 + 361 + 23 + 0 + 32 of 2,651 | 0 of 2,651 |
| fault B, runs that pass: whole / reverse / 20 orders / 20 halves / shared | 0 / 0 / 0 / 0 / 1 | 0 / 0 / 0 / 0 / 1 |
| what the report says of fault B | 44 failed steps, each "not the run's first {}" | 12 failed cases and 44 entries, each `{"first": <the case that ran first>, "later": <the case>, "rule": "...this one lists {Write}, not the run's first {}"}` |
| the whole run twice, fault B, byte for byte | other bytes | the same bytes |
| `cargo test --locked -p portable-conformance --no-fail-fast` | passes | passes (17 test programs) |

So under the prototype a case's verdict is the same in every order, half and alone under both faults, and the run still fails wherever two cases of it show the fault.

**What stays as it is, and what no change of this kind cures.** One file alone cannot show a rule between two files: fault A alone passes 134 of 134 under both. The five shared files of version 2 as a set do not show fault B under either, since their Binds all allow the same operations; a joint result on the shared cases alone holds a build to less than the directory does. A run in shards would have to hold the four rules across its shards, and a report carries none of what that needs (no handle, no class, no listing), so today shards can agree on verdicts (measured: `OUTSIDE-explore-result-table`) and cannot rebuild the directory's verdict on these rules.

**Limits.** The two faults are planted by me on the scripted provider; the tip's real build and the pinned build show neither (every arrangement of both directories gave the whole run's verdicts). `across_cases` holds one entry for each pair and rule, 81 for fault A on `fixtures`; a ticket may want the first pair of each rule and a count. Not run: the prototype through `ThroughClient` and `ThroughProgram`, and a planted fault of `issued_work` or `classes` (the same code path, `between`).

**The command** (4.9 s in release; `H427_RUN=asking` in front for the prototype's column):

    H427_OUT=<dir> H427_PHASE=planted cargo test --locked --release -p portable-conformance --test outside_h427 -- --exact a_fault_between_two_bindings_by_the_arrangement_that_shows_it

The records: `~/research/outside/planted-run/` (the default branch's suite: `planted-table.tsv`, `planted-bytes.tsv`, `planted-failures.tsv`, the two reports that differ), `planted-run-asking/` (the prototype, with each whole run's report and its `across_cases`), `planted-run-one-order/`.

**Added at 11:38 UTC: a fourth planted fault found a hole in this prototype, and the branch closes it (`0fe9c0c84b`).** Fault D, the build lists `write` of `memory` under version 2 alone, so a binding of version 1 and one of version 2 are listed differently, also inside one case. Version 2's 83 files, failed cases:

| function | whole | reverse | 20 orders | 20 halves | shared files as a set | every file alone | verdicts not the whole run's |
|---|---|---|---|---|---|---|---|
| `run` | 12 | 12 | 12 to 78 | 2 to 39 | 1 of 5 | 7 | 459 of 2,651 |
| `run_asking` as this request describes it (`8ad5c20312`) | 1 | 0 | 0 to 1 | 0 to 1 | 0 of 5 | 7 | **33 of 2,651** |
| `run_asking` at `0fe9c0c84b` | 7 | 7 | 7 each | 0 to 5 | 1 of 5 | 7, the same seven | 0 of 2,651 |

The hole: `between` took a break against the run's first binding as a matter between two cases whenever another case had drawn that first binding, also where the case's own two bindings disagreed; such a case failed alone and passed in company. At `0fe9c0c84b` the case's own first listing of `memory`'s further operations and its own first retention class of a source hold each later binding of the case first (a failed step of that case, "...not the case's first ..."), and the run's rule between two cases stands behind that. Faults A, B and C give the tables above unchanged, `run` gives the same table as before for all four faults, the crate's tests pass, and the three studies of the healthy providers under `run_asking`, run once more at this commit, gave 0 verdicts that differ and the whole directories' reports in the bytes of `run` (25 of 25). What this shows of the method: a planted fault of each rule in each shape (inside a case, between two cases) is what a ticket's tests should hold, and `issued_work` still has none of mine.

**Added at 11:52 UTC: a fifth planted fault, the same hole for handles, closed at `83374e8b70`.** Fault E, the build makes a handle from the Bind's principal, so two bindings of one principal hold one handle inside a case and across cases. Failed cases, `fixtures` (51) and `fixtures-version-2` (83):

| function | whole | reverse | 20 orders | every file alone | verdicts not the whole run's |
|---|---|---|---|---|---|
| `run` | 49 and 82 | 49 and 82 | 49 to 50 and 81 to 83 | 22 and 53 | 79 of 1,628 and 71 of 2,651 |
| `run_asking` at `0fe9c0c84b` | 3 and 7 | 4 and 6 | 3 to 5 and 6 to 9 | 22 and 53 | **76 of 1,628 and 104 of 2,651** |
| `run_asking` at `83374e8b70` | 22 and 53 | 22 and 53 | 22 each and 53 each | 22 and 53, the same files | 0 and 0 |

At `83374e8b70` a case's own handles and work ids are kept beside the run's, and one drawn twice inside the case fails that case whichever case drew it first. Over the five planted faults under `run_asking` 0 of 22,065 verdicts are now not the whole run's, `run` gives the same tables as before, and the crate's tests pass. So the rule a ticket would hold is the one the two holes taught: each of the four rules is checked twice, inside the case against the case's own first answer (a failed step of the case) and across cases against the run's first (the run's finding, both cases named), and a planted fault of each rule in each shape belongs to its tests. `issued_work` and `classes` have the code and no planted fault of mine.

**Added at 12:04 UTC: the two rules that had no planted fault of mine now have three, and the prototype at `83374e8b70` holds them.** F, the work ids are numbered from one in each store; G, every lease has one work id; H, the retention class of `memory` is named only where the Bind names one source. Version 2's 83 files (the release's 51 lease no work and name no class: nothing fails there):

| fault | function | whole | reverse | 20 orders | every file alone | verdicts not the whole run's |
|---|---|---|---|---|---|---|
| F | `run` | 5 | 5 | 5 each | 0 | 53 of 2,651 |
| F | `run_asking` | 0, run fails | 0 | 0 | 0 | 0 |
| G | `run` | 5 | 6 | 5 to 6 | 1 | 49 of 2,651 |
| G | `run_asking` | 1 | 1 | 1 each | 1, the same | 0 |
| H | `run` | 61 | 28 | 28 to 61 | 11 | 918 of 2,651 |
| H | `run_asking` | 11 | 11 | 11 each | 11, the same | 0 |

Over the eight planted faults and both directories, under `run_asking` 0 of 35,304 verdicts are not the whole run's (`~/research/outside/planted-eight-faults-run-asking/planted-table.tsv`); the test `run_asking_gives_a_file_one_verdict_in_every_company_under_each_planted_fault` holds that for the directory's order, the reverse order and every file alone, and five mutants of the prototype each fail one of its three tests.
