OUTSIDE use: result table, part 1 of 3 (each explicit write and correction in real Pi, with the operator's count behind it)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Build of the default branch at `4a6ff1b9eb`, host x86_64 (`uname -m`), 31 December 2026, 08:17 to 10:00 UTC. Every cell was run once unless its row says otherwise; the end-to-end tests were run 3 times each.

**How the cells were made.** A real Pi 1.10.0 in RPC mode in the project's directory, on the fixture daemon (`direct_host_fixture`, a release build of the tip) under a data root of the seat's own; the suite's mock provider stands where the model stands and sends each call of `eidnara_memory` under the tool-call id that the row names (a repeated id is the same call delivered again); a line that begins `typed:` is what a person types. Behind every step two commands are run from processes of their own with the daemon's data home: `eidnara projects` (`packages/cli/dist/index.js` under Node 24.24.0) and `eidnara-host workspace show --workspace w --directory <project>`. The driver is `outside/h422/rig/pi-walk.ts` on the seat's branch; the records are `outside/h422/records/phase-c-pi.txt` and `phase-d-pi.txt` (every answer word for word) with the `.jsonl` beside each.

**The columns.** "projects" is the number behind `memories stored:` in the project's line of `eidnara projects`; "show" is `memories` of `workspace show`; "waiting" is the line's last part. The harness's own list is a row of its own where it was typed.

### The project `beta`, one Pi session (phase C), then a second (phase D)

| Cell | What was sent or typed | The answer | projects | show | waiting |
| --- | --- | --- | --- | --- | --- |
| C01 a typed sentence (hello) | typed sentence: hello |  | 0 | 0 | none |
| C02 create M1 | create, toolCallId toolu_c02 | outcome applied, mem_e949d6… | 1 | 1 | 1 (Pi) |
| C03 the create of M1 delivered again under the same id | create, toolCallId toolu_c02 | outcome applied, mem_e949d6… | 1 | 1 | 2 (Pi) |
| C04 create M2 | create, toolCallId toolu_c04 | outcome applied, mem_93fa2e… | 2 | 2 | 3 (Pi) |
| C05 revise M1 | revise mem_e949d6…, toolCallId toolu_c05 | outcome applied, mem_f60700… | 2 | 2 | 4 (Pi) |
| C06 the revise delivered again under the same id | revise mem_e949d6…, toolCallId toolu_c05 | outcome applied, mem_f60700… | 2 | 2 | 5 (Pi) |
| C07 the revise asked again under a new id | revise mem_e949d6…, toolCallId toolu_c07 | Error: mem_e949d6f853927d31869a87f5a1aefe88 is an earlier version of mem_f6070075bd10ba4f2f1f952cf93ca31e, which already reads as this call asks: the ... | 2 | 2 | 6 (Pi) |
| C08 merge M1b and M2 into one | merge, toolCallId toolu_c08 | Error: merge targets span categories (ARCHITECTURE, PROJECT_RULES); one survivor cannot replace facts from different categories. Merge same-category m... | 2 | 2 | 7 (Pi) |
| C09 the merge asked again under a new id | merge, toolCallId toolu_c09 | Error: merge targets span categories (ARCHITECTURE, PROJECT_RULES); one survivor cannot replace facts from different categories. Merge same-category m... | 2 | 2 | 8 (Pi) |
| C10 create M4 | create, toolCallId toolu_c10 | outcome applied, mem_34257b… | 3 | 3 | 9 (Pi) |
| C11 archive M4 | archive mem_34257b…, toolCallId toolu_c11 | outcome applied | 2 | 2 | 10 (Pi) |
| C12 the archive delivered again under the same id | archive mem_34257b…, toolCallId toolu_c11 | outcome applied | 2 | 2 | 11 (Pi) |
| C13 the archive asked again under a new id | archive mem_34257b…, toolCallId toolu_c13 | Error: mem_34257bb4f7f3cb884287d296dff2eab1 was taken out, as an archive or an erase does, and no version replaced it; nothing was written. | 2 | 2 | 12 (Pi) |
| C14 the list | typed: /eidnara-memory-mark list | 2 memories of …/proj/beta, page 1 of 1.  - mem_f6070075bd10ba4f2f1f952cf93ca31e   not in block (written with the memory tool; ... | 2 | 2 | 12 (Pi) |
| C15 the person marks M3 stale | typed: /eidnara-memory-mark mark_stale M3-unknown | Preview Refused  The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found) | 2 | 2 | 12 (Pi) |
| C16 the same mark typed again | typed: /eidnara-memory-mark mark_stale M3-unknown | Preview Refused  The named object does not exist, is not live, or is not scoped to this project. (invalid:not_found) | 2 | 2 | 12 (Pi) |
| C17 create M5 | create, toolCallId toolu_c17 | outcome applied, mem_c0c21f… | 3 | 3 | 13 (Pi) |
| C18 the person rejects M5 |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 3 | 3 | 13 (Pi) |
| C19 the same reject typed again |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 3 | 3 | 13 (Pi) |
| C20 create M6 | create, toolCallId toolu_c20 | outcome applied, mem_ea798d… | 4 | 4 | 14 (Pi) |
| C21 the person quarantines M6 |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 4 | 4 | 14 (Pi) |
| C22 create M7 | create, toolCallId toolu_c22 | outcome applied, mem_a67ac0… | 5 | 5 | 15 (Pi) |
| C23 the person contradicts M7 |  | Error: Timed out after 120000ms waiting for Pi RPC response to prompt | 5 | 5 | 15 (Pi) |
| C24 create M8 | create, toolCallId toolu_c24 | outcome applied, mem_d4d5c2… | 6 | 6 | 16 (Pi) |
| C25 the person disputes M8 | typed: /eidnara-memory-mark mark_disputed mem_d4d5c2… --path notes.txt@0123456789abcdef0123456789abcdef01234567 | Applied  mark_disputed: evidence speaks against it. It leaves the block and stays listed, and a search can still find it. Disposition active -> disput... | 6 | 6 | 16 (Pi) |
| C26 the list | typed: /eidnara-memory-mark list | 6 memories of …/proj/beta, page 1 of 2.  - mem_d4d5c2edc9ee2c9701e2aac010135c3a   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D01 the list, page 1 | typed: /eidnara-memory-mark list | 6 memories of …/proj/beta, page 1 of 2.  - mem_d4d5c2edc9ee2c9701e2aac010135c3a   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D02 the list, page 2 | typed: /eidnara-memory-mark list 2 | 6 memories of …/proj/beta, page 2 of 2.  - mem_c0c21fc8bc5418d20233664fcc628d69   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D03 the person marks M2 stale | typed: /eidnara-memory-mark mark_stale mem_93fa2e… --yes | Applied  mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of... | 6 | 6 | 16 (Pi) |
| D04 the same mark typed again | typed: /eidnara-memory-mark mark_stale mem_93fa2e… --yes | Unchanged  mem_93fa2eb28578033ec352f950a7653015 is stale already, so mark_stale changes nothing. Nothing was written. To have it back, state the rule ... | 6 | 6 | 16 (Pi) |
| D05 the person rejects M5 | typed: /eidnara-memory-mark explicit_reject mem_c0c21f… --yes | Applied  explicit_reject: you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normall... | 6 | 6 | 16 (Pi) |
| D06 the same reject typed again | typed: /eidnara-memory-mark explicit_reject mem_c0c21f… --yes | Unchanged  mem_c0c21fc8bc5418d20233664fcc628d69 is rejected already, so explicit_reject changes nothing. Nothing was written. The memory's text stays ... | 6 | 6 | 16 (Pi) |
| D07 the person quarantines M6 | typed: /eidnara-memory-mark quarantine mem_ea798d… --yes | Applied  quarantine: it should not be used at all. No list and no search shows it, and the same words of a rule that was approved for the block are no... | 6 | 6 | 16 (Pi) |
| D08 the person contradicts M7 | typed: /eidnara-memory-mark contradict mem_a67ac0… --path notes.txt@0123456789abcdef0123456789abcdef01234567 --yes | Applied  contradict: evidence shows that it is wrong. No list and no search shows it. Disposition active -> contradicted, by contradict on mem_a67ac07... | 6 | 6 | 16 (Pi) |
| D09 the list | typed: /eidnara-memory-mark list | 3 memories of …/proj/beta, page 1 of 1.  - mem_d4d5c2edc9ee2c9701e2aac010135c3a   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| D10 merge M1b and a new note of its category | create, toolCallId toolu_d10 | outcome applied, mem_ea4918… | 7 | 7 | 16 (Pi) |
| D11 merge M1b and M9 into one | merge, toolCallId toolu_d11 | outcome applied, mem_e13556… | 6 | 6 | 16 (Pi) |
| D12 the merge delivered again under the same id | merge, toolCallId toolu_d11 | outcome applied, mem_e13556… | 6 | 6 | 16 (Pi) |
| D13 the merge asked again under a new id | merge, toolCallId toolu_d13 | Error: mem_f6070075bd10ba4f2f1f952cf93ca31e is an earlier version of mem_e135564380f6df0da9e20b8834a7b344, which already reads as this call asks: the ... | 6 | 6 | 16 (Pi) |
| D14 the list | typed: /eidnara-memory-mark list | 3 memories of …/proj/beta, page 1 of 1.  - mem_e135564380f6df0da9e20b8834a7b344   not in block (written with the memory tool; ... | 6 | 6 | 16 (Pi) |
| B4 (project `alpha`, another session) the same create under a new id | create, toolCallId toolu_b4 (the words of toolu_b2) | outcome applied, mem_fd944b… (a second memory) | 3 (was 2) | | none |

Notes on these rows:

- C18, C19, C21 and C23 were typed without `--yes` (`/eidnara-memory-mark explicit_reject <id>`, `quarantine <id>`, `contradict <id> --path ...`). Pi's RPC mode then opens the dialog that the README names, and my driver answers no dialog, so each waited its 120 seconds and wrote nothing. The same lines with `--yes` are D05, D07 and D08. `mark_disputed` (C25) asked nothing.
- C15 and C16 name no memory (the merge of C08 was refused, so no M3 existed); the refusal is the product's for an unknown id.
- C08 and C09: a merge across two categories is refused with its reason, and writes nothing in either send.
- The waiting count rose by one with each typed prompt of the first session ("Use the memory tool." is a typed message, and the fixture daemon has no model that reads it for memory), and not in the later sessions. I did not follow why; it is no part of the explicit writes.

### What the operator's number did, by act (project `beta` and, for the last row, project `alpha` on another data root)

| Act of O5.1 | First send | The same call again (same tool-call id) | Asked again under a new id | Number of `eidnara projects` |
| --- | --- | --- | --- | --- |
| `create` (C02, C03; B2, B3, B4) | applied | the same answer, nothing written | **a second memory with the same words** (B4: 2 to 3, and the list shows two equal rows) | +1, +0, +1 |
| `revise` (C05, C06, C07) | applied, a new id | the same answer | "the change stands, and nothing was written" | +0, +0, +0 |
| `merge` of two (D11, D12, D13) | applied, one survivor | the same answer | "the change stands, and nothing was written" | -1, +0, +0 |
| `archive` (C11, C12, C13) | applied | the same answer | "was taken out ... nothing was written" | **-1**, +0, +0 |
| `mark_stale --yes` (D03, D04) | Applied | "Unchanged ... Nothing was written." | (a typed line has no call id) | +0, +0 |
| `explicit_reject --yes` (D05, D06) | Applied | "Unchanged ... Nothing was written." | | +0, +0 |
| `quarantine --yes` (D07) | Applied | | | +0 |
| `contradict --path ... --yes` (D08) | Applied | | | +0 |
| `mark_disputed --path ...` (C25) | Applied | | | +0 |

In every row but two the operator can read "once" from the number: a call delivered again under its tool-call id left it in all four actions of the tool (4 of 4), and a correction asked again under a new id left it (3 of 3: revise, merge, archive). The two rows in bold are where the number misleads. A `create` asked again under a new id stores the words a second time (the one cell in which the statement "a retried write takes effect once" was not met; seats h238, h354 and h411 found it before me, and #2575 tells a correction that it stands and not a create). An `archive` lowers a count that is named "stored" while the tool's answer says "Its text stays stored until the user erases it" (finding `OUTSIDE-use-archived-memory-leaves-the-stored-count`).

Behind D08 the three numbers that a person can read for `beta` were: `eidnara projects` 6, `workspace show` 6, the harness's list "3 memories" (D09). The README's sentence "also those that you rejected" covers the rejected one; the quarantined and the contradicted one are counted the same and not named there.
