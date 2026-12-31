OUTSIDE use: the documents give a second host no road from the six isolation cases to a result

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, default branch at `d52946016b`, 31 December. I sat as the developer of a host that is not Pi and not OpenCode and asked the published documents one question: how do I show that my host passes the isolation set (two users, two overlapping teams, two organizations, a shared project, a revoked membership, identical names)? The documented path stops at its first step. What a host can run of the set exists, scattered over 134 case files that nothing ties to the six cases, and for 10 of the set's 41 host-side probes there is nothing to run, and for 9 more a file that holds part of the probe.

**Where the path stops.**

- `grep -c -i isolat docs/portable-contract.md` prints `0`. The README holds the word in 6 lines, all in the three paragraphs at lines 770 to 787, which name one command: `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final`. That is the daemon crate's own target, "against the gateway and a daemon".
- The target takes no host. Its switches are `PORTABLE_ISOLATION_DAEMON` and `PORTABLE_ISOLATION_RECORD` (`grep -rhno 'PORTABLE_ISOLATION_[A-Z_]*' crates/daemon/tests/portable_isolation.rs crates/daemon/tests/portable_isolation/`: 4 and 5 lines, with two inner names of the record). No switch names a client program or a provider, as `ThroughProgram` and `ThroughClient` do for the conformance suite.
- I ran it as written on this host: on the fixture daemon `Summary [  63.730s] 34 tests run: 34 passed (7 slow), 0 skipped` and `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0` (`runs/isolation-target-fixture.log`); with `PORTABLE_ISOLATION_DAEMON=build`, `Summary [  25.751s] 34 tests run: 34 passed, 0 skipped` and the same counts line (`runs/isolation-target-build.log`). Its six tables hold 87 rows, all `same` on the fixture daemon; on a real build's daemon 78 are `same` and 9 did not run there.
- By the lists in the head of `crates/daemon/tests/portable_isolation.rs`, of the 87 probes 33 read through a plugin's route, 4 are a plugin's own calls, 9 read through a gateway and then look into a store or a file, 2 read through the contract crate's client, and 39 are request lines to a gateway and nothing else (`tables/isolation-rows-by-reader.tsv`). So 41 of the 87 are what a host sends. Those are the ones a second host could be held to.
- The conformance suite is the road that the README gives a second host. Its crate's page, built as the README says (`cargo doc --locked -p portable-conformance --no-deps`), holds the word in 0 of its files (`grep -l -i isolat target/doc/portable_conformance/*.html`), and its sources in one line (`src/build_provider.rs:51`, on an operator's command). Its tests hold one sample file, `tests/cases/sample/isolation.json` ("another workspace's memory changes no answer of a binding"), which is no file of the release's set and which the README does not name (0 lines of the README hold `tests/cases`).

**What a second host can run, found by reading the 134 names.** I laid the 41 probes against the case files of the tip (51 of version 1, 83 of version 2), file by file (`tables/probe-to-case-file.tsv`; the table stands in `OUTSIDE-use-result-table-2`):

| | probes |
| --- | --- |
| host-side probes of the set | 41 |
| carried whole by a published case file at the tip | 22 |
| carried in part (one of two readings says so) | 9 |
| of the 22 whole, in a file that needs `write`, which no build lists (3.1) | 1 |
| of the 22 whole, with their file at the tag `contract-release-1` | 11 |
| that no case file can say | 10 |

The 10: a data root for each organization (3.4, 3.5, 4.7, 4.8, 6.9, 6.10; the finding `OUTSIDE-use-a-case-file-cannot-say-a-second-data-root`), the daemon's count of connections (2.4), one workspace id at two directories (4.6, 6.7), lines written ahead of a close (5.2). The 9 in part: 1.6, 2.3, 2.5, 4.3, 4.4, 4.9, 5.10, 5.11 and 6.6; part 2 of the table says for each what its file leaves out. These counts are the second form of this request (12:33 UTC): a helper agent read the 41 probes against the case files without my table, and where my first form said 28 carried and 13 not, the two readings agree on 22 and 10 and one of them says `in part` of the other 9.

By case: two users has `own-note` and, for a workspace each, `pair-no-directory`; two overlapping teams has `pair-no-directory`, `bind-second` and `four-workspaces`, and no file in which two people's reaches overlap; two organizations has the pair files for one root and nothing for a root each; a shared project has `identity-project`, `pair-one-mapped` and `shared-case-2-in-a-repository`; a revoked membership has `end-of-a-binding`, `end-of-an-alias`, `shared-case-3-fresh-run-behind-an-end` and `read-restart`; identical names has `workspaces-that-read-alike`, `pair-equal-directories` and `denied`, and nothing for names that are equal byte for byte under a root each.

