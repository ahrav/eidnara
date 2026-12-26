# The walk, one row a step

Seat h133 (use, usability), 26 December 2026, from 05:09 UTC, host x86_64 (`uname -m`), Bun 1.3.14, cargo 1.98.1.
Tag `contract-release-1` at `9e3cff10a6cf0c49c3122eb37676d5d3390ab932`; every line number is of a file at that
commit. The clone: `git clone --depth 1 --branch contract-release-1 https://github.com/ahrav/eidnara.git`.

Verdicts: **went on** (the documents carried the step), **wasted** (the step went on by a detour the documents
could spare), **stopped** (the way on was a source file), **misled** (a document's word led to a wrong turn).
"Request" names the file under `~/requests/` that holds the stop; each was taken by the lead.

One thing the README's block does not hold and my runs do: `XDG_CONFIG_HOME` set to a directory of the walk's own
for every process of the build, so that the login's configuration plays no part. That is the campaign's bound on
this host and no step of the documented path.

## From the manifest to a running build

| # | Step, and the document that led to it | What I typed | What came back | Verdict | Request |
| --- | --- | --- | --- | --- | --- |
| 1 | The four parts and the build, from `release/contract-release.json` alone | `jq -er .contract` and the like, `test -e` on each path | all five present: `docs/portable-contract.md`, `crates/portable-conformance/fixtures` (37 files), `…/examples/reference_client.rs`, `crates/portable-conformance`, `release/contract-build-linux-x64-gnu.tar.xz.b32` | went on | |
| 2 | The build's sum, from the manifest alone | `sha256sum release/contract-build-linux-x64-gnu.tar.xz.b32` | `560a3d1a…e15b13`, the manifest's `build.sha256` | went on, by a guess: nothing says the sum is over the base32 text and not the archive | `OUTSIDE-use-four-facts-in-no-document` (4) |
| 3 | What to do with the build: the manifest names no text; `docs/portable-contract.md` line 1153 ("Deployment") names `README.md` line 342 | read the contract to its last section but two | the README's section "The contract release's pinned build" | wasted | same (4) |
| 4 | `README.md` lines 358 to 366: check, unpack, start | the block as printed | `release/…b32: OK`; `{"schema":"eidnara.daemon/v1","command":"start","ok":true,"state":"running","reason":"started",…}` | went on | |
| 5 | `README.md` lines 445 and 446: the marker and one memory | the block as printed | `{"object_id":"mem_d811162c9a5405c613b8bfdc92466aaf","revision":1}` | went on | |
| 6 | `README.md` line 459: the reference client | the line as printed | a bound answer, a Find with one result and `complete`, a Read with `content`; status 0 | went on | |

## (a) The conformance tests against the pinned build

| # | Step, and the document that led to it | What I typed | What came back | Verdict | Request |
| --- | --- | --- | --- | --- | --- |
| 7 | `README.md` lines 499 to 520: a second repository takes both crates at the tag | `second/Cargo.toml`, `second/tests/suite.rs` (the block inside a `#[test]`), `cargo test --test suite` | build 31.91 s; `test result: ok. 1 passed`, 6.78 s; the report: 31 `Pass`, 6 `NotServed`, the six the manifest lists | went on; the block names no Rust version (the crates need 1.98 and edition 2024) | same (1) |
| 8 | The same from the clone: no document names a command | `cargo test --locked -p portable-conformance --test release`, found by listing the crate's `tests/` | `4 passed`, 6.62 s; it also checks the manifest against the checkout | wasted: a team that holds the clone is sent to make a second repository | same (1) |

## (b) A client of my own, from the contract's document

| # | Step, and the document that led to it | What I typed | What came back | Verdict | Request |
| --- | --- | --- | --- | --- | --- |
| 9 | The requests: "JSON form", "How a request is checked" (lines 53 to 127), the request tables | `client/requests.ts`; later `diff/`: 88 request lines through my check and the crate's `decode_request` | every verdict equal, and every echoed request id | went on: these sections are enough to write a provider's check | |
| 10 | The framing and the client rules: lines 31 to 51 and 719 to 763 | `client/client.ts`; later `diff/rules.sh`: a gateway at fault in seven ways in front of my filter and the tag's | the same answer lines from both clients in every mode (`diff/rules.out`); the client's own `unavailable` 554 ms behind a Find whose deadline is 300 ms | went on | |
| 11 | How long to wait for Bind: line 319 gives no number and points nowhere | read on to lines 1140 to 1146, added 60 ms, 2 s, 30 s and 5 s | 37.06 s; I took 45 s. The sum and the reference's 60 s stand in `crates/portable-conformance/src/lib.rs` lines 79 to 83 alone | wasted | same (2) |
| 12 | Bind, Find, Read through the pinned gateway | `bun run client/walk.ts ws-1 harbor …/eidnara-host gateway` | `steps/walk.out`: bound, `complete` with the seeded memory, `content` with its text | went on | |
| 13 | The gateway's log, which a host is told to read (`README.md` line 398) | read the lines my client took from standard error | `{"event":"answered","request_id":"c1","outcome":"bound","duration_us":2188,"wait_us":11}`, `{"event":"input_ended"}`; `duration_us` and `wait_us` are named in no document | stopped: `crates/portable-gateway/src/serve.rs` lines 44 to 50 say what they count | same (3) |
| 14 | The contract's sentences on a request, tried on the pinned gateway: a Find and a Read ahead of Bind, `candidates`, an operation no version defines, an empty line, a member twice, `1.0`, `1e2`, a lone surrogate and a pair, two members | `steps/requests-ahead-of-bind.in`, 14 lines into `host gateway` | `steps/requests-ahead-of-bind.out`: each answer as the document says, the request id echoed exactly where the echo rule gives one | went on | |
| 15 | The sentences on Bind's refusals and their order, on Find's terms (no term, a stop word alone and beside another, a term inside a word, a key as a query, a lineage as a query) and on Read (`changed`, `missing`, `denied`) | `steps/bind-find-read.in`, 18 lines through `client/lines.ts` | `steps/bind-find-read.out`: each as the document says | went on | |
| 16 | The line bound and the end of the input: lines 33 to 51 | a last line with no line feed; a line of 16,777,215 bytes and one of 16,777,216 ahead of the line feed; a line that is not UTF-8; `gateway --bogus`; a Bind under a root with no daemon; `--scan-bound 1` over two memories that hold the term (`steps/scan-bound.out`) | served; refused with its request id (`out_of_range`, `query`) and refused unread with none; refused with no id and the next line served; status 2; `daemon_unreachable` with the cause `discovery_failed`; `partial` with `scan_bound` at a limit of 8 and `complete` at a limit of 1, as the section on the build says | went on | |
| 17 | A corrected and a retired memory, to try the rule on `changed`: `README.md` lines 474 to 487, the seeding statement | `steps/steps.sh`, step "correct and retire": a `put`, a `correct`, Reads of both printed pairs, then a `correct` and a `retire` that name the key with its current revision | the `correct` prints another `object_id`; a Read of that pair answers `changed` and names the key the `put` printed; the key with its current revision is refused as a predecessor: `seeding rejected (invalid: not_found); nothing was written` (`steps/steps.out`) | misled: the README calls the printed id "the memory's `object_id`", and after a `correct` it is not the key | `OUTSIDE-use-seeding-object-id-is-not-the-key` |
| 18 | A workspace mapped to an existing project, by the section on Bind alone (lines 153 to 249) | `steps/steps.sh`, step "a workspace mapped": six Binds | another workspace id mapped to the root, the same id mapped to a subdirectory and a spelling through `..` reach the project's memory; the directory with no statement reaches none; a directory that does not resolve and the home directory answer `directory_unresolved` | went on | |
| 31 | A host's first retry: the table of the caller's actions, `daemon_unreachable` (line 700), and `README.md` on `discovery_failed` | `client/rebind.ts`: a gateway under a root with no daemon, a Bind, `host start`, a Bind again on the same gateway, a Find | `daemon_unreachable` with the cause `discovery_failed`; then bound on the same gateway, and `complete` (`steps/rebind.out`) | went on | |

## (c) The shared fixtures through that client

| # | Step, and the document that led to it | What I typed | What came back | Verdict | Request |
| --- | --- | --- | --- | --- | --- |
| 19 | `README.md` line 525, the one sentence: "a client of yours runs through `ThroughClient` or `ThroughProgram`" | `cargo doc -p portable-conformance --no-deps` in the second repository | cargo panics: `did not find features for (PackageId { name: "portable-conformance", …` (`reports/cargo-doc-dev-dependency.log`) | stopped | `OUTSIDE-use-program-rules-unrendered` |
| 20 | The crate's rendered pages, from the clone | `cargo doc --locked -p portable-conformance --no-deps`, a search of the pages | "by the rules of the module's documentation", and that module is private: no page says how the program gets its gateway, what ends it, or which calls a launcher gets | stopped: `src/through_program.rs` lines 1 to 45, `src/build_provider.rs` lines 1 to 19, `examples/client_filter.rs` lines 1 to 21 | same |
| 21 | The cases through the program over the pinned build | `second/tests/through.rs`, `FILTER=…/filter.ts cargo test --test through` | first run: 31 pass, 6 not served, 9.05 s. With a fault planted in the program (every `content` answered `missing`): 19 fail, "the Read answers missing, not Content" | went on | |
| 22 | The program in the gateway's place on the pinned build | `client/launcher.sh`, `second/tests/launcher.rs` | 31 pass, 6 not served, 26.79 s (the tag's own filter in that place: 24.49 s) | went on | |
| 23 | Each answer as a later build of version 1 may write it: the rustdoc of `ThroughProgram::varied` | `VARY=ALL cargo test --test varied` | 36 of 37 fail with one sentence: "the provider failed: the program's answer holds what its decoding does not keep" | stopped: seven more runs to find the variation (`Entries`), then `src/through_client.rs` line 323 to see what it adds | `OUTSIDE-use-varied-failure-names-no-member` |
| 24 | The sentence behind row 23: lines 778 to 781, "an unknown operation word of a capability as one the build does not serve" | dropped the word from `operations` (one line of `answers.ts`) | 31 pass under every variation | misled: that the word is dropped stands only in "is dropped as an unknown word is" | same |
| 25 | Both runs a client is asked for: the crate's front page, "on the scripted provider and on a real build"; the README does not say it | `second/tests/scripted.rs` | 37 pass, plain and varied: the six cases the pinned build does not serve (`stale`, a stated caution, a hidden memory) ran through the client here alone | wasted: found on the rendered front page, in no sentence of the README | |

