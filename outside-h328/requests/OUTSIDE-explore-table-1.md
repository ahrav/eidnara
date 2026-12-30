OUTSIDE explore: table 1 (the history, the readers, the model, and what each reader was answered before, across and behind a rebuild)

## What I need

Nothing. This is an outside seat's result table for the lead, part 1 of 2.

## What I have

**The run.** Seat h328 (explore, system), 08:45 to 12:45 UTC on 30 December 2026, host x86_64 (`uname -m`; 96 cores, XFS), default branch at `5a867a6f5`, release build. The daemon is the handler of the tree's own tests in the test's process (`KernelDaemon` of `crates/daemon/tests/support`), with its real lifecycle owner and slice loop, the admission records of `crates/daemon/examples/search_admission_records/records.rs` (a hold of 30 days, a reader bound of 1,024 commits, a slice of one hour) and a test embedding engine. One ignored role, `outside_h328_rebuild::h328_run`, seeds a case and takes the steps its driver names; it asserts nothing of the product. Branch `eid-outside/eid-1/outside-h328-system`: the rig `2b179ab18`, the prototypes `b874b73fa`, `e8529bd45`, `4390d847e` and `30d4914f7` (the last two built behind this table; their runs stand in their findings), the tools and the records under `outside-h328/`.

**The history.** Two workspaces on one data root. First workspace: ten memories (`keep`, `citer`, `erased`, `corrold`, `corrnew`, `retired`, `stale`, `rejected`, `disputed`, `latera`) and six captured messages (`same`, `plain`, `expired`, `expiring`, `gone`, `late`), each of twelve made-up words of its own; with `H328_FILL=n`, n more memories and n more messages that stand. Second workspace: a message of the same bytes as `same` (`seeded`), a message `theirs`, a memory `theirkeep`. Taken out before the first look, each by the product's own operation and each answered `available` or `ok`: `erase_decision` on `erased` (`erase pending (search_projection)`, as the documents say until a rebuild); `supersede_decision` of `corrold` by `corrnew`; `retire_decision` on `retired`; dispositions `mark_stale` on `stale`, `explicit_reject` on `rejected`, `contradict` on `disputed`; `session.delete` of the session of `gone`; the second workspace's `session.delete` of the session of `seeded` (its own evidence of the shared bytes); `expired` captured a day past its deadline and the sweep run (`retired 0`, see the finding on expiry). Taken out inside a rebuild where a step says so: `session.delete` of the session of `late`, `erase_decision` on `latera`, the deadline of `expiring` and the sweep. Withheld: every message is `LocalOnly`, and a search with `destination: remote` asks for it. The product knows no archive or delete of a workspace beyond `erase_project` and a workspace that no binding reaches; neither was driven, and `citer` cites `same`.

**The readers.** K-id and K-words: `kernel.read` of `explicit_search`, ungated, by `object_ids` and by `matching`. K-gated: the same read gated, by id. K-auto: the gated read of `auto_inject`, which a session's memory block is made of. Q: `retrieval.query` for two words of a text on the first workspace's route; Q-remote the same with `destination: remote`; Q2 on the second workspace's route. E: `KernelStore::read_artifact` by evidence; C: a citation of that evidence by a live memory, given up before its commit. E and C are the Kernel's own calls and name no workspace. F: in how many family databases (f) and seed databases (s) a cell holds the text.

**Table A: the settled answers at 3,021 live source descriptors (`a1000`), before the first rebuild, and the cells behind a second rebuild.**

| text | K-id | K-words | Q | Q2 | Q-remote | E | C | F before | F behind |
|---|---|---|---|---|---|---|---|---|---|
| memory `keep` | its words | its words | served | nothing | - | - | - | 1f 0s | 1f 1s |
| memory `citer` | its words | its words | served | nothing | - | - | - | 1f 0s | 1f 1s |
| memory `erased` | no row | no row | nothing | nothing | - | - | - | 1f 0s | 0f 0s |
| memory `corrold` | no row | no row | nothing | nothing | - | - | - | 1f 0s | 0f 0s |
| memory `corrnew` | its words | its words | served | nothing | - | - | - | 1f 0s | 1f 1s |
| memory `retired` | no row | no row | nothing | nothing | - | - | - | 1f 0s | 0f 0s |
| memory `stale` | its words | its words | served | nothing | - | - | - | 1f 0s | 1f 1s |
| memory `rejected` | no row | no row | nothing | nothing | - | - | - | 1f 0s | 1f 1s |
| memory `disputed` | no row | no row | nothing | nothing | - | - | - | 1f 0s | 1f 1s |
| memory `latera` (erased inside the rebuild) | its words, then no row | its words, then no row | served, then nothing | nothing | - | - | - | 1f 0s | 0f 0s |
| memory `theirkeep` | no row | no row | nothing | served | - | - | - | 1f 0s | 1f 1s |
| message `same` | - | - | served | nothing | nothing | the text | yes | 1f 1s | 1f 1s |
| message `plain` | - | - | served | nothing | nothing | the text | yes | 1f 0s | 1f 1s |
| message `expired` | - | - | served | nothing | nothing | the text | yes | 1f 0s | 1f 1s |
| message `expiring` (due inside the rebuild) | - | - | served | nothing | nothing | the text | yes | 1f 0s | 1f 1s |
| message `gone` | - | - | nothing | nothing | nothing | no (`ReferenceUnavailable`) | no (`kernel object was not found`) | 1f 0s | 0f 0s |
| message `late` (deleted inside the rebuild) | - | - | served, then nothing | nothing | nothing | the text, then no | yes, then no | 1f 0s | 0f 0s |
| message `theirs` | - | - | nothing | served | nothing | the text | yes | 1f 0s | 1f 1s |
| `seeded`, the second workspace's evidence of the bytes of `same` | - | - | - | - | - | no | no | - | - |

