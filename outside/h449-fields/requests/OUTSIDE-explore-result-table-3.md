OUTSIDE explore: result table 3, the four standing means beside the lattice, and each default by what the runs say of it

## What I need

Nothing. This is a part of an outside seat's result table for the lead.

## What I have

Seat h449 (explore, fields; the source's statement O6.5). The build, the switches and the lattices are those of `OUTSIDE-explore-result-table-1.md`; the reductions are those of `OUTSIDE-explore-thirteen-defaults-reduced.md`.

**3.1 The standing comparison's four means on the seat's day inside the window, under the model that searches** (`outside/h419-system/one.sh "$S" oe3-4means --means none,keyed,eidnara,eidnara_off --policy earn`, and the same with `--harness pi`; right answers of 6 at each age; tokens in of the harness's calls).

| harness | means | right, fresh | right, aged | tokens in over the tasks | over the history turns | over the day | against the harness alone |
|---|---|---|---|---|---|---|---|
| OpenCode | none | 3 | 3 | 278,270 | 3,040,431 | 3,318,701 | |
| OpenCode | keyed | 6 | 6 | 574,738 | 3,074,601 | 3,649,339 | +10.0% |
| OpenCode | eidnara | 6 | 6 | 411,092 | 3,538,894 | 3,949,986 | +19.0% |
| OpenCode | eidnara_off | 3 | 3 | 473,589 | 3,291,235 | 3,764,824 | +13.4% |
| Pi | none | 3 | 3 | 135,019 | 1,908,047 | 2,043,066 | |
| Pi | keyed | 6 | 6 | 289,153 | 1,940,533 | 2,229,686 | +9.1% |
| Pi | eidnara | 6 | 6 | 215,996 | 2,316,740 | 2,532,736 | +24.0% |
| Pi | eidnara_off | 3 | 3 | 204,584 | 2,145,977 | 2,350,561 | +15.1% |

A first try of both runs ended at the arm `eidnara_off` ("turn 1:2 offered ... and the inputs state ..."): h419's day stated `eidnara_memory` for that arm, which the default branch of `0c8b9e4804` no longer offers with memory off, as the README's matrix says; the day now states the arm's tools without it.

**3.2 What the arm `eidnara` has over the harness alone, divided.** The standing comparison states one difference; the lattice divides the part of it that the six switches make, and the reduction names the rest.

| harness | right answers over the harness alone | tokens over the day over the harness alone | of which: Eidnara with all six switches off | of which: the six switches, by share (T, W, C, H, B, N) |
|---|---|---|---|---|
| OpenCode | 6 | 631,285 | 411,500 (the arm `000000` reads 3,730,201) | 219,785: 222,672, 192,337, -19,751, -154,257, -24,160, 2,943 |
| Pi | 6 | 489,670 | 206,044 (the arm `000000` reads 2,249,110) | 283,626: 139,979, 169,523, 21,721, -64,815, 17,448, -231 |

In OpenCode the arm with all six switches off reads 12.4 percent more than the harness alone and earns no answer over it: that is the guidance text (`system_prompt_injection.enabled`, 7.9 percent of the arm with all on), the tool `eidnara_note` and what else the plugin puts into a request with the six switches off. The keyed arm gets the same 12 answers for 300,647 tokens fewer than `eidnara` in OpenCode and 303,050 fewer in Pi. With the six defaults off that neither earn an answer nor take tokens off the day (`ds4-abcefm`), OpenCode's arm reads 3,545,584 with 12 of 12, under the keyed arm; Pi's with eight off (`dp4-keep_d`) reads 2,334,502, over it.

**3.3 Each default, by what the runs say of it.** "Share" is the share of right answers with six switches free in the six lattices (oe3, ot3, oe6, pe3, pe6, ow7); "needed" is the reduction's word in its three runs (OpenCode inside the window, Pi inside it, OpenCode past it); tokens are the default's share over the day against the arm with all on (six lattices) or the change when it alone goes off (the reductions).

| default | in a column of the matrix | right answers | tokens | what the runs say |
|---|---|---|---|---|
| `memory.auto_capture` | automatic capture, "on by default" | share 2.67, 2, 2.83, 2.67, 2.92, 6.33; needed in 3 of 3 | share -0.5% to +0.9% | earned in every lattice |
| `memory.auto_promote` | none | needed in 3 of 3 | off: the arm of `memory.auto_capture` off, to the token | one effect with the default above |
| `compaction.enabled` | history editing, "on by default" | share 0, 0, 1.67, 0, 0.92, 0; needed in 1 of 3 (past the window) | share -3.9%, -4.1%, -18.5%, -2.6%, -14.7%, +4.1% | earned answers past the window alone; saves tokens on the seat's day, costs them on the generated day |
| the tool `eidnara_search` | tool access (no key) | share 1.67, 0, 1.83, 1.67, 2.25, 1.33; needed in 3 of 3 | share +2.0% to +10.7% | earned under a model that searches, nothing under the default branch's model; always costs |
| the tool `eidnara_memory` | memory writes (no key) | share 1, 0, 1, 1, 1, 0; needed in 3 of 3 | share +3.1% to +6.7% | earned only together with tool access, and only where a turn writes; always costs |
| `memory.auto_inject.enabled` | none | share 0.67, 2, 0.67, 0.67, 0.75, 2.33; can go in 3 of 3 | share -0.6% to +0.7% | one of two roads for what capture took; one switch off credits it 0 in four lattices |
| `memory.auto_search.enabled` | none | share 0, 0, 0, 0, 0.17, 0; can go in 3 of 3 | share -0.5% to +0.1% | earned a sixth of one answer in one lattice (Pi past the window) |
| `system_prompt_injection.enabled` | none | can go in 3 of 3 | off: -7.9%, 0.0% (Pi), -3.1% | costs in OpenCode, changes nothing in Pi (D9); cannot earn under a scripted model |
| the tool `eidnara_note` | none | can go in 3 of 3 | off: -1.4%, -4.1% (Pi), -0.2% | costs; no turn of the day writes a note |
| `todowrite.enabled` | none | can go in 3 of 3 | off: 0.0%, -2.1% (Pi), 0.0% | costs in Pi, changes nothing in OpenCode |
| `commit_cluster_trigger.enabled`, `temporal_awareness`, `todowrite.overlay` | none | can go in 3 of 3 | off: 0.0% in all three | change nothing that the records hold |

Two lattices were lived after this table was filed (`owe`, a second generated day of tier `xs`, and `ou7`, the generated day of tier `s` whose sessions fold; tables 1 and 2 hold their rows). Their shares of right answers with six switches free: `memory.auto_capture` 5 and 26.33, `compaction.enabled` 0 and 12.33, `eidnara_search` 1 and 10.67, `eidnara_memory` 0 and 0, `memory.auto_inject.enabled` 2 and 6.67, `memory.auto_search.enabled` 0 and 0. On `ou7` history editing takes 23.1 percent of the tokens off the day, and in the 8 arms with capture and the block on and history editing off the block serves 4 stale answers each, of corrections whose replaced statement the kit's scripted extraction does not name (`OUTSIDE-explore-a-day-that-folds.md`).

**3.4 The three figures side by side: the count by carrier, one switch off, the share.** The count is the outside seat h419's prototype, read from the one arm with all on (`bun outside/h419-system/sums.ts <run>`): the right answers with a value, by the parts of the task's request that hold it.

| lattice | the count by carrier in the arm with all on | one off: T, W, C, H | share: T, W, C, H |
|---|---|---|---|
| oe3 | the harness's history 2; the block 4; a search of the written memory 2; a summary 1; the block and a summary 1 | 2, 2, 4, 0 | 1, 1, 4, 0 |
| oe6 | the same: history 2; the block 4; a search of the written memory 2; a summary 1; the block and a summary 1 | 2, 2, 4, 1 | 1.17, 1, 4.17, 1.67 |
| pe3 | history 2; the block 4; a search of the written memory 2; the block and a summary 1; a summary and the hint 1 | 2, 2, 4, 0 | 1, 1, 4, 0 |
| pe6 | history 2; the block 5; a search of the written memory 2; the hint 1 | 2, 2, 4, 1 | 1.33, 1, 4.33, 1.33 |
| ou7 | the block 40; the block and a summary 14; the block and a search of a captured statement 4; history 4 | 0, 0, 34, 4 | 4.33, 0, 38.33, 13.33 |

The count reads the same in OpenCode inside and past the window (`oe3`, `oe6`), where the arm without history editing turns 0 answers and 1 and the share is 0 and 1.67: it sees what a request held and not whether the harness's own history would have held it. On the day that folds it gives a summary 14 answers, each beside the block, where one switch off gives history editing 4 and the share 13.33. What each figure costs on the seat's day in OpenCode: one arm and 102 seconds for the count, five arms and 479 seconds for one switch off, sixteen arms and 1,286 seconds for the shares.

**For the statement O6.5, the cases in which it was not met in these runs.** (a) Of the thirteen defaults, two stand in the matrix with the words "on by default" (`memory.auto_capture`, `compaction.enabled`); the other eleven are on by default too and nine of them stand in no column. (b) `compaction.enabled` earned right answers only where a session outgrows the window (the seat's day past it, the generated day of tier `s`), and there by two scripted peers; on the generated days of tier `xs` it costs 4.1 to 4.5 percent and earns nothing. (c) Tool access and memory writes have a figure of answers only under a model that searches and only jointly for the written memory, and they are the two columns that cost tokens in every lattice. (d) Six defaults (the guidance text, the note tool, the to-do tool in Pi, the commit trigger, the temporal note, the to-do overlay) earned no answer in any run and either cost tokens or change nothing; a scripted model cannot credit any of them, so for these the runs establish a cost and no verdict. (e) The arm with every switch on is beaten in five of eight lattices (table 2.3).

**What a pass here leaves unestablished.** As in tables 1 and 2. The keyed arm's 12 answers are the scripted model's, which calls the keyed search at every task; its figure says nothing of a plain lookup under a live model.
