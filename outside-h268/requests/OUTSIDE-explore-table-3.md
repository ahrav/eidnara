OUTSIDE explore: table, part 3 of 3: the plugins' and the launcher's derived files, the counts against the bet, and the limits

## What I need

Nothing. This is an outside seat's result table for the lead; parts 1 and 2 are `OUTSIDE-explore-table-1.md` and `OUTSIDE-explore-table-2.md`.

## What I have

Seat h268, build, week and labs as in part 1.

**Table D: what the plugins keep themselves** (fixture host, copies of the week's root).

| # | derived thing | where it lies | lab | built again by what, and when | surfaces behind its loss | named in a document |
|---|---|---|---|---|---|---|
| D1 | OpenCode's model limits as the plugin saved them | `eidnara/context/model-context-limits/opencode-<hash>.json`, 24 KB | `p01` | by the OpenCode plugin at its next provider answer (it stands again at the lab's end) | as before | no |
| D2 | the plugin's port file for OpenCode's terminal | `eidnara/context/rpc/<hash>/port-<pid>-<id>.json` | `p02` | at the plugin's load | as before | no |
| D3 | Pi's notes of where each session's file lies | `eidnara/context/opened-pi/<hash>-<hash>.json`, 7 files | `p03` | at a turn's end, for the session that has the turn (3 at the lab's end, for the readers' sessions; none again for the week's 7) | as before on every surface I read; by the plugin's code these notes are what `/eidnara-forget` knows a deleted session by, and I did not run that command | no |
| D4 | the plugins' logs and temporary directories | `$TMPDIR/eidnara-<uid>/<harness>/` | all | every lab ran in a temporary directory of its own, so they were thrown away in all of them | none depends on them | README |
| D5 | the fold in Pi's own session file | | | not there in this week: P1's file holds 61 messages and no `compaction` or `eidnara-*` entry; the fold stands in the daemon's store alone | | README ("which on Pi hold the folds too") |
| D6 | the block as an open session was last sent it, kept by the OpenCode plugin in its process | in memory (`RetainedOutputs`, `transform-session-client.ts`) | `ret1`, `ret2`, `ret3` | replaced at each pass that succeeds; served again as it is at each pass that fails | a memory erased between the last good pass and a failed one is sent to the model again: once with the daemon away (2 of 2 runs), four times of four on a damaged Memory Store; Pi serves no block on a failed pass | README, for a refused session alone |