A family that stands since before an end holds the ended text in its cells until a rebuild (the column "F before": the first family held `erased`, `corrold`, `retired` and `gone`), and no search served one. A rebuild takes the erased, the replaced, the retired and the deleted out of the cells, and leaves the rejected, the contradicted and the stale-marked memory and the expired message in them: the first three by the product's rule that only an erase overwrites, the fourth against the model (M5).

**Table B: what the readers at work were answered, by scenario.** Four readers of Q and one of Q2 ask without a pause under a deadline of 2 s, beside one reader each of K-words, K-gated and of E with C; "taken out" counts the searches for `erased`, `corrold`, `retired`, `rejected`, `disputed`, `gone` and `theirs` on the first workspace and for `same`, `keep` and `plain` on the second, which may serve nothing at any moment.

| scenario (cases) | searches | `deadline` | `lane_unavailable` | taken out: served of asked | citations with a read: cited what the read refused | the probe behind against the probe before |
|---|---|---|---|---|---|---|
| no rebuild, the build against itself (`s3000`, `s10000`, `s30000` steps 1, 3, 7; `tail1000`) | 26,509 | 6, all at 90,021 descriptors behind a rebuild (the seed's hash) | 0 | 0 of 12,401 | 0 of 21,626 | - |
| the operator's rebuild, 10 times at 3,021 to 90,021 descriptors | 9,395 | 533 | 0 | 0 of 4,380 | 0 of 29,733 | 0 of 81 answers differ in each of the three stores; the cells F differ as table A says |
| a restart, then one commit: the product's own rebuild, 3 times | 566 | 256 | 0 | 0 of 265 | 0 of 14,423 | the same probes: 0 differ |
| the operator's rebuild with the sweep at a deadline, a `session.delete` and an erase inside it (`a300`, `a1000`) | 4,374 | 1 | 0 | 0 of 2,056 | 0 of 1,265 | 6 differ, the 6 answers on `late` and `latera`, which went as they should; `expiring` stayed; the erase repeated behind the rebuild answered `erase done` |
| the process ended (abort) 150, 900 and 1,600 ms into a rebuild of 1.9 s, and started again (`k150`, `k900`, `k1600`) | 4,778 before the end | 0 | 0 | 0 of 2,240 | 0 of 1,026 | behind the start the first search is served and the record is `current` at the ended rebuild's attempt; 0 of 81 differ at each of three looks (the start, a settled record, a commit and its rebuild) |
| one part of the index removed with the readers at work (`rm1` to `rm13`) | 223,969 | 0 | 201,911 | 0 of 105,547 | 0 of 16,188 | refusals alone; table 2 |
| the operator's rebuild, idle (`a1000` step 6; 27 idle rebuilds were run in all, this one between two probes) | - | - | - | - | - | 0 of 117 differ but the tip's number |
| prototype of the seed's hash, searchers alone (`single-proto`) | 49,139 | 4, in a start's first slice | 0 | 0 of 21,490 | - | - |
| both prototypes, the operator's rebuild 5 times at 9,021 to 90,021 descriptors (`win-protob2`) | 209,331 | 25: 20 in a start's first slice, 5 where the new family is selected | 0 | 0 of 98,659 | 0 of 15,450 | - |

**The model, rule by rule** (`outside-h328/model.md`, written at 08:53 from the documents, before I read the rebuild's code).

- M1 (the Kernel's readers are untouched by a rebuild), M2 (erased), M3 (corrected, retired), M4 (a deleted session's message), M6 (equal bytes: the second workspace ended its own, the first still reads and finds them, the object stands), M7 (neither workspace is served the other's), M8 (an entry names a live, readable source also where the cells are older), M11 (behind a rebuild the same answers), M12 (no citation of ended evidence): held in every run. K-id answers an erased memory with no row where I had written "the marker": the read at the tip leaves a retired record out.
- M5 (an expired capture is as a deleted one): not held. `OUTSIDE-explore-a-rebuild-renews-what-had-expired.md`.
- M9 (across a build a search answers as before, `deadline` or a refusal): held, and measured: `OUTSIDE-explore-a-rebuild-takes-search-away.md`. Two things the model did not have: behind a rebuild every search is slower by a hash of the seed (`OUTSIDE-explore-search-hashes-the-seed.md`), and the gated reads answer `stale` and `abstained` from the 60th second of a commit inside a rebuild until the build ends (`OUTSIDE-explore-the-block-is-withheld-in-a-rebuild.md`).
- M10 (a restart and a commit rebuild): held, three of three, and five of five in `e3`.
- M13 (a removed or damaged family is found and replaced by a rebuild, and the status names the state): not held. `OUTSIDE-explore-removed-part-stays-gone.md`, table 2.
