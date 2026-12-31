OUTSIDE use: in the tree's own lanes the joint run of the shared cases leaves no result, the one kept report stands under a path that no document names, and no lane names a revision

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h381 (use, ergonomics; O4.4). Host x86_64, rustc 1.98.1, default branch at `33bded449b`, debug build, each door typed as an engineer who changes the system types it, once green, once with one expectation changed in one shared-case file, once with one fault planted in the build. Records: `~/research/outside/h381/{green,red-case,red-refused,red-build}/` on the seat's host and, once pushed, `outside/h381/records/` on `eid-outside/eid-1/outside-h381-ergonomics`. The table of every cell is `OUTSIDE-use-table`.

**Green: what each lane leaves.**

| Lane, as typed | Shared-case files in it | On the terminal | On disk | Names of three |
|---|---|---|---|---|
| `cargo test --locked -p portable-conformance --test release` (pinned build) | 6 of version 1 | 5 lines `test … ok` | nothing | 0 |
| `cargo test --locked -p portable-conformance` (scripted provider; 14 test binaries, 368 lines) | 6 + 5 | `test … ok` | nothing | 0 |
| `cargo test --locked -p daemon --test portable_build`, test `every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve` | 6 of version 1 | `… ok` | `target/tmp/portable-build-report.json`, 13,429 bytes | 0 on the terminal; 3 members in the file |
| same binary, `shared_cases::the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build` | 7 of both versions, on both providers | `… ok` | nothing: the lane makes no report | 0 |
| same binary, `every_case_of_version_2_that_a_real_build_serves_passes_on_it` | 5 of version 2 | `… ok` | nothing: the report is dropped | 0 |
| `cargo test --locked -p daemon --test portable_gateway` (`conformance::every_case_file_runs_through_the_library`, `…every_case_of_version_2…`) | 6 + 5 | `… ok` | nothing | 0 |
| the same lanes as CI runs them, `cargo nextest run --profile ci` | all | 12 lines `PASS […]` | the file above on the runner; `ci.yml` has no step that uploads it | 0 in the log |

The kept file's first members, word for word: `"contract_version": 1, "bound_versions": [1], "build": "d10d91a403b20d7c5e32e358b9ffd5ae0374d904182e22908e318adc6acf28ef", "host_revision": "daemon-crate-conformance-test"`. Three things about it:

1. Its path is printed by `println!("the suite ran in … s; its report: …")` (`crates/daemon/tests/portable_build.rs:268`), which `cargo test` hides behind a pass and nextest hides under the `ci` profile (only two other tests have `success-output = 'immediate'` in `.config/nextest.toml`). `grep -c portable-build-report README.md docs/*.md AGENTS.md REVIEW.md crates/portable-conformance/src/lib.rs` is 0 in each. An engineer learns of the file from a failure or from the test's source.
2. `host_revision` is the constant `daemon-crate-conformance-test` (`portable_build.rs:77`). The commit that ran, `33bded449b`, stands nowhere in the file. `build` is the SHA-256 of the test's launcher script, and `target/debug/eidnara-host --version` prints another, `9678a2f0…0d0f` (the seat h368's finding; I repeat only that the two cannot be matched by eye).
3. One name for every run: a red run writes over the green one.

The host revisions that the tree's lanes pass in are twenty strings (this list was thirteen when I filed it; I counted again at 00:03 UTC on 31 December). Sixteen in the conformance crate's tests: `release-check` (`tests/release.rs:14`), `0123456789abcdef0123456789abcdef01234567` (`tests/scripted.rs:28`, `tests/suite.rs:21`: forty hex digits that read as a commit and are none), `through-client`, `through-program`, `client-faults`, `t`, `one`, `both`, `faulty`, `behind-the-end`, `behind-the-return`, `shared-cases`, `reach-cases`, `left-open`, `clients-reading` and `bound-again`. Four in the daemon's: `daemon-crate-conformance-test`, `gateway-library-conformance-test`, `gateway-library` (`portable_gateway/conformance.rs:55,901`) and the empty string (`portable_gateway/planted.rs:1292`). None is a revision. The builds they name: `scripted-provider-0.1.0` (the crate's version, the same at every commit since the crate was made), `the portable gateway library over the daemon's fixture, in process`, a launcher's digest, and for the pinned build the manifest's sum, the one name of all these that a reader can look up.