## The client's decoding beside the reference's

Done behind the three results, to see where the document had left me to guess. It is the one place where I ran
the reference's code on purpose: `second/tests/differential.rs` calls the crate's `decode_answer` and
`decode_request` on 271 lines of mine.

| # | Step | What I typed | What came back | Verdict | Request |
| --- | --- | --- | --- | --- | --- |
| 26 | An answer value of its type outside the bound its table gives (lines 259, 288, 398, 399, 612, 617, 638) | `diff/`: `mine.ts`, the Rust test, `compare.ts`; `diff/oob.sh` through both clients | my client discards the line; the crate's decoder and the tag's filter hand on a handle of 129 bytes, an empty key, a key of 513 bytes, a revision of 2^53+1 and of 2^64-1 (`diff/compare-rows.txt`, `diff/oob.out`) | stopped: no sentence says what a client does | `OUTSIDE-use-answer-bounds-unstated` |
| 27 | A member that the contract defines for another outcome (lines 796 to 798) | the rows of `diff/gen2.ts` | nine rows differed (`diff/compare-rows2-first-reading.txt`): the crate holds the rules on a member twice and on text inside such a member's object as well | misled: "still hold for it" reads two ways; no case and no variation tells | `OUTSIDE-use-varied-failure-names-no-member` |
| 28 | The same suite with `JSON.parse` as the client's reader | a variant of `json.ts` (the last 18 lines of `reports/json-parse-variant.ts.txt`) | 31 pass, plain and under every variation | the pass misleads: it does not show that a client keeps the three rules `JSON.parse` drops | `OUTSIDE-use-answer-bounds-unstated`, its last paragraph |
| 32 | An answer that does not fit its request (lines 388, 389, 397, 607): more results than the limit, no report for the source asked, `content` at another revision | `diff/unfit.sh`: nine such answers through both clients | both hand each on as it stands (`diff/unfit.out`) | stopped at the choice: no sentence says whether a client holds an answer to its request | `OUTSIDE-use-answer-unfit-for-its-request` |

