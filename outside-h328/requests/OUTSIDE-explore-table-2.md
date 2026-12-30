OUTSIDE explore: table 2 (each part of the index removed or damaged under the running daemon, the operator's way out, and the waits by store size)

## What I need

Nothing. This is an outside seat's result table for the lead, part 2 of 2.

## What I have

The run, the history and the readers are in `OUTSIDE-explore-table-1.md`. Default branch at `5a867a6f5`, release build, host x86_64; branch `eid-outside/eid-1/outside-h328-system`.

**Table C: one part of the index removed or damaged while the daemon runs.** Each case: 200 filling memories and messages, the operator's rebuild, a probe, the act, then four looks of a search (right behind the act; behind the operator's rebuild; behind a restart; behind a written memory and 9 s), each look three searches (two of the first workspace, one of the second) written as one word where the three agree. In `rm*` the readers of table 1 ask across the act for 7 s; in `dmg-*` there is a look before the act and one 6 s behind it, so six. The index's files at 21 descriptors: `eidnara/lifecycle/generations/<digest>/{manifest.json, search.sqlite, seed-report.json}`, `search-families/<digest>/{bootstrap.json, search/search.sqlite, -shm, -wal, search/<id>.lease}`, `search-lifecycle/{intent.json, replacement/search/<id>.lease}`.

| case | removed or damaged | a search at each look | the status right behind the act | the operator's rebuild | the status at the end |
|---|---|---|---|---|---|
| `rm1` | dir:search-families | family_refused ; no_family ; no_family ; no_family | current, admitted | not current in 20 s | intent, refused:no_family, No such file or directory (os error 2) |
| `rm2` | family:search.sqlite | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm3` | family:search.sqlite-wal | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm4` | family:search.sqlite-shm | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm5` | family:bootstrap.json | family_refused ; no_family ; no_family ; no_family | current, admitted | not current in 20 s | intent, refused:no_family, No such file or directory (os error 2) |
| `rm6` | file:.lease | served ; served ; served ; served | current, admitted | current | current, admitted |
| `rm7` | dir:eidnara/lifecycle/generations | family_refused ; served ; served ; served | current, admitted | current | current, admitted |
| `rm8` | seed:search.sqlite | family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `rm9` | seed:manifest.json | family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `rm10` | seed:seed-report.json | family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `rm11` | file:search-lifecycle/intent.json | served ; served ; no_family ; no_family | intent, admitted, source hold names a consumer that is not registered | refused: not_current | intent, refused:no_family, every episode of the allowance is consumed |
| `rm12` | dir:search-lifecycle | served ; served ; no_family ; no_family | intent, admitted, source hold names a consumer that is not registered | refused: not_current | intent, refused:no_family, every episode of the allowance is consumed |
| `rm13` | dir:search-families + dir:eidnara/lifecycle/generations + dir:search-lifecycle | family_refused ; family_refused ; no_family ; no_family | intent, admitted, source hold names a consumer that is not registered | refused: not_current | intent, refused:no_family, every episode of the allowance is consumed |
| `dmg-damage-flip` | damage flip | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-damage-swap` | damage swap | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-damage-add` | damage add | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-remove-seed-search-sqlite` | seed:search.sqlite | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-remove-seed-manifest-json` | seed:manifest.json | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-remove-seed-seed-report-json` | seed:seed-report.json | served ; family_refused ; family_refused ; served ; served ; served | current, admitted | not current in 20 s | intent, admitted, every episode of the allowance is consumed, lag 2 |
| `dmg-damage-family-flip` | damage family-flip | served ; served ; served ; served ; served ; served | current, admitted | current | current, admitted |

`family:`, `seed:` and `file:` name each file of that name; `damage flip` is one byte of the newest seed's database changed where it lies, `swap` a copy with one other byte renamed into its place, `add` a file put beside it, `family-flip` one byte of the family's own database. In no row did a slice record a rebuild of its own, and in no probe did an answer come back (table 1, table B).

**Table D: the operator's disable and authorized recovery behind six of those states** (`w1` to `w6`).

