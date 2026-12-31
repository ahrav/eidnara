OUTSIDE explore: result table, part 1 (the runs)

## What I need

Nothing. This is an outside seat's result table for the lead. Part 2 (`OUTSIDE-explore-result-table-2.md`) holds what the runs say for and against the statement, each sentence of the documents they touch, and what is not established.

## What I have

Seat h409 (explore, fields; O3.2), 05:15 to about 09:15 UTC on 31 December, host x86_64. Build: the default branch's tip `3e3647d13c`. Everything was run on the landed scripted provider (`crates/portable-conformance`), the one build that serves `host_references` on the default branch. Branch `eid-outside/eid-1/outside-h409-fields` (its head is named in the result note): `crates/portable-conformance/tests/outside_h409.rs` (ten ignored tests that print lines beginning `H409`) and the second prototype in `crates/portable-conformance/src/scripted.rs` behind `with_fence`. Each table names its test; the command is `cargo test --release --locked -p portable-conformance --test outside_h409 -- --ignored --nocapture <test>`, with the variables a table names in front. Logs: `~/research/outside/` on this host and `outside/h409/` on the branch.

The rules: **landed** (the scripted provider as it stands); **order named** (first prototype, laid over the landed provider in the test file: `changed` and `missing` name the order that stands or stood last, a `retire` carries the host's count, is refused behind a later hand-in and leaves its order also under a key never handed in; the host takes the larger of its count and a named order); **fence** (second prototype, in the scripted provider: the gateway bound last is the one writer of the references of a memory and a principal, and a `write` of the source on a gateway bound ahead of it is `denied`), **at a write** where the last is taken among the gateways that have sent such a `write`, **at the Bind** where it is taken among those whose Bind allows it; **count anew** (a gateway's first hand-in of a key is taken whatever its order).

### A. A host whose count fell back (`h409_count`)

Revision 1 handed in at order `gap + 1`; the count then stands at 1; the record changes to revision 2 with other fields. First answer in every row: `changed(revision 1)`. Find of the old fields' word in every row: revision 1; of the new fields' word: nothing.

| Gap | Sends by the next count (landed) | Sends by doubling (landed) | Sends with the order named | Behind the fence, count anew |
| --- | --- | --- | --- | --- |
| 1 | 2 | 2 | 2 | 1 Bind, 1 send |
| 10 | 11 | 5 | 2 | 1 Bind, 1 send |
| 1,000 | 1,001 | 11 | 2 | 1 Bind, 1 send |
| 1,000,000 | over 200,000 (by the rule 1,000,001) | 21 | 2 | 1 Bind, 1 send |
| 86,400,000 (a day of ms) | over 200,000 (by the rule 86,400,001) | 28 | 2 | 1 Bind, 1 send |
| 31,536,000,000 (a year of ms) | over 200,000 (by the rule 31,536,000,001) | 36 | 2 | 1 Bind, 1 send |

Beside the gap, word for word: new fields at an unchanged revision, landed: `refer(revision 1, order 2, fields 2) -> changed(revision 1)`, Find of the old word `Some(1)`, of the new word `None`. A reader given back: `refer(revision 1, order 2, fields 1) -> missing(); refer(revision 1, order 3, fields 1) -> missing()`, Find `None`. The largest order: after `refer(revision 1, order 9007199254740991, fields 1) -> written` every later `refer` is `changed`, behind a `retire` `missing`, and an order one above is `Refused { refusal: MalformedRequest }`. A new key: `retire(revision 1) -> written; under the key "doc-1.2": refer(revision 2, order 2, fields 2) -> written` (2 sends, no probing). A workspace's delete on the scripted provider (`h409_delete`): `the delete Ok(None); Find Some(1)`.

### B. One process: every schedule of up to five changes (`h409_schedules`, `H409_EVENTS=5`, `H409_FAULTS=1` and `2`)

One key, one reader. A change is a new revision, new fields at the revision, the reader closed, the reader given back, the record deleted, or the host's restart (one a schedule). A fault is a line lost ahead of the store, taken with its answer lost, or held by its gateway (the host binds a new one, and the held line may reach the store at any later point); a fault may also end the host inside its work, which then starts again at once or behind the next change. The host follows the caller's action table, sends a line with no answer again once and decides again behind a refusal at most twice. The three numbers are the schedules that end wrong while the host holds the key as settled: **dead** (a Find names a deleted or closed record), **stale** (it names another revision or other fields), **lost** (it names nothing of an open record). "Known" counts the wrong ends that the host holds as open.

