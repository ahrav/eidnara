OUTSIDE explore: result table, part 2 of 2 (what was tried, row by row; what failed and was corrected; what was not done)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h451 (explore, fields), for the source's statement O3.4. Part 1 (`OUTSIDE-explore-result-table`) holds the statement by clause, the cases and the documents' sentences. The files named here stand on the branch `eid-outside/eid-1/outside-h451-fields` under `outside/h451/`, and whole under `~/research/outside/` on the seat's host.

**What was tried.**

| what I did | what I saw, word for word | the count |
| --- | --- | --- |
| Read the guides, `docs/DECISIONS.md`, the contract's sections on Find, Reach, End, Write and the two sections on what a build serves, the 408 lines of earlier bets, seat h431's bet, result and two findings on its branch, and the text of issue #2602 (no code of its branch) | h431's result: "at equal term counts every memory stands ahead of every live record and among live records the lower key ... No prototype for the log line or for the order at equal term counts" | the one earlier seat for O3.4 |
| Built the tip `0c8b9e4804` by the README's Install steps `cargo build --release -p daemon --bin eidnara-host --locked`, `bun run --cwd packages/shm-native build:native` and `bun run payload:release`; `bun install --frozen-lockfile` and `bun run inputs:fetch` found nothing to do (`verified every locked host input`), and `bun run build` and the tarballs were left out | `Finished release profile [optimized] target(s) in 1m 50s`; `built production payload ... (payload-manifest digest 2c9d03066621e9c18ab8709768ac30e908740c856878008d7876b08a2725272f, launcher sha256 28db26f67f5c46e82cae268b8ae5bdd32b28a95a4b5b3cfaab94e475f67c2c15)` | one build |
| Started its daemon under a data root and a configuration directory of my own (`eidnara-host start --payload-dir ... --payload-manifest-digest ...`) | `{"schema":"eidnara.daemon/v1","command":"start","ok":true,"state":"running","reason":"started",...}` | one daemon, one data root |
| Seeded the first corpus by the seeding mode, one statement a memory (`bun seed.ts`) | `seeded 159 memories into ws-h451 under /data/tsw/tmp/h451.JoHMTH/d1 in 1744 ms` | 159 statements |
| Bound version 2 over both sources | `"version":2,"capabilities":[{"source":"memory","operations":["find","read"],"retention":"durable"},{"source":"host_records","operations":["find"],"candidates":true,"retention":"transient"}]` | one binding a run |
| Ran every question at five limits and both orders of `sources`, and each source alone at `limit` 32, twice (`bun drive.ts tip-a ... --per-source`, `tip-b`) | `tip-a: 18768 Finds in 21801 ms, gateway exit 0, bound at version 2`; `tip-b: 18768 Finds in 22302 ms, gateway exit 0, bound at version 2` | 37,536 Finds; 0 of 15,640 spanning answers differ between the two |
| Held a model of the build's terms and counts against the build (`bun analyze.ts`, section 1) | "tip-a, 1564, 1564, 1564, 1564" and the same for `tip-b` and `proto-tip` | 9,384 of 9,384 Finds of one source equal the model's first 32; second corpus 6,120 of 6,120 |
| Wrote the prototype: orders at equal counts behind `EIDNARA_PROTOTYPE_MERGE`, first `sources` and `round-robin` | under `round-robin`, `limit` 2: 185 of 2,678 answers still of one source alone | the cause: the turns start anew at each count |
| Added `least-served`, which carries each stream's places across the counts (`812e37a979` holds the three rules) | 0 of 2,678, 2,968, 3,062 and 3,102 at `limit` 2, 5, 10 and 32 | 0 of 11,810; second corpus 0 of 7,638 |
| Ran the repository's test target on the prototype with no variable (`cargo nextest run --profile ci --all-features --locked -p daemon --test portable_gateway`) | `Summary [  98.000s] 377 tests run: 377 passed (2 slow), 0 skipped` | 377 of 377 |
| Ran the same target with `EIDNARA_PROTOTYPE_MERGE=least-served` in the test's environment, at `812e37a979` | `Summary [  96.373s] 377 tests run: 364 passed (2 slow), 13 failed, 0 skipped`: twelve of `reach::` and `end::behind_an_end_of_an_alias_the_gateway_answers_as_one_that_never_reached_it` | 13: the rule took several sources of memory in turn too |
| Kept the memories of every source one stream in the tip's order (`afcb544f69`) and ran it again | `Summary [ 111.212s] 377 tests run: 375 passed (2 slow), 2 failed, 0 skipped`; `assertion left == right failed: seed 10` in `reach::a_find_over_drawn_workspaces_answers_the_one_sort_of_their_records`, where the left list holds `host_records` `3c-7` in its third place and the right holds a memory there | 2 tests state the order that the rule changes; both conformance runs through the library pass |
| Built `afcb544f69`, put it under the daemon and ran every prototype run again on it for both corpora (`rerun.sh`) | `payload-manifest digest 07ce3ffbbd30d201a2579d80903a79b932d2e6d0a71e00bdb2cc0fa0dbc83831`; `proto-ls-a: 15640 Finds ...` | sections 1 to 5 of both tables equal those of the earlier builds, line for line |
| Wrote a test of the case that the second commit left as the tip has it (two memories of one commit that hold equally many terms, a candidate between them at the cut) and ran it under `least-served` at `afcb544f69` | `assertion left == right failed: the script answers other ids: Chain(["max-key"], 1s)  left: ["max-key", "short-key"]  right: ["max-key"]` | the prototype looked one memory up and would have answered the one with the greater key |
| Took the memories that the cut parts from the last memory of the cut and the first one behind it (`705524fc1d`), and ran the target with no variable and with `least-served` | `Summary [ 107.756s] 378 tests run: 378 passed (2 slow), 0 skipped`; `Summary [  97.039s] 378 tests run: 376 passed (2 slow), 2 failed, 0 skipped` | the new test passes under the rule, and the same two tests fail |
| Built `705524fc1d`, the branch's last change to the product's tree, and ran the whole series again on it | `payload-manifest digest 715fda6ebe4d67bd1db7562dab43dd310727a45ceccdd285c11beaa217830d0d`, launcher sha256 `c95bd46ae90800f75de83465f167bd9d9ced5276a82af1edbdf9bd442dcb0151` | sections 1 to 5 and 7 to 10 of both tables stayed, line for line; the tables on the branch are of this build |
| Audited every spanning answer of every run against its rule's list and the answer's rules (section 2) | "Answers that are not their rule's list or break the audit: 0." | 0 of 125,120 and 0 of 81,600 |
| Bound version 1 alone under `least-served` (`--v1`) | "the same results in the same order in 15640 of 15640 Finds; 0 answers carry a `provenance`" | version 1 unchanged |
| Sent the same page of live records in the opposite order (`--reverse`) | tip, version 2: "15640 of 15640"; tip, version 1: "15640 of 15640"; least-served: "4976 of 15640" | the tip takes no part of the host's order; the rule does |
| Timed three rounds on one daemon, the tip's gateway, the prototype's with no variable and `least-served` in turn (section 6; build of `705524fc1d`) | medians 954, 957, 1,007 us; 1,007, 991, 1,031 us; 961, 938, 954 us | 15,640 Finds a run, nine runs; the tip's own spread 5.6% |
| Timed the prototype with no variable against the tip's gateway with the order balanced: prototype, tip, tip, prototype, twice (`bun abba.ts`) | `abba-1-a1-proto: 15640 Finds, median 922 us, 95th 2106 us`, `abba-1-b1-tip: ... median 934 us`, `abba-1-b2-tip: ... 953 us`, `abba-1-a2-proto: ... 940 us`; second round 929, 960, 933, 952 us | eight runs; the prototype 922 to 952 us, the tip 933 to 960 us |
| Made a second corpus with a larger memory (`corpus-b.ts`: 562 memories, 562 live records, 1,020 questions) and ran the four rules over it | `seeded 562 memories into ws-h451-b ... in 6737 ms`; tip, `limit` 5: 780 of 1,930 | `table-b.md`; the same picture |
| Merged two answers of one source each as a host could, by rank alone (section 7) | "one of each in turn, memory first ..., 5, 637, 474 (74.4%), 202 (31.7%)" | 637 questions of two to four words; second corpus 397 |
| Counted what the host's page left out (section 9) | "253 of 1564 (the most held: 375 of 1124)" | 2,530 Finds read `complete` beside a cut page |
| Changed the unit test's rule to forget the carried count, ran it, and put the rule back | `assertion left == right failed  left: [0, 1, 4, 2, 5, 3]  right: [0, 1, 2, 4, 3, 5]` | the test rejects that rule |
| Ran the tip's gateway against the daemon of the prototype's build | `skew-tip-gateway: 15640 Finds in 18020 ms, gateway exit 0, bound at version 2` | it binds and answers as on its own daemon; used for the timing rounds |
| Laid the repository's labelled set (the 60 memories and 24 questions of `packages/e2e-tests/tests/fixture-production-search.test.ts`, each question with the one record that answers it) over the two sources ten ways, 30 memories and 30 live records each, and asked every question under the four rules (`bun labelled.ts`) | the table below | 480 Finds a rule and `limit`; 7,680 in all |

