OUTSIDE explore: result table, part 2 (what was tried, row by row; what failed; what was not done; the decisions)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h495 (explore, fields), for the source's statement O3.4; x86_64; default branch at `479679e536`; branch `eid-outside/eid-1/outside-h495-fields`. Part 1 is `OUTSIDE-explore-result-table`. Every file named here stands under `outside/h495/` on the branch and under `~/research/outside/` on the seat's host.

**What was tried, row by row.**

| # | what I did | what I saw | the count or the bytes |
| --- | --- | --- | --- |
| 1 | Built the tip by the README's Install block, the eight locked inputs taken from the release `eidnara-2026.12.29` (`gh release download`, `sha256sum -c --ignore-missing SHA256SUMS`, each input copied to `target/host-inputs/<sha256>`), not by `bun run inputs:fetch`. | `eidnara-host-linux-x64-gnu-0.1.0.tgz: OK`; 8 of 8 inputs `OK` against the lock; `built production payload ... (payload-manifest digest 4c093ab40d8d3e95a95e023d05edfbaa9e8b9b1451c7a8b860e64a9cfdda3d75, launcher sha256 d6f21f35075e9d668dc9be681b67793766462ce4b5b62d933665d2992db1a1a3)` | tarball 377,311,794 bytes; `payload:release` first answered `no locally compiled release shm_native addon found`, and ran after `bun run --cwd packages/shm-native build:native` |
| 2 | Made the corpus from the repository at `479679e536` (`bun corpus.ts`, `bun corpus-c.ts`). | `161 memories (83 decisions, 78 done entries), 1148 records, 1950 questions (919 of one word, 217 of two, 225 of three, 220 of four, 369 as written)`; `13044 records, text bytes 8306759` | record text 1,051,127 bytes, mean 916, longest 4,092; 24 commit subjects dropped by hash (row 17) |
| 3 | Seeded the memories by the seeding mode (`bun seed.ts`). | `seeded 161 memories into ws-h495 ... in 1937 ms` | 161 statements, each exit 0 |
| 4 | Wrote the prototype (`27f0e2181b`) and built its payload. | digest `68bf65e0fff074392e91ce96005a2c536c46b39c62572aeddf563a6628f8fabd`, launcher sha256 `34e1d80ab0d3df7390deaa5e749afbecea023e23668de1fcedddb6b874f3cd39`; its gateway binds against the tip's daemon | 66 lines added, 5 removed, 3 files |
| 5 | First remote, every question, `limit` 1, 2, 5, 10, 32: the tip's gateway with `page`, `tournament`, `ref`, `doc`, `sentinel`, twice (`series-a.sh`). | `tip-a: 78000 Finds in 171725 ms`, `tip-b: 78000 Finds in 171953 ms`, each `gateway exit 0, bound at version 2` | `table-a.md` sections 1 to 3 and 6 |
| 6 | The prototype's gateway with its variable: `tournament`, `checked`, `probe`, twice; and without the variable the tip's five roads. | `proto-a: 59835 Finds in 109702 ms`, `proto-b: 59835 Finds in 104447 ms`, `proto-plain: 78000 Finds in 167734 ms` | with the variable 9,750 of 9,750 tournament answers are the tip's; without it 78,000 of 78,000 Finds are, and 0 name terms |
| 7 | The prototype's gateway: `tournament`, `signature` (no text shipped), twice (`series-c.sh`). | `proto-sig-a: 48750 Finds in 88456 ms`, `proto-sig-b: 48750 Finds in 88464 ms` | 0 of 9,750 differ; 507 to 2,649 bytes a question |
| 8 | Second remote (13,044 records), every tenth question: the tip's five roads twice, the prototype's four twice. | `c-tip-a: 18525 Finds in 69839 ms`, `c-tip-b: 18525 Finds in 69378 ms`, `c-proto-a: 18685 Finds in 65894 ms`, `c-proto-b: 18685 Finds in 66374 ms` | `table-c.md` |
| 9 | Held the tournament against one Find of a whole remote: the newest 1,024 records as the remote, tournament in chunks of 512 (`H495_CORPUS=corpus-v bun drive.ts v-tip <tip> page,tournament --chunk=512`). | `v-tip: 39000 Finds in 107716 ms`; `page 32: equal 1950 of 1950` and so at each limit | 9,750 of 9,750 |
| 10 | A host that asks its tracker with the question's words, on both remotes, twice; and the first remote on a version 1 binding (`series-w.sh`). | `w-tip-a: 48750 Finds in 114808 ms`, `w-tip-b: 48750 Finds in 115647 ms`, `v1-tip: 9750 Finds in 25987 ms ... bound at version 1`, `c-w-tip-a: 15600 Finds in 58521 ms`, `c-w-tip-b: 15600 Finds in 58277 ms` | part 1, cases 4, 5, 7; `table-v1.md` |
| 11 | The built example against a service of 1,148 and of 1,024 records, and the stock example on the prototype's answers. | part 1, case 1, word for word; `e03` prints the line of `e02` but for the time | `cases/e01`, `e02`, `e03` |
| 12 | One question through the prototype word for word (`bun show.ts`). | the probe answers `"terms":["scan","bound","find"]` for "the scan bound of a Find"; the Find with three held-term fields has the results of the Find with three texts | 430 bytes against 8,650 (`cases/p01-one-question.txt`) |
| 13 | One-word candidates at the tip and on the prototype (`bun say.ts`). | for "he then went" the tip answers `t/0`, `t/1`, `t/2` (`he`, `then`, `went`); the prototype names `"terms":["he","went"]` | `cases/s01-sentinels-*.txt` |
| 14 | A Find of `host_records` alone under a gateway whose daemon was stopped behind the Bind (`bun stopped.ts`). | `stop: exit 0, state stopped`; the Find with an empty list answers `{"request_id":"f1","results":[],"sources":[{"source":"host_records","outcome":"complete","freshness":"current"}]}`; the five one-word candidates give `t/1`, `t/2`, `t/4`; a Find that names `memory` too then answers `unavailable` for both, and the gateway ends | `cases/d01-daemon-stopped-tip.txt`; the daemon was started again (`state running, reason healthy`) |
| 15 | Five made-up cases outside ASCII (`bun unicode.ts`). | part 1, case 8 | `cases/u01-outside-ascii.md` |
| 16 | How many records hold a term (`bun holds.ts`), and whose records the whole remote's answers hold (`bun live.ts`). | as written: 893.5 of 1,148 by `query_terms`, 491.9 by the build's terms; on the second remote more than 1,024 records hold a build's term in 1,102 of 1,950 questions. The whole remote's answer holds memories alone in 1,425, 1,030, 495, 238 and 32 of 1,950 at `limit` 1, 2, 5, 10, 32 | `cases/h01-*.md`, `cases/l01-*.md` |
| 17 | Checked the corpus against the lead's bound on pull request #1448 by hashes alone (`git ls-remote`, `git rev-list --first-parent`, `git merge-base --is-ancestor`; no subject, page or commit of it was printed or read). | `own-line commits: 24`, `head is in main's history`, `of those in main's history: 24`; no merge of the default branch's own line is its merge | the first corpus had held those 24 subjects inside one record's text; it and the one run made on it were deleted unread, and every kept run is of the corpus without them (`excluded-commits.txt`) |
| 18 | What a Find costs at the candidates' bound, 1,024 candidates of 4,096 bytes, against the best 32 of them, 20 times each (`bun bound.ts`). | three terms: median 11.26 ms (longest 29.47) for a line of 4,323,050 bytes against 1.39 ms for 135,292 bytes; 226 terms: 26.09 ms against 3.21 ms; "32, the same as of all" both times | `cases/b01-at-the-bound.md` |
| 19 | The repository's checks on the prototype at `27f0e2181b`. | `cargo fmt --all --check` exit 0; `cargo clippy --locked -p portable-gateway --all-targets -- -D warnings` exit 0; `cargo test --locked -p portable-gateway`: 44, 2 and 1 passed; `cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway`: `449 tests run: 449 passed (89 slow), 0 skipped`; `scripts/forbid-comment-markers.sh` and `scripts/forbid-tool-literals.sh` exit 0 | `logs/`; GitHub runs 0 checks on the branch's head |
| 20 | The service as a database: the records in a SQLite table (Bun's own binding), its best `limit` by one statement, both remotes, twice (`series-s.sh`, road `sqldoc`). | `sql-tip-a: 48750 Finds in 156860 ms ...; the database's best differed from the scan's in 0 selections`, and so `sql-tip-b`, `c-sql-tip-a` and `c-sql-tip-b` | 0 of 9,750 and 0 of 975 answers differ from the whole remote's; the statement's median 2.20 ms on 1,148 records, 20.13 ms on 13,044 (`cases/q01-the-service-as-a-database.md`) |
| 21 | Changed the example in a prototype (`bcc64bd992`): the terms from a Find of `host_records` alone, the service's `best`, those records alone sent. Ran it on services of 1,148, 13,044 and 1,024 records and against the tip's gateway. | finding `OUTSIDE-explore-example-above-the-bound`; `e04`: 32 results, 28 live, `{"fetched_at_ms":1798773038463,"outcome":"complete","source":"host_records"}`; `e05`: 32 results, 31 live; `e06` on the tip's gateway as the tip's example | the keys of `e04` and `e05` are the whole remote's, in order (`runs/q-tip`, `runs/qc-tip`) |
| 22 | The repository's checks on the second prototype commit. | `cargo fmt --all --check` exit 0; `cargo clippy --locked -p portable-contract -p portable-conformance -p portable-gateway --all-targets -- -D warnings` exit 0; `cargo test --locked -p portable-contract`: 282 passed; `-p portable-conformance`: 358 passed; `-p portable-gateway`: 44, 2 and 1 passed; the daemon's target `portable_gateway`: `449 tests run: 449 passed (2 slow), 0 skipped`; the two marker scripts exit 0 | `logs/*-2.log` |

In all, 831,757 Finds in the kept runs. One build against itself: the medians of a road in a run and its repeat differ by 0.0 to 4.7% on the tip's gateway and by 0.0 to 7.9% on the prototype's (4.0 to 7.9% between `proto-a` and `proto-b`, beside which I ran rows 11 and 2's second program; 0.0 to 3.6% on its other pairs). The differences that the findings cite are of another order: 8.79 ms against 2.00 ms, 58.63 against 4.26.

**What failed or was corrected.**

- The bet's mechanism was wrong. I expected a threshold rule with rounds of fetching. The gateway cuts the candidates to the best `limit` before it merges, so one round of `limit` records is the whole of it. The bet's figures held; its reason did not.
- The bet's third expectation named waste and found error: a host that guesses the terms does not only fetch more, its answer is wrong (part 1, case 6).
- The first corpus held subjects of commits of pull request #1448 (row 17). I found it from hashes before any record's text was printed, deleted that corpus and its run, and made both again.
- The driver first filed a probe's line under the probe's own limit and not its road's; corrected before the first kept run.
- The commit hook refused `corpus/records.json`: one commit's subject names the marker that `scripts/forbid-comment-markers.sh` rejects. The records stand gzipped on the branch; the hook was not passed by.
- The first finding was one text of 17,570 characters; it is two requests now, each under 15,000.
- My first commit took its author from the last commit of the default branch; amended to the checkout's own before the push.

**What was not done.**

- The typed answer of the contract crate was not changed: its use in about 70 places of the tree's tests is more than a prototype should move. The example reads `terms` through a side door of the client (row 21).
- No sentence of the contract's document, no case file and no test was written for the members.
- No real tracker, no question of a person's, no harness, no model. No corpus outside ASCII beyond five made-up cases.
- The whole workspace's clippy and tests, the TypeScript checks and the real-build test target `portable_build` were not run.
- The order among records that were not sent is taken from the build's document; I did not look for a way to prove it from an answer.

**Decisions, each with its reason.**

- The checkout moved from `ec3143933c` to the tip `479679e536`, and the branch is cut there: the goal names the head of the base branch as the system.
- The inputs of the payload came from the repository's release and not from `inputs:fetch`: the lead's road, since five of them name a host outside the rule on the open web.
- The records come from the repository's own history: the plan names no data set. The commits of pull request #1448's branch are left out by their hashes: the lead's bound.
- The whole remote's answer is taken from the gateway itself (a tournament) and not from a model of its ranking, so that no count of the findings rests on my reading of the code. The model in `terms.ts` is the host's side alone, and the runs hold it against the gateway (0 of 402,387 counts differ).
- The prototype stands behind a variable, on version 2 alone, and at the gateway's line and not in the contract crate's types: the tip's answers stay byte for byte (78,000 of 78,000), one build serves both, and the stock client still reads the answers.
- The remote system is the driver's own program: what the bet measures is what crosses to the gateway. The example's cases use a service in the example's own form.
- The second remote was asked every tenth question: its tournament is 14 Finds of about 0.7 MB each.
- Each series' first run is kept on the branch in a short form (9.3 MB gzipped); the repeats, which gave the same results and reports in 288,145 of 288,145 Finds (rows 5 to 10), and the gateway's logs stay on the seat's host.