| Rule | Host keeps across its restart | 1 fault: schedules | dead, stale, lost | known | 2 faults: schedules | dead, stale, lost | known |
| --- | --- | --- | --- | --- | --- | --- | --- |
| landed | count and unanswered lines | 15,028 | 0, 0, 51 | 0 | 467,874 | 0, 0, 2,825 | 676 |
| landed | count | 14,762 | 148, 0, 51 | 0 | 445,322 | 3,491, 0, 2,803 | 676 |
| landed | neither | 18,929 | 470, 1,049, 28 | 7,014 | 956,601 | 19,146, 39,227, 1,320 | 479,608 |
| landed | neither, and reads every `changed` as "hand in again" | 22,529 | 470, 235, 10 | 9,758 | 1,347,771 | 20,592, 5,662, 532 | 745,490 |
| order named | count and lines | 15,028 | 0, 0, 0 | 0 | 467,876 | 0, 0, 0 | 676 |
| order named | count | 14,762 | 0, 0, 0 | 0 | 445,251 | 0, 0, 0 | 676 |
| order named | neither | 16,602 | 222, 235, 0 | 0 | 601,960 | 5,526, 5,725, 0 | 868 |
| fence at a write | count and lines | 15,028 | 0, 0, 0 | 0 | 467,876 | 0, 0, 0 | 676 |
| fence at a write | count | 14,762 | 0, 0, 0 | 0 | 444,542 | 0, 0, 0 | 676 |
| fence at a write | neither | 18,929 | 0, 604, 0 | 6,925 | 938,155 | 0, 18,052, 0 | 474,434 |
| fence at a write, count anew | count and lines; count; neither | 15,028; 14,762; 14,762 | 0, 0, 0 each | 0 | 467,876; 444,542; 444,542 | 0, 0, 0 each | 676 each |
| fence at the Bind | count and lines | 15,028 | 0, 0, 0 | 0 | 468,059 | 0, 0, 0 | 2,028 |
| fence at the Bind | count | 14,762 | 0, 0, 0 | 0 | 444,632 | 0, 0, 0 | 2,028 |
| fence at the Bind | neither | 18,929 | 0, 578, 0 | 6,759 | 924,555 | 0, 17,023, 0 | 459,791 |
| fence at the Bind, count anew | count and lines; count; neither | 15,028; 14,762; 14,762 | 0, 0, 0 each | 0 | 468,059; 444,632; 444,632 | 0, 0, 0 each | 2,028 each |