**The labelled set: is the answering record a result?** (`labelled.md`; the tip's gateway for the tip's rule, the prototype's for the others, one daemon.)

| rule | `limit` 1 | 2 | 5 | 10 | where a memory answers, `limit` 2 | where a live record answers, `limit` 2 |
| --- | --- | --- | --- | --- | --- | --- |
| the tip's | 218 of 480 (45.4%) | 264 (55.0%) | 318 (66.3%) | 320 (66.7%) | 144 of 246 (58.5%) | 120 of 234 (51.3%) |
| `sources` | 216 (45.0%) | 261 (54.4%) | 312 (65.0%) | 320 (66.7%) | 131 (53.3%) | 130 (55.6%) |
| `round-robin` | 216 (45.0%) | 264 (55.0%) | 312 (65.0%) | 320 (66.7%) | 129 (52.4%) | 135 (57.7%) |
| `least-served` | 216 (45.0%) | 266 (55.4%) | 312 (65.0%) | 320 (66.7%) | 128 (52.0%) | 138 (59.0%) |

The answering record holds a term of its question in 160 of the 240 pairs of question and split, so 320 of 480 is all that a match by terms can find, and every rule finds all of it at `limit` 10. Below that the rules differ by at most 6 of 480 Finds: no rule puts more right answers into the cut. What differs is whose answers are found: at `limit` 1 the tip finds 122 of 246 where a memory answers and 96 of 234 where a live record does, `least-served` 111 and 105. The set is small, its stores hold 30 records each, and the order inside a source is a shuffle, so a source's own order carries no knowledge here; where it does (a tracker's newest first), the first record of each source is worth more than the count shows.