**Red by one expectation** (`"count": 0` to `1` at step 7 of `fixtures/shared-case-3-replay-and-fresh-work.json`). Failing tests: 1 at the release door, 15 in 8 binaries of the conformance crate, 4 in `portable_build`, 1 in `portable_gateway`. What the joint lanes print is one form, here from `portable_build`:

```
the suite ran in 12.6 s; its report: /data/tsw/checkout/target/tmp/portable-build-report.json
…panicked at crates/daemon/tests/portable_build.rs:296:5:
[
    "shared case 3, replay and fresh work: the run that used the first text read it under its pair; behind the correction that pair reads changed and a fresh run finds and reads the corrected text; with the store away a Find and a Read answer unavailable and a new Bind is refused as daemon_unreachable, so a replay's input is the host's own record: Fail { step: Some(7), reason: \"the answer holds 0 results, not 1\" }",
]
```

The case is named by its sentence of 343 bytes; the file's name stands 0 times in the output of all four doors (1,117 lines), so the way to the file is a search for the sentence's first words; the step is counted from zero in a file that numbers nothing (`jq '.steps[7]'` finds it, which no document says). Three of the four failing tests of `portable_build` say only `assertion failed: at_interface.passed` or `the run at the interface passes`, with no case. The joint lane of the shared cases stays green under the changed expectation, as its comment says it would (it holds the two providers to each other and neither to the file), and so do both lanes of version 2.

**Red by a file that the loader refuses** (the same two files with `"outcome": "changed"` turned to `"content"`): 43 tests fail at the four doors (3, 31, 7, 2), each with one line that names the file by its path and the step: `the cases load: CaseError { file: "/data/tsw/checkout/crates/portable-conformance/fixtures/shared-case-3-replay-and-fresh-work.json", reason: "step 6: content names the memory read at its latest pair" }`. This is the one red form that names the file.

**Red by the build** (`request.revision != revision` to `request.revision > revision` in `crates/portable-gateway/src/read.rs:191`, so a pair held from ahead of a correction reads `content`): 10 tests fail in `portable_build`, 22 in `portable_gateway`; the pinned build's lane and the conformance crate's own `shared_cases` lane stay green in the same run (the conformance crate does not link the gateway library, so I did not run the rest of its lanes again).

- The joint lane of the shared cases has the best words of any door: the case's sentence, `sequence 1 differs at step 9, in the answers:`, the step's JSON, and the two answers side by side, each under its provider's identity (`scripted-provider-0.1.0:` and `dd30f6b5…423c:`). It names the build as a label, 1 of 3, and no file.
- `every_case_file…` prints five sentences with `Fail { step: Some(n), reason: "the content's revision is not the one the Read sent" }` and the report's path; the file then holds the three members.
- Both lanes of version 2 (`portable_gateway/version_2.rs:87`, `assert_eq!(report.cases, expected)`) print two lines, `left:` of 19,255 bytes and `right:` of 18,927 bytes, 74 case reports each, in which 4 entries differ on the real build; the test's block is 39,507 bytes there and 40,181 bytes through the library. No name, no file.

**For O4.4.** In the tree's own lanes the joint result of the shared acceptance cases names the three in one place, a file of the release directory's run that no document names, with a constant where the host revision stands. The lane that runs the shared cases on the scripted provider and on a real build side by side, and both lanes of version 2's directory, in which five of the eleven shared-case files stand, leave nothing. A green CI run leaves nothing.

**What I would change** stands as a prototype on my branch, with this table taken again on it, in `OUTSIDE-use-prototype` (filed when it is measured).

**Limits.** One run a cell, on one host; debug builds; the CI column is the workflow's text and a local `nextest --profile ci` run of twelve tests, not a run of GitHub's.