The shortest schedule of each wrong end at the landed rule stands word for word in the findings: lost (3 changes, one held `retire`), dead (2 changes, one held `refer` and the host's end), stale (2 changes, the count begun anew).

The same runs with no line ever held (`H409_HELD=0`: a line with no answer was lost ahead of the store or taken, and the host never leaves a gateway that holds one), at the landed rule: a host that keeps its count ends right in every schedule, also where it loses its unanswered lines (3,652 of 3,652 with one fault; 0 wrong ends that it holds as settled of 29,372 and of 28,872 with two); a host that keeps nothing still ends stale and settled in 176 of 4,034 and 1,420 of 40,842. So at the landed rule every dead and every lost end needs a line that reaches the store late, and the stale ends need a fallen count alone.

### C. One process: schedules drawn at random inside wider bounds (`h409_sampled`)

One line in four faulted. Wrong ends that the host holds as settled (dead, stale, lost), first for eight changes, three faults and two restarts with 1,000,000 schedules a row, then for twelve changes, four faults and three restarts with 3,000,000 a row (`H409_EVENTS=12 H409_FAULTS=4 H409_RESTARTS=3 H409_SAMPLES=3000000`):

| Rule | Keeps count and lines | Keeps count | Keeps neither |
| --- | --- | --- | --- |
| landed | 0, 0, 996; then 0, 0, 2,448 | 970, 0, 999; then 2,114, 0, 2,473 | 514, 8,691, 141; then 305, 4,738, 51 |
| landed, no line ever held (the first bounds) | 0, 0, 0 | 0, 0, 0 | 0, 8,981, 0 |
| order named | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 | 522, 168, 0; then 931, 47, 0 |
| fence at a write | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 | 0, 8,473, 0; then 0, 5,024, 0 |
| fence at a write, count anew | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 |
| fence at the Bind | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 | 0, 8,570, 0; then 0, 5,586, 0 |
| fence at the Bind, count anew | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 | 0, 0, 0; then 0, 0, 0 |

At the landed rule a host that keeps nothing also ends 512,113 of the 1,000,000 and 1,747,874 of the 3,000,000 schedules with no pointer for an open record and knowing it: it has no order that passes.

### D. A host of two processes (`h409_two_processes`)

Two processes with a gateway each; either may do the work behind a change; one fault; one process may stop for good inside its work, and the other goes on at once or at the next change and holds none of its unanswered lines. Every schedule of up to five changes.

| Rule | One count for both: schedules | dead, stale, lost | Binds a schedule | A count each: schedules | dead, stale, lost |
| --- | --- | --- | --- | --- | --- |
| landed | 223,236 | 592, 0, 800 | 3.03 | 322,201 | 1,040, 13,438, 563 |
| order named | 223,236 | 0, 0, 0 | 3.03 | 311,482 | 336, 290, 38 |
| fence at a write | 223,236 | 40, 0, 20 | 4.34 | 322,201 | 0, 12,516, 20 |
| fence at a write, and the process that takes over binds anew | 223,236 | 0, 0, 0 | 4.46 | 322,201 | 0, 12,516, 0 |
| the same, count anew | 223,236 | 0, 0, 0 | 4.46 | 223,236 | 0, 0, 0 |
| fence at the Bind | 223,236 | 0, 0, 0 | 5.10 | 322,201 | 0, 12,683, 0 |
| fence at the Bind, count anew | 223,236 | 0, 0, 0 | 5.10 | 223,236 | 0, 0, 0 |

### E. The landed case files behind the fence (`h409_cases`)

All 134 case files of `fixtures/` and `fixtures-version-2/` on the scripted provider with `write`: 119 pass as landed (the others ask for a capability that this provider's mode does not list).

| Form of the fence | Pass | The case that answers otherwise |
| --- | --- | --- |
| at a write | 119 | none |
| at a write, count anew | 118 | `reference-handed-in-again.json`, step 19: `missing` expected for a hand-in of a retired key at its old order on a gateway bound behind a restart; it answers `written` |
| at the Bind | 118 | `reference-of-its-principal.json`, step 34: `written` expected on the gateway of workspace `p` behind the Bind of a gateway of `p-again` (one project, one principal); it answers `denied` |
| at the Bind, count anew | 117 | both |

The two shortest wrong schedules written as case files of the suite's form with the fence's answers (`outside/h409/cases/`, `h409_case_files`): the loader refuses both at the step that expects `denied` ("no answer to this `write`, which the binding allows, is Denied"), on every provider. The same lines sent by the test itself (`h409_case_lines`): landed answers `written` at that step, and the Find then names the closed record, or nothing of the open one; each form of the fence answers `denied`, and the Find is right. `OUTSIDE-explore-the-fences-denied-is-a-third-cause.md`.

### F. Two gateways of one principal that write in turn (`h409_two_writers`, `h409_fence_is_one_principals`)

Seven hand-ins: gateway 0, 1, 0, 1, 0, then a gateway 2 bound behind both, then 1. Landed: `written` 7 of 7. Fence at a write: `written, written, denied, written, denied, written, denied`. Fence at the Bind: `denied, written, denied, written, denied, written, denied`. A gateway of another principal, or of another workspace, bound later and writing, does not fence the first (`written` 3 of 3); one of the same workspace and principal does (`denied`).

### G. Checked

At the branch's head: `cargo fmt --all -- --check`; `cargo clippy -p portable-conformance --all-targets --all-features --locked -- -D warnings`; `scripts/forbid-comment-markers.sh`; `scripts/forbid-tool-literals.sh`; `cargo test --locked -p portable-conformance` (339 passed, 0 failed, with the fence off, as every landed test runs it). The workspace's two lint gates and the check without default features are named in the result note with their outcome. Each exhaustive table was run twice from the same head with equal counts; the drawn table is equal run to run by its seeds.