| case | the state | search before | `search.lifecycle.disable` | `search.lifecycle.recover` | search 40 s behind, and behind a written memory | the record at the end |
|---|---|---|---|---|---|---|
| `w1` | `search-families` removed | `family_refused` | `refused`: `No such file or directory (os error 2)` | `refused`: `the projection gate denied the transition: ClassCoverage evidence is missing` | `recovery_required` | `disabled`, `deregistered: false` |
| `w2` | `bootstrap.json` removed | `family_refused` | `disabled` | `recorded` | `no_family` | `intent`, `did not advance: fresh snapshot 668 exceeds fixed target 666` |
| `w3` | seed flipped, then the operator's rebuild | served | `refused`: `native payload invalid: file hash diverges from the manifest` | `refused`: `ClassCoverage evidence is missing` | `recovery_required` | `disabled`, `deregistered: false` |
| `w4` | `search-lifecycle` removed | served | `refused`: `replacement contract mismatch: selection is unfinished` | `refused`: `replacement contract mismatch: recovery names another selection` | `recovery_required` | `disabled`, `deregistered: false` |
| `w5` | all three directories removed | `family_refused` | `refused`: `selection is unfinished` | `refused`: `recovery names another selection` | `recovery_required` | `disabled`, `deregistered: false` |
| `w6` | the seed's `search.sqlite` removed | `family_refused` | `disabled` | `recorded` | served | `intent`, `every episode of the allowance is consumed`, lag 2 |

**Table E: the waits by store size**, tip against the two prototypes. The rows and their limits are in `OUTSIDE-explore-search-hashes-the-seed.md` and `OUTSIDE-explore-a-rebuild-takes-search-away.md`; in one line each:

| live source descriptors | seed bytes | search p50, 1 reader, tip / prototype | 4 readers, tip / prototype | rebuild | `deadline` across it, tip / both prototypes |
|---|---|---|---|---|---|
| 9,021 | 42,225,664 | 36.5 / 0.7 ms | 84 / 1.5 ms | 5.5 to 6.3 s | 35 of 103 / 0 of 16,820 |
| 30,021 | 137,396,224 | 98.4 / 0.85 ms | 263 / 2.5 ms | 19.9 to 21.0 s | 117 of 163 / 0 of 26,837 (and 4 of 26,428 in a start's first slice) |
| 90,021 | 422,678,528 | 282 / 0.8 ms | 813 / 3.9 ms | 65.9 to 72.4 s | 269 of 301 / 16 of 84,386 (12 in a start's first slice, 4 at the selection) |

Each rebuild also throws the vectors away and writes one embedding job a row anew (3,021 jobs at 3,021 descriptors, done 20 s behind the rebuild at the test engine's 300 jobs a second; h268 measured 27 a second with the real model).

**The suites on the prototypes** (release, `--all-features`, head `e8529bd45`): `search_replacement` 166 passed, 0 failed; `query_route_handler` 16 passed; `projection_admission` 16 passed; `search_seed` 13 passed; `search_lifecycle_owner` 140 passed, 1 failed: `a_pin_waits_for_the_owner_only_within_its_budget`, which asserts that a pin is refused while a slice holds the owner, the wait that the second prototype takes away. The 13 removals of table C run again on both prototypes (`rmp1` to `rmp13`) give rows that are word for word those of the tip, and 0 of 161,236 searches for a text taken out were served.

**What the bet's five expectations came to.** (1) No reader gets a taken-out text back behind a rebuild, none loses a standing one: held (0 served of every search for one, table B; 0 of 81 answers differ behind each rebuild), with one text that the model had as gone and the product keeps, the expired capture. (2) A search waits to its deadline across a build, and the window passes one second at 10,000 rows: held and exceeded, 1.8 s at 3,021 descriptors, 20 s at 30,021, 66 to 79 s at 90,021. (3) An answer that differs only while the rebuild runs, in words that do not name a rebuild: held twice, `deadline` for a search and `stale` and `abstained` for the gated reads. (4) No citation inside a rebuild names evidence that is gone when read: held, 0 of every pair asked. (5) A prototype that serves the family that stood before takes the wait away at an equal answer: held but for the instant of the selection (4 s at 90,021 descriptors) and a start's first slice. Not expected: that a search behind a rebuild pays a hash of the whole seed, which is the larger cost.

**Limits of the whole table.** One host; the handler in the test's process and not the shipped daemon behind its shared-memory transport; a test embedding engine, the lexical lane alone; made-up texts of unique words, so every query has 0 or 1 hit; one run a cell where no pair is shown; the claim consumer driven by hand but in the `claims` runs; no harness, no model, no real clock moved. Not run: `erase_project`, a workspace that no binding reaches, a rebuild under a real model's embedding, `search abandon`, a kill of the process by a signal from outside (the role aborts itself), the damages and the way out on the second prototype.

**Further avenues, one line each.** Each slice of a current family holds the manager 55 to 172 ms, 331 to 499 ms and 883 to 1,228 ms at the three sizes, every 5 s; what it spends them on was not profiled. A start's first search is served 1.0, 2.7 and 8.5 s behind the role's start at the three sizes. `kernel.read` of `auto_inject` itself takes 74, 249 and 857 ms at 3,000, 10,000 and 30,000 memories. The gated read by id answered `stale` in the rig's hand-driven runs from a minute behind a rebuild on, which is the rig's (no claim slice runs there) and shows that a stopped claim runner silences the block for good. A byte flipped in the family's own database is served.