## The README's block on a run that fails

| # | Step | What I typed | What came back | Verdict | Request |
| --- | --- | --- | --- | --- | --- |
| 29 | `README.md` lines 516 to 519: the assert stands ahead of `provider.stop()` and `remove_dir_all` | the block as printed over one case that the pinned build fails (`second/tests/suite_fail.rs`, `second/failing-case/`), in a temporary directory of the run's own | the daemon is stopped by the provider's drop; the data root stays, `contract-<process id>`, 52 MB; a passing run leaves nothing. Under a temporary directory of 92 bytes every case fails with `data_dir_too_long` and the provider's unpacked build stays too, 51 MB (`reports/readme-block-failing-run.txt`) | wasted: each failing run of the loop the block is for leaves 52 MB in the temporary directory | `OUTSIDE-use-readme-block-leaves-data-root` |
| 30 | `README.md` line 511: the data root's name, "new for each run" | the block twice in one test file (`second/tests/two_blocks.rs`) | one of the two tests fails, which one changes: `Os { code: 17, kind: AlreadyExists, message: "File exists" }`; both make `contract-<process id>` | stopped, for the minute it takes to see that the name is the process's and not the run's | `OUTSIDE-use-readme-block-twice-in-one-file` |
| 33 | `README.md` line 514: "the checkout cargo made", for a second repository that vendors its dependencies | `cargo vendor --locked vendor`, `cargo test --offline --test suite` | `ProviderError("the release manifest …/release/contract-release.json: No such file or directory (os error 2)")`: the vendored crate holds the fixtures and no release. With `repository` set to a clone of the tag (`second/tests/suite_checkout.rs`): 31 pass, 6 not served (`reports/vendored-second-repository.txt`) | stopped | `OUTSIDE-use-vendored-second-repository-finds-no-build` |
| 34 | The block's run ended by a signal three seconds in (a person, a cancelled job, a `timeout`) | the test binary of `second/tests/suite.rs`, then `kill -TERM` of it | the daemon runs on, healthy, 147 MB resident, with its data root (61 MB) and the unpacked build (51 MB) in the temporary directory; `eidnara-host stop` of the unpacked build under that data root ends it (`reports/readme-block-ended-by-a-signal.txt`) | stopped: the one sentence on it stands in a private module's text, and names neither which `eidnara-host` nor which root | `OUTSIDE-use-interrupted-run-leaves-daemon` |

## What did not come up

None of the ten stops that the seat h132 filed came up on this path: I set no configuration key, turned memory
neither off nor on, broke no configuration file, and started under a root whose directories the README's rule
accepts. Of the contract's sentences that I tried on the pinned gateway (rows 14 to 16 and 18, about 60 lines),
none was answered otherwise than the document says.

The walk ended as the README ends it: `host stop`, then `host status` read `stopped`.
