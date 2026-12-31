OUTSIDE use: table

## What I need

Nothing. This is an outside seat's result table for the lead. (Written 07:17 UTC; made anew at 07:28 UTC with the cells on a release build.)

## What I have

Seat h414 (use, usability; O4.4; bet: the program road to a joint result under version 2, as #2574 and #2577 left it). Host x86_64 by `uname -m`, 96 CPUs. Default branch at `48b3349841`. Branch `eid-outside/eid-1/outside-h414-usability`: `bf85134649` (the seat's files), `dd71b333a8` and `c74ed9fd69` (two prototypes). Made by `outside/h414/second/table.sh <records dir>` (thirty cells; two runs of record at the tip, `records/run-1` and `run-2`, and one on the first prototype, `records/prototype-run-1`) and by `outside/h414/second/package.sh <records dir>` (twelve cells on a release build; `records/package-run-1` and `-2`). Each writes `table.tsv` and `shared-cases.tsv`.

**The parts.** The second repository is `outside/h414/second`: it takes `portable-contract` and `portable-conformance` of the commit by path and runs one case directory on one provider, at the interface or through a program (`src/main.rs`). The client is `filter.ts`, 533 lines of TypeScript under Bun 1.3.14, written from the README's paragraph on a client that is a program, `docs/portable-contract.md` and the page of `ThroughProgram`. "No client" is `sh -c 'exec "$@"' sh` in the program's place. "Varied" is `ThroughProgram::varied(Variation::ALL)`. The builds:

- pinned: release 1's, by `BuildProvider::from_release`;
- debug: `target/debug/eidnara-host` of the commit (`--version`: `sha256: 8b58f607…4ee3`) with the feature `test-support` and a development payload, as the daemon crate's own lane starts it;
- release: `target/release/eidnara-host` (`sha256: 3ec0c99c…c0c1`) with the production payload of the README's Install, its own program as the launcher, no test switch (`OUTSIDE-use-install-door-carries-a-release-build`).

"In a gateway's place" is the README's launcher of one's own, with `filter.ts` in front of the build's `eidnara-host gateway`.

**Table 1: forty-two cells.** Each entry is passed, failed, not served, and the seconds of the first run. The two runs of each cell agree in every count, and their seconds differ by at most 0.7 s; the run on the prototype has the counts of the thirty.

| directory, provider | interface | client | client, varied | no client | no client, varied |
| --- | --- | --- | --- | --- | --- |
| release (51 files), scripted | 51, 0, 0 (0.3) | 51, 0, 0 (5.7) | 51, 0, 0 (6.4) | 51, 0, 0 (1.1) | 0, 51, 0 (0.7) |
| version 2 (83 files), scripted with `write` | 83, 0, 0 (0.5) | 83, 0, 0 (11.6) | 83, 0, 0 (12.5) | 83, 0, 0 (2.1) | 0, 83, 0 (0.7) |
| release, pinned build | 39, 0, 12 (11.6) | 39, 0, 12 (16.8) | 39, 0, 12 (17.2) | 39, 0, 12 (12.7) | |
| version 2, pinned build | 0, 2, 81 (4.8) | 0, 2, 81 (8.3) | | | |
| release, debug build | 42, 0, 9 (13.8) | 42, 0, 9 (18.7) | 42, 0, 9 (19.2) | 42, 0, 9 (14.5) | |
| version 2, debug build | 41, 0, 42 (32.9) | 41, 0, 42 (39.7) | 41, 0, 42 (40.4) | 41, 0, 42 (33.8) | |
| release, release build | 42, 0, 9 (18.1) | 42, 0, 9 (19.7) | 42, 0, 9 (20.3) | 42, 0, 9 (15.7) | |
| version 2, release build | 41, 0, 42 (37.0) | 41, 0, 42 (40.5) | 41, 0, 42 (40.7) | 41, 0, 42 (34.2) | |

| in a gateway's place | the client serves on behind its gateway's end | the client ends with its gateway |
| --- | --- | --- |
| release, pinned build (the README's first block, unpacked) | 39, 0, 12 (33.5) | 39, 0, 12 (15.6) |
| release, debug build | 42, 0, 9 (36.0) | 42, 0, 9 (18.0) |
| version 2, debug build | **37, 4, 42** (68.5) | 41, 0, 42 (38.5) |
| release, release build | 42, 0, 9 (39.8) | 42, 0, 9 (18.5) |
| version 2, release build | **37, 4, 42** (72.5) | 41, 0, 42 (38.4) |

Every report states `contract_version` 1; `bound_versions` is `[1]` for the release's directory and for version 2's on the pinned build, `[1, 2]` for version 2's elsewhere, and empty in the two cells where every case failed. `build` is `scripted-provider-0.1.0`; `560a3d1a…`, the manifest's sum of the pinned archive; `5e213f1f…`, the digest of the lane's launcher script, for the debug build; `3ec0c99c…c0c1`, the line that `eidnara-host --version` prints, for the release build; and, in a gateway's place, the digest of my launcher's text, another for each cell.

Within a row of the first table, the reports of the first four columns were one file but for `host_revision` at the tip (`run-1/table.tsv`, column "report without host_revision": five rows, five digests, twenty reports). That is `OUTSIDE-use-program-road-holds-no-client`. The bold cells are `OUTSIDE-use-gateways-place-two-readings`. The fourth row is `OUTSIDE-use-version-2-directory-red-on-the-pinned-build`.

**Table 2: the eleven shared-case files**, through the client that was written from the documents. On each provider the result is the same at the interface, through the client, through the client with every variation, through no client, and in a gateway's place under both readings (`shared-cases.tsv` of each run).

| file | scripted | pinned build of release 1 | debug build and release build of the tip |
| --- | --- | --- | --- |
| `fixtures/shared-case-2-delayed-search` | pass | not served (`find` on `derived`) | not served (`find` on `derived`) |
| `fixtures/shared-case-2-in-a-repository-shared-record` | pass | pass | pass |
| `fixtures/shared-case-2-outside-a-repository` | pass | pass | pass |
| `fixtures/shared-case-3-fresh-run-behind-a-hide` | pass | not served (`find` on `cautioned`) | not served (`find` on `cautioned`) |
| `fixtures/shared-case-3-fresh-run-behind-a-retirement` | pass | pass | pass |
| `fixtures/shared-case-3-replay-and-fresh-work` | pass | pass | pass |
| `fixtures-version-2/shared-case-2-in-a-repository` | pass | not served (version 2) | pass |
| `fixtures-version-2/shared-case-2-in-a-repository-under-a-scan-bound` | pass | not served (version 2) | pass |
| `fixtures-version-2/shared-case-2-second-harness-write` | pass | not served (version 2) | not served (`write` on `memory`) |
| `fixtures-version-2/shared-case-3-fresh-run-behind-an-end` | pass | not served (version 2) | pass |
| `fixtures-version-2/shared-case-3-transient-input` | pass | not served (version 2) | pass |

For the statement: 11 of 11 on the scripted provider and 8 of 11 on a real build of the tip, a release build with a production payload among them, pass through a client that was written from the published documents alone, with every variation of the answer lines too. Against it, as the documents themselves say: three shared-case files are run by no real build (the delayed search, the hide, the second harness's write), and the pinned build runs four of the eleven.

**Table 3: the path, step by step.** Times are this session's clock (UTC, 31 December), an agent's and not a person's; the count that carries over is the stops.

| step | what the documents gave | what I did, and what I saw | stop |
| --- | --- | --- | --- |
| 1. Read | The README's section on the contract release (lines 991 to 1360), the crate's page and the page of `ThroughProgram`, `docs/portable-contract.md` (2,231 lines; I read eleven of its sections, about half) | from 06:20, beside the writing | none: the client rules and the section Evolution say what a client must do, in order |
| 2. A second repository | A block of `Cargo.toml` with `tag = "contract-release-1"`, and "the crates of the default branch" in prose | `Cargo.toml` with the two crates by path, `src/main.rs`; one `cargo build`, 9.6 s | the README shows no dependency line for the default branch, and no form of a case's result in the report's JSON (the words are `pass`, `fail`, `not_served`; I guessed `passed` first). With `rev = "48b3349841…"` in the place of the tag, cargo fetched and built the two crates in 22.7 s and the README's block ran as written, up to its last line (`records/second-git`) |
| 3. The program | "starts that command as its gateway …, reads request lines on its standard input and writes one answer line for each …, with no member that the contract does not define"; the one example is a client of version 1 in Rust over the contract crate's own client | `filter.ts`, first draft 469 lines, by 06:29; first run through `ThroughProgram` on the scripted provider: 51 of 51 in 5.7 s, then 83 of 83 in 11.5 s | none of the documents'; my own first smoke test, with `cat` as the gateway, hung for its 60 s |
| 4. The run that holds the client | The page: `ThroughProgram::varied`; the README: nothing (`grep -c -E 'varied\|Variation' README.md` is 0) | 06:32: 33 of 51 and 64 of 83 failed, all with one reason, "the program failed: the client's program delivered an answer that the contract has it discard, for its content.summary, held twice beside `changed`"; second draft (+40 lines, the rule of the section Evolution on a member beside an outcome that does not carry it), 06:34: 51 of 51 and 83 of 83 | the README's block runs no line that a client must discard; found by reading the page |
| 5. The pinned build | `BuildProvider::from_release(repository, &data)`, as the block has it | release: 39, 0, 12 at the interface and through the client. Version 2's directory: `passed=false`, 0, 2, 81 | the README gives 31 and 6 for the tag and no figure for the default branch's crates (39 and 12, the manifest's twelve); version 2's directory reads red |
| 6. A real build of the tip | "a test of the daemon's crate runs them on a build of the default branch" | First the test's own launch, read from `crates/daemon/tests/portable_build.rs`: `--all-features`, a development payload, two `EIDNARA_HOST_TEST_*` variables; without them `start` answers `native_payload_invalid: the staged payload lists no launcher`. Then, at 07:17, three commands of the README's Install (release build 1 min 51 s, inputs 602 MB, payload 3.2 s) and a `Launch` with the first block's two start arguments: the same counts, no switch | the README names the test and not the Install for this; the pieces stand in three places of it |
| 7. In a gateway's place | "the launcher runs a call whose first argument is `gateway` and whose second is not `--seed` through the program"; "ends as a gateway ends, with 0 at the end of its input and 1 behind a lost daemon" | A launcher of six lines. Release: as at the interface. Version 2 on a real build: 37, 4, 42. With the program ending at its gateway's end: 41, 0, 42 (06:40) | two readings of one sentence, of which the example follows the one that fails |
| 8. The result to keep | "`serde_json::to_string_pretty(&report)` writes it as JSON, and three of its members name what ran" | Forty-two reports a run. `contract_version` is 1 in each; `host_revision` is my string; `build` as under Table 1 | the report does not say which road it came by, nor whether a client was held to anything |

Stops that are the documents': six (steps 2, 4, 5, 6, 7, 8). Dead ends that cost a run: three (the `cat` smoke test, version 2's directory on the pinned build, the first reading in a gateway's place). Drafts of the client until every case of both directories passed with every variation: two.

**Sentences of the documents that a run of mine stands against.**

1. README, on version 2's cases: "they are part of no run against the pinned build of release 1". Since #2577 a run of that directory on that build gives 81 not served and 2 failed.
2. README, on a program in a gateway's place: "There the program ends as a gateway ends, with 0 at the end of its input and 1 behind a lost daemon", read as the example `client_filter` reads it ("the filter keeps serving behind a gateway that ended for a lost daemon"): 4 of version 2's 41 served files fail, 8 runs of 8 on two builds.
3. README, on the program: "writes one answer line for each on its standard output, as a gateway does, with no member that the contract does not define, and no other line". Not contradicted, and not held by the block under it: a program that is no client passes that block's run on every provider.
4. The page of `ThroughProgram`, fourth limit: "Of version 2's files `coverage-of-each-source`, `end-of-a-binding` and `end-of-an-alias` send such a call", where a program's client can differ from the interface. Through `ThroughProgram` on a real build my client had the interface's result for each of them in 14 runs of 14 (ten on the debug build, four on the release build). The limit is a matter of time, and this host did not reach it; the tree's own lane leaves the three files out for it.
5. The README's block for a second repository: `assert_eq!(report.not_served.len(), 6, …)`. With the crates of the default branch, to which the README sends a reader for version 2's cases, the pinned build passes 39 and leaves 12 not served, the twelve of that branch's manifest, and the line fails: `left: 12`, `right: 6` (`records/second-git/cargo-test.log`). The README gives 31 and 6 for the tag and no figure for the default branch.

**Limits.** One host. Each cell was run twice (the thirty of `table.sh` a third time on the prototype); the walk's records are single runs unless a finding counts them. The release build was made in the checkout, by three of the README's Install commands and not by the whole Install: no tarball was packed or installed. The cells take the crates by path; the README's block was run once with them as a git dependency at the commit (`records/second-git`). I wrote the client with the repository in reach: I read the example `client_filter.rs`, which the page names, and the daemon crate's test for the first launch of step 6; the client itself rests on the three published texts. The suite's variations write no line in a gateway's place, so no cell there holds the client to them. The reports of `package-run-1` and `-2` hold the prototype's member `through`, since `second` was built on `dd71b333a8` by then. A pass says that the cases of the two directories pass; it says nothing of a rule that no case states.
