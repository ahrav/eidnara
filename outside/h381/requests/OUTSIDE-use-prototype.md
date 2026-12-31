OUTSIDE use: a prototype with which a joint result names its three at a failure and in a kept file, and the table taken again on it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the measured comparison behind `OUTSIDE-use-readme-block-names-nothing` and `OUTSIDE-use-tree-lanes-leave-no-joint-result`. Seat h381 (use, ergonomics; O4.4). Host x86_64, rustc 1.98.1. The prototype is one commit, `1e31e0c1b9`, on `eid-outside/eid-1/outside-h381-ergonomics`, cut from the default branch at `33bded449b`; the records of its runs are `outside/h381/records/prototype/` there (`812a407ecb`). No pull request. The table at the default branch is `OUTSIDE-use-table`; the doors and conditions are the same here, one run a cell.

**What the prototype changes** (10 files, +182 −35 by `git show --stat 1e31e0c1b9`):

1. `crates/portable-conformance/src/suite.rs`: `impl Display for Report`, one line: `contract version 1 (bound 1, 2), build "…", host revision "…": 38 passed, 4 failed, 32 not served`, with `, n of them listed` where cases were listed and not served. `tests/suite.rs` holds it to the sample directory's eight files counted by hand (6, 1, 1), to `bound no version` where every Bind is refused, and to the listed count.
2. `crates/daemon/tests/portable_gateway/kept.rs`, 38 lines, used by both test binaries: `host_revision(lane)` gives the lane's name and the checkout's commit (`git rev-parse HEAD`), with `with changes` where `git status --porcelain` prints a line, and the lane's name alone where git reads no checkout; `keep(result, name)` writes a result as JSON into `CARGO_TARGET_TMPDIR`.
3. The lanes: the release's cases on a build of the checkout and through the library, version 2's directory on both, and the pinned build's lane keep their report ahead of their checks, and a failed check opens with the report's line and the file's path; version 2's lanes list the cases that differ in the place of two lines of 19 KB; the joint lane of the shared cases keeps `shared-cases-joint.json` (the contract version, the two builds as the providers name them, the host revision, the seven files) and opens a difference with those names and the file's path.
4. `README.md`: the block of a second repository writes `portable-report.json` ahead of its checks and opens each failure with the three names and the failed cases alone (it builds against the tag's crates: no `Display` there); one paragraph names the files that the tree's lanes keep under `target/tmp/`.

**The table on the prototype.** "Before" is the default branch; a blank means no change.

| Door | Condition | Before: terminal / disk | Prototype: terminal | Prototype: disk | Host revision |
|---|---|---|---|---|---|
| D1 | green | 0 / nothing | 0 | `release-report.json`, 14,551 bytes, 3 members | `release-check` (left) |
| D1 | red-case | 0 / nothing | 3, first line of the failure; 42 lines | the same file | `release-check` |
| D2 | green | 0 / nothing | 0 | `portable-report.json`, 3 members | what the person types |
| D2 | red-build | 0 / nothing; 210 lines, 8,374 bytes | 3, first line; 41 lines, 1,591 bytes | the same file | what the person types |
| D3 | green, red-build | 0, 3 / nothing | not changed | | |
| D4 | green, red-case | 0 / nothing | not changed | | 16 constants |
| D5a | green | 0 / 3 members | 0 | `portable-build-report.json`, 3 members | `daemon-crate-conformance-test at 1e31e0c1b933…2c41` |
| D5a | red-case, red-build | 0 / 3 members | 3, first line | the same file | the same, `with changes` behind it |
| D5b | green | 0 / nothing | 0 | `shared-cases-joint.json`, 616 bytes: version, both builds, host revision, 7 files | lane and commit |
| D5b | red-build | 1 / nothing | 3, first line, and the file's path on the second | none: the lane fails ahead of it | lane and commit, `with changes` |
| D5c | green | 0 / nothing | 0 | `daemon-crate-conformance-test-version-2-report.json`, 31,902 bytes, bound 1 and 2 | lane and commit |
| D5c | red-build | 0 / nothing; 28 lines, 39,507 bytes | 3, first line; 90 lines, 4,902 bytes; the 4 cases that differ | the same file | lane and commit, `with changes` |
| D6a | green | 0 / nothing | 0 | `gateway-library-report.json`, 13,478 bytes | lane and commit |
| D6a | red-case, red-build | 0 / nothing | 3, first line | the same file | lane and commit, `with changes` |
| D6b | green | 0 / nothing | 0 | `gateway-library-version-2-report.json`, 31,890 bytes | lane and commit |
| D6b | red-build | 0 / nothing; 40 lines, 40,181 bytes | 3, first line; 102 lines, 5,550 bytes | the same file | lane and commit, `with changes` |
| D7 | green | 0 / one file on the runner | 0 | six files on the runner; no upload | |
| D7 | red-case, red-build | 0 / one file on the runner | 3 in each failed test's block | six, five files on the runner | |

A failure's first lines on the prototype, word for word (D5c, red-build):

```
contract version 1 (bound 1, 2), build "dd30f6b5c4e1082164a6ac93a1ffc48327628f0285ea0b629bcd99fc3614423c", host revision "daemon-crate-conformance-test at 1e31e0c1b9330e90d244ab39302c7aa557df2c41 with changes": 38 passed, 4 failed, 32 not served
its report: /data/tsw/checkout/target/tmp/daemon-crate-conformance-test-version-2-report.json
each case as it ran and as it is expected:
```

and of the joint lane of the shared cases (D5b, red-build):

```
contract version 1, builds ["scripted-provider-0.1.0", "dd30f6b5…423c"], host revision "daemon-crate-conformance-test at 1e31e0c1b9330e90d244ab39302c7aa557df2c41 with changes"
/data/tsw/checkout/crates/portable-conformance/fixtures/shared-case-2-in-a-repository-shared-record.json: shared case 2, in a repository, the principal's limit: …
sequence 1 differs at step 9, in the answers:
```

**Counts, default branch against prototype, over the same 23 cells.** The three names on the terminal of a red cell: 1 of 13 against 12 of 13 (the conformance crate's own lanes on the scripted provider are not changed). The three names in a file that the run leaves: 3 of 23 against 15 of 23 (green 1 of 10 against 7 of 10; red 2 of 13 against 8 of 13). A host revision that names the commit: 0 of 23 against 12 of 23 (the daemon crate's five lanes in each condition in which they ran). A failing case named by its file: 0 of 13 against 1 of 13 (the joint lane of the shared cases, which has the file in hand). On the terminal of a green cell: 0 of 10 against 0 of 10, since cargo and nextest hide what a passing test prints.

**Checked.** `cargo fmt --all -- --check` clean; `cargo clippy --locked -p portable-conformance --all-targets -- -D warnings` and `cargo clippy --locked -p daemon --test portable_build --test portable_gateway -- -D warnings` clean; on the prototype, green: the conformance crate's tests pass whole, `portable_build` 57 of 57, `portable_gateway` 363 of 363, the twelve tests under `nextest --profile ci` 12 of 12; `scripts/forbid-comment-markers.sh` passes, `bun scripts/check-doc-anchors.ts origin/main` reads "no citation fails", and `bun test scripts/readme-search-claim.test.ts scripts/check-doc-anchors.test.ts` passes 62 of 62. The README's block as the prototype words it ran against the tag's crates, green and red (`second/tests/d2proto.rs`). `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` is clean (2 min 4 s). Not run: the workspace's whole test suite and `bun run check:repo`.

**What the prototype leaves, each for a ticket's owner to weigh.**

1. CI keeps nothing. One step would: `actions/upload-artifact` with `path: target/tmp/*.json`, `if: always()` and `if-no-files-found: ignore`, behind the step "Tests" of the two shards that run these lanes. I wrote no workflow change: I cannot run it, and a push to my branch should start nothing.
2. The pinned build's lane and the conformance crate's lanes still name constants: the two crates share no test support. A public function of the conformance crate that reads a checkout's commit would serve both, and a second repository's `host_revision` too, where the README today offers a placeholder (`OUTSIDE-use-empty-host-revision-passes`).
3. A report names a failed case by its sentence. `load_cases` has the file and `CaseReport` has no place for it; the file's name in a report is a new member of a public type, which I left.
4. The README's block for a client that is a program is as it was.
5. `shared-cases-joint.json` is a record of its own shape and no `Report`, because that lane runs the files through the generated lane's runner; whether it should also hold each provider to the file's expectations is the lane's owner's question.
6. `build` still names a launcher's digest behind a launcher (the seat h368's finding and prototype).