**What failed or was corrected.**
- The bet's first expectation was too high (39.7% and 20.4% of the one-word Finds, not more than half), and its third named the wrong rule (round-robin leaves 185 of 2,678); both are in part 1.
- The first prototype took several sources of memory in turn, which 13 tests of the repository refuse; the second commit narrows the rule to a memory against a candidate.
- The first series of prototype runs was made on a build of the source before `cargo fmt` moved one statement. Every prototype run was made again on the builds of `812e37a979`, of `afcb544f69` and of `705524fc1d`; the tables are of the last, and every count of sections 1 to 5 stayed each time.
- The second commit left the lookup of the equal memories at the cut as the tip has it. The test I then wrote for that case failed on it, and the third commit changes the lookup.
- My first comparison of times set two series on two daemons side by side and showed the prototype with no variable 5.7% above the tip's lower run. Three rounds on one daemon followed, in which the prototype with no variable, always run behind the tip's gateway, stood 2.4 to 5.6% above it. With the order balanced it has 922, 940, 929 and 952 us against the tip's 934, 953, 960 and 933 us: the place in the round made that difference and the build none.
- My first lists for the unit test laid the candidate of two terms last; they are now laid as `ranking` lays them.

**What was not done.**
- No question is a person's. Relevance was judged on the labelled set above alone, which is small and whose order inside a source is a shuffle; the two corpora count which source is present, not which answer is better.
- No sentence of a document, no case file and no test of the repository was changed; the two tests that state the tip's order fail under the rule and are named, not restated. The one test the branch adds runs under the variable alone and passes unrun without it.
- The member of finding `OUTSIDE-explore-answer-carries-no-count` was not built.
- The conformance crate's scripted provider has the tip's order (`crates/portable-conformance/src/scripted.rs`, lines 1291 to 1297: "a memory stands ahead of a candidate that holds as many terms") and was not changed. Under the rule the gateway's target still passes but for the two tests named, so no test there holds the two providers to one order of a memory and a candidate; a case file that states the new order would need the scripted provider to follow.
- No harness and no model ran; the reference client was not driven; `host_references` has nothing to run on a build.
- The host's fetch was not varied: one page size (100) and one order (newest merge first).
- Of the repository's checks I ran, at `705524fc1d`: `cargo fmt --all --check`; clippy with `-D warnings` and the tests of `portable-gateway`; clippy on the daemon's test target `portable_gateway` and that target whole (378 passed); the two tests of the real-build target that run the case files of both versions (`cargo nextest run --profile ci --all-features --locked -p daemon --test portable_build every_case`: `2 tests run: 2 passed, 56 skipped`); `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh` and `bun scripts/check-doc-anchors.ts 0c8b9e4804` ("no citation fails"). The whole workspace's clippy and tests, the TypeScript checks and the other 56 tests of the real-build target were not run. GitHub runs no check on the branch.

**Decisions, each with its reason.**
- The checkout stood at `ec3143933c`; I moved it to the tip `0c8b9e4804` and cut the branch there, since the goal names the head of the base branch as the system.
- The records come from the repository itself (its decision and roadmap entries, its merged pull requests), since the campaign's plan names no data set and a corpus made for the rule would only show the rule.
- The prototype stands behind a variable and under version 2 alone, so that the tip's order and version 1 stay byte for byte and one build serves every rule of the comparison. It is for measurement and not for landing.
- The whole answers and the gateway's logs of every run (600 MB) stay on the host; the branch holds each distinct run's results in a short form (2.0 MB), the tables and the scripts that make both again.
