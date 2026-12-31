OUTSIDE explore: result table, part 1 of 2 (what each arrangement gave on each provider)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h427 (explore, fields), for the source's statement O4.4. Host x86_64 (`uname -m`), 96 cores; default branch at `0826bd0a30d993465cb880482994c2e49a7394cc`; branch `eid-outside/eid-1/outside-h427-fields`. Every run on a fresh provider. "Differ" counts the verdicts (the report's `result`, with what a case not served lacked) that are not the one the whole directory's run in directory order gave the same file. `run` is the suite's function as on the default branch; `run_asking` is the branch's prototype.

**1. Healthy providers under `run`: is a file's verdict the same in every arrangement?**

| # | provider | directory | whole run: pass / fail / not served, `passed` | again | reverse | random orders | random halves | the shared cases' files as a set | every file alone | every ordered pair |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | scripted `optional+write` | `fixtures` 51 | 51 / 0 / 0, true | 0 | 0 | 0 of 1,020 | 0 of 500 | 0 of 6 | 0 of 51 | 0 of 5,100 |
| 2 | scripted `optional+write` | `fixtures-version-2` 83 | 83 / 0 / 0, true | 0 | 0 | 0 of 1,660 | 0 of 820 | 0 of 5 | 0 of 83 | 0 of 13,612 |
| 3 | scripted `optional`, `both+write`, `new+write`, `both_versions` | both directories | 51 / 0 / 0; version 2: 56 / 0 / 27, 68 / 0 / 15, 68 / 0 / 15, 41 / 0 / 42 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 4 | scripted `new` (version 1 alone) | `fixtures-version-2` | 2 / 0 / 81, true | 0 | 0 | 0 of 1,660 | 0 of 820 | 0 of 5 | **6 of 83** | **96 of 13,612** |
| 5 | scripted `memory_only` (version 1 alone) | `fixtures-version-2` | 2 / 0 / 81, true | 0 | 0 | 0 of 1,660 | 0 of 820 | 0 of 5 | **6 of 83** | **108 of 13,612** |
| 6 | scripted `new`, `memory_only` | `fixtures` | 51 / 0 / 0; 39 / 0 / 12 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 7 | scripted, all seven modes | version 2's files, then the release's, in one run (134) | from 41 / 0 / 93 to 134 / 0 / 0 | 0 | 0 | 0 of 18,760 | 0 of 9,380 | 0 of 77 | 12 of 938 (the six of rows 4 and 5) | not run |
| 8 | pinned build of release 1 | `fixtures` | 39 / 0 / 12, true | 0 of 51 | 0 of 51 | 0 of 255 | 0 of 125 | 0 of 6 | 0 of 51 | not run |
| 9 | pinned build of release 1 | `fixtures-version-2` | 0 / 2 / 81, false | 0 of 83 | 0 of 83 | 0 of 415 | 0 of 205 | 0 of 5 | **15 of 83** | not run |
| 10 | pinned build, `env` as a program between suite and build | both | as rows 8 and 9, the same bytes | 0 | 0 | 0 of 268 | 0 of 132 | 0 of 11 | **15 of 83**; 0 of 51 | not run |
| 11 | real build of the tip (debug) | `fixtures` | 42 / 0 / 9, true | 0 of 51 | 0 of 51 | 0 of 255 | 0 of 125 | 0 of 6 | 0 of 51 | not run |
| 12 | real build of the tip | `fixtures-version-2` | 41 / 0 / 42, true | 0 of 83 | 0 of 83 | 0 of 415 | 0 of 205 | 0 of 5 | 0 of 83 | not run |

Scripted: 20 orders and 20 halves (seeded), 660 s in debug. Builds: 5 orders and 5 halves (2 in row 10), 12 runs at a time, 36 s (pinned) and 58 s (tip). The two failures of row 9's whole run are `erased-behind-a-restart.json` and `deleted-beside-a-workspace.json`: "the provider failed: `workspace erase-record` ended with exit status: 2, : eidnara-host: unknown command" (and `delete-memory`), since release 1 has no such command.

The verdicts that moved, all in one direction, `{"result":"not_served","capability":{"version":2}}` in the directory and `fail` alone:
- rows 4, 5, 9, 10: `capture-on-version-1.json` ("expected the `capture` to answer Denied, it answers Refused(MalformedRequest)", step 4), `end-denied.json` (4), `reach-denied.json` (4), `version-1-binding.json` (5), `write-before-bind.json` (4), `write-on-version-1.json` (6);
- rows 9, 10 besides: `author-of-a-note.json`, `own-note.json`, `principals-that-read-alike.json`, `write-correct.json`, `write-of-a-key-out-of-reach.json`, `shared-case-2-in-a-repository.json`, `shared-case-2-in-a-repository-under-a-scan-bound.json`, `shared-case-2-second-harness-write.json`, `shared-case-3-fresh-run-behind-an-end.json`, each at a seed of step 1 to 3: "the provider failed: the seeding mode failed: eidnara-host: --seed: the statement does not decode: the statement holds a member its form does not list".
In the pairs of rows 4 and 5 each of the six fails beside another of the six, `words-on-version-1.json`, `erased-behind-a-restart.json`, `deleted-beside-a-workspace.json` (and `candidates-under-both-versions.json` in row 5), in either order, and is not served beside any other file.

**2. The place in the run** (the suite writes the case's number into its workspace ids, `case-<n>-<name>`, and counts requests into its request ids). Each file as case number n, behind n copies of `bind-accepted.json`, against the same file as the run's only case, under `run`:

| provider | n | files | verdicts that differ | runs whose padding did not pass |
|---|---|---|---|---|
| scripted, seven modes | 9, 99, 999, 1,023 | 51 and 83 a mode and n (3,752 runs) | 0 | 0 |
| real build of the tip | 9, 99 | 51 and 83 an n (268 runs, 14,472 padding cases) | 0 | 0 |

**3. The same arrangements under `run_asking`** (prototype 1, the run asks the build which versions it serves where a failed case needs to know):

| rows above | `run` | `run_asking` |
|---|---|---|
| 4 and 5, alone / pairs | 6 and 6 of 83 / 96 and 108 of 13,612 | 0 / 0 |
| 7, alone | 12 of 938 | 0 |
| 9, alone | 15 of 83 | 0 of 83 |
| 10, alone | 15 of 83 | 0 of 83 |
| every other cell of rows 1 to 12 | 0 | 0 |
| the whole directory's report, `run` against `run_asking` | | the same bytes: 21 of 21 (scripted), 4 of 4 (pinned, direct and through `env`), 2 of 2 (tip); once more at the branch's last code commit `83374e8b70`: 21 of 21, 2 of 2, 2 of 2, and 0 verdicts differ in the three studies |
| the fifteen files of row 9 alone, summed seconds | 25.65 | 25.85 |

The rest of the table (planted faults, the report's bytes, the time in one piece and in shards, the tests, the statement) is part 2, `OUTSIDE-explore-result-table-2`.

**The requests of this seat:** `OUTSIDE-explore-bet`, `OUTSIDE-explore-verdict-by-company` (rows 4, 5, 9), `OUTSIDE-explore-prototype-run-asks-versions` (section 3), `OUTSIDE-explore-rule-between-two-cases` (part 2, section 4), `OUTSIDE-explore-run-in-shards` (part 2, section 6). **The records:** `~/research/outside/` by directory (`scripted`, `pinned`, `real`, `position`, `pinned-through`, their `-asking` twins) and on the branch under `outside/h427/records/`.