**Limits.** One run a cell on one host; the host revision's `with changes` was seen on a tree with a planted change and its absence on a clean one, and the path with no git was read, not run. `git status` runs once a lane and its time is not measured.

**Added at 00:17 UTC on 31 December.** Version 2's lanes under a changed expectation (the two added rows of `OUTSIDE-use-table`), on the prototype: D5c prints 45 lines, 2,595 bytes where 25 lines, 38,846 bytes stood, and opens `contract version 1 (bound 1, 2), build "d10d91a4…28ef", host revision "daemon-crate-conformance-test at 35505b2ff0350ec3b298a0ee1dd71f5a5fc2ab2e with changes": 41 passed, 1 failed, 32 not served`, then the report's path and the one case that differs; D6b prints 42 lines, 2,358 bytes where 25 lines, 38,922 bytes stood. With these two cells the counts read 14 of 15 red cells with the three names in the failure's first line, 17 of 25 cells with them in a kept file, 14 of 25 with the commit as the host revision. And the fallback of `kept.rs` was run: with a `git` that exits 128 in front on `PATH`, `conformance::every_case_file_runs_through_the_library` passes and its kept report reads `"host_revision":"gateway-library-conformance-test"` (`records/prototype/green/kept-where-git-reads-no-checkout.txt`). The sentence of the limits above on that path is behind this.