**Table E: what the launcher keeps** (the product's own daemon, `eidnara-host start` of the built payload; 8 roots, `lab/run-stage.sh`, `evidence/staged-payload/stage-g<NN>.txt`; the control's second start took 0.34 s, a copy's first start 10.4 to 11.9 s, which is the staging of 671 MB).

| # | derived thing | where it lies | lab | built again by what, and when | what the person is told |
|---|---|---|---|---|---|
| E1 | the launcher's selection file | `eidnara/lifecycle/current-profile.json`, 89 bytes | `g01` | at the next start (2.7 s) | `"ok":true ... "healthy"` |
| E2 | the receipt that the staged payload was checked | `eidnara/lifecycle/generation-checks/<digest>.v1`, 81 bytes | `g02` | at the next start, by checking again (1.4 s) | healthy |
| E3 | the staged payload: `eidnara-host`, the embedding model, ONNX Runtime, the addon | `eidnara/lifecycle/generations/<digest>/payload/`, 671 MB | `g03` | at the next start, from the install's payload (6.8 s) | healthy |
| E4 | one byte of the staged model changed, the receipt standing | `.../payload/model/gte-modernbert-base-f32/model.onnx` | `g04` | not at that start (0.35 s, healthy): the model's load refuses it 5 s later, the receipt is withdrawn, and the start after that one stages the payload again (3.4 s; search admitted) | the daemon's log alone: "the search model could not be loaded: artifact hash mismatch: model.onnx; search continues by words. Close the harnesses and stop the daemon before starting with an intact payload."; `status` reads healthy, `search status` `lane_not_ready` ... `disabled` |
| E5 | the same with the receipt removed (`g05`), the model cut to 0 bytes (`g06`), one byte of `tokenizer.json` changed (`g07`) | | | found at the start and staged again (7.6, 6.8, 7.9 s) | healthy |

Locks and leases (`.eidnara-coordination/*.lock`, 11 `*.lease` files; labs `o01`, `o02`): made again at the start; as before.

**The counts.**

- Derived things named and thrown away: 33 (9 of the search projection, 9 tables or groups of the Memory Store, 7 of the Kernel store, 3 of the plugins, 3 of the launcher, the locks and the leases), in 48 copy labs, and 12 kinds of damage beside them.
- Made again by the product with every surface as before: 16 (A1; B1, B4, B5, B6, B7, B9; C1; D1, D2, D3; E1, E2, E3; locks; leases), most of them only for what a later request touches.
- Not made again, with no surface that I read changed: 2 (B8, C2).
- Made again with a change that a caller sees on the way: 3 (A2 the vectors; B2 the summaries, at the next fold; B3 the tags, under other numbers).
- Never made again by the product itself, with a surface changed: 7 (the family's certificate, the lifecycle record, the selection file, the seed, the Kernel's registration of the search consumer, the artifact objects, the admission decisions), and the family itself where its file or its directory is gone and not damaged. For the six of the search and for C4 `search status` carries the line, and in all but A11 the agent's tool says in its answer that the ranking is off; for C5 nothing says anything.
- Could not be thrown away: 3 (C3: the Kernel's own triggers refuse). Not a test of the product: 1 (A12). No thing to build: 1 (A13, what a rebuild leaves).
- A deleted, corrected or erased text that came back behind a rebuild: 0. In 112 stopped roots the rows that `kernel.read` serves held 0 of the 5 erased values, 0 of the 10 corrected rules' old values and 0 of project B's (65 rows with a decision in each root but the two whose Kernel gave none, 63 where my own lab erased one more). In 101 readers' passes, 0 of 909 answers to a search for such a value returned a rule that holds it. The rebuilt family holds an erased value where the erase's own answer says it stays, in the captured source lines (for `dravenquil`: 3 `messages` rows and 1 `raw_tool_spans` row before the rebuild and the same classes after it), and in no claim. The one road I found by which an erased text is sent again is no rebuild: the OpenCode plugin's retained block on a pass that fails (D6).
- A rebuild that read a source which was taken away: 0. The handbook file that was removed from the project is read by no rebuild (the family of this week holds no `repository_documents` row); the tool result that quoted it is indexed again from the Kernel's artifact object. The deleted session's uncited typed line is in no rebuilt family (`yoldrami`: 0 payloads).
- An order, an id or a count that a caller holds, changed by a rebuild: the tag numbers (B3), and nothing else that I read: the keys, the revisions and the order of 34 Finds and the 25 list answers were equal in every lab in which they answered at all. The family's digest, its consumer id and its attempt id change at every start; `search status` shows them and no reader holds them.
- A start that takes minutes with no line: none. 0.73 to 0.82 s on the fixture host in 113 first starts and 0.25 to 0.27 s in the second starts of the labs in place; on the product's own daemon 0.34 s, 10.4 to 11.9 s for a copy's first start and 1.4 to 7.9 s where something had to be staged again, each with no line until the command's answer.
- Derived files that no document names (README and `docs/*.md`; grep counts of 0): `bootstrap.json`, `search-profile.json`, `seed-report.json`, `generation-checks`, `model-context-limits`, `opened-pi`, the `rpc` port file, the `alignment_projection` tables, and the lease directories that each rebuild leaves (A13).

**The bet's five expectations.** (1) Twelve or more derived things, two in no document: held, 33 and 9. (2) At least two never built again, leaving a surface empty or shorter with no word: half. Seven things and the missing family are never built again by the product itself, and for all but one of them the status or the tool says that the ranking is off; one (C5) empties every surface with no word; the fold's summaries, which I had expected among them, come back at the next fold. (3) No rebuild brings back a corrected, superseded, erased or deleted text, and none reads the source taken away: held for every rebuild, 0 and 0; beside it, an erased memory is sent again from the OpenCode plugin's retained block when a pass fails (D6), which is no rebuild and was not in my bet. (4) A rebuild changes an order, an id or a count that a caller holds: held for the tag numbers, refuted for the search rebuild I had named (Find's keys, revisions and order are equal). (5) No start over a minute without a line: held.

**Findings filed from the table.** `OUTSIDE-explore-one-missing-search-file.md` with its two addenda and `OUTSIDE-explore-search-files-prototype.md` (A3 to A11); `OUTSIDE-explore-vectors-thrown-away-at-every-start.md` (A2); `OUTSIDE-explore-memory-store-is-not-looked-at.md` (B2, B3, B10, B11, C5, C6 side by side); `OUTSIDE-explore-erased-rule-in-the-retained-block.md` (D6).

**Limits.** One run a lab; one week of one size (455 commits, 34 memories, 326 search rows); the widest configuration (search index admitted, store of sources and session review on), which a standard installation does not run: there the whole of table A is absent. The fixture host stood in for the installed daemon in 117 labs; 28 roots ran on the product's own daemon with no session. The scripted model words nothing as a real one would: the summaries of B2 came back equal because the script is deterministic. OpenCode's notices to a person were not recorded (my driver speaks to its server), so "no word" in an OpenCode cell means the request and the daemon's log. The clock was not moved: no deadline of 4 hours or 30 days ran out. Removals were made with the daemon stopped; none under a running daemon.

**Avenues, one line each.** The Kernel's `outbox` and `outbox_consumers` against a restored copy of the search files (A11 with A10: which of the two sides is the registration's owner). `eidnara-host search disable` answered `refused` with exit 1 in 7 of 7 runs, and in 6 of them the record read `disabled` right after (`lab-opctl/out/20.ts.json` and the six `lab-ops*`). The list's sentence "Whether each of these finds room in the block cannot be told now." came in 55 of 101 readers' passes and not in the others, on equal stores. A second fold replaced the first fold's summaries in the request by "Messages 1-36 have no summary here." in the control `rfc` (a 30,000-token window of the lab; not followed).