**The runs of what is published**, by the README's second-repository block (`run_dir`; `run.sh <label> <provider> <directory>`, reports in `runs/`):

| set | provider | at the interface | through a client program of my own (`client/relay.ts`, 75 lines of TypeScript under Bun 1.3.14) |
| --- | --- | --- | --- |
| version 1, 51 files | the scripted provider | 51 pass | - |
| version 1, 51 files | release 1's pinned build | 39 pass, 12 not served | 39 pass, 12 not served |
| version 1, 51 files | the tip's debug build | 42 pass, 9 not served | 42 pass, 9 not served |
| version 2, 83 files | the scripted provider with `write` | 83 pass | 83 pass |
| version 2, 83 files | the tip's debug build | 41 pass, 42 not served (27 for `write`, 10 `capture`, 2 `select`, 2 `summarize`, 1 `edit`) | 41 pass, 42 not served |

Each of the 21 probes that a file carries whole and that needs no `write` stands in a file that passes on the tip's build, and each of the 11 at the tag in a file that passes on the pinned build (`tables/mapped-status.tsv`). The road itself works: 0 differences between the interface and my client.

**The six cases written as case files.** From the crate's page alone I wrote five files for the cases a file can say (`cases/c1/two-users.json`, `c2/two-overlapping-teams.json`, `c4/a-shared-project.json`, `c5/a-revoked-membership.json`, `c5b/a-grant-given-again.json`). Each loaded at its first run. 5 of 5 pass on the scripted provider, on the tip's debug build, and through my client on both (`own-all-scripted-v2`, `own-all-dev`, `own-all-scripted-v2-through-relay-2`, `own-all-dev-through-relay`). The control: through a client that answers a Find from a cache which no binding owns (`client/relay-leaky.ts`), the four files with two sides fail, each at the step where the other side's record came back (c1 step 11, c2 step 19, c4 step 13, c5 step 11), and the one with one side passes.

**What it means for O2.7.** For the statement: whatever of the six cases a case file can say is answered as isolation requires by the tip's build and, for version 1, by release 1's pinned build, at the interface and through a client that is not the repository's. Against it: the statement can be read off this repository's own gateway alone. A second host has no named set to run, 11 of 41 probes whole at the one release that is tagged, and 0 of the 6 two-root probes anywhere.

**What I would change.** (1) One table on the conformance crate's page and in the README's isolation paragraph: the six cases, the case files that carry each, and the probes that no file carries; `tables/probe-to-case-file.tsv` is that table as of this tip. (2) Or a set that can be run by name: a list, in the release's manifest or on the crate's page, of the files of each version's directory that make the isolation set, with files like the five above added to version 2's directory for the cases that have none (overlapping reaches, a grant given again). A list and not a directory of its own, since `AGENTS.md` gives each version's cases one directory (`fixtures`, which the release check runs whole on the pinned build, and `fixtures-version-2`). (3) In the README's paragraph, one sentence that the target `portable_isolation` holds the repository's own gateway and plugins, and that a second host runs the conformance suite's files instead. I wrote no change to the crates or the documents.

**Limits.** The mapping is two readings of 41 probes against 134 files: mine, checked step by step for 12 of the 15 files it names, and a helper agent's, which printed the steps of every file it names (`tables/probe-to-case-file-first-reading.tsv`, `-second-reading.tsv`). A third reader may draw the line between whole and in part elsewhere. One run a cell. The tip's build is the checkout's debug `eidnara-host` with a development payload, started as the daemon crate's tests start one.

**Added at 11:44 UTC: the same on the build that the documents give.** Behind the first form of this request I made the tip's build as the README's Install block says (2 minutes 10 seconds on this host, `runs/install-build.log`) and handed it to `BuildProvider::new` with the start arguments the README names (`--payload-dir`, `--payload-manifest-digest`); it is the provider `tip` of my runner. On it (`runs/tip-runs.txt`): version 1's 51 files, 42 pass and 9 not served, at the interface and through my client; version 2's 83 files, 41 pass and 42 not served, at the interface and through my client; my five case files, 5 of 5 pass at the interface and 5 of 5 through my client; and the control through the client that crosses bindings: c1 fails at step 11, c2 at step 19, c4 at step 13, c5 at step 11, and c5b passes. Every count equals the debug build's, so the last limit above no longer holds for these runs.
