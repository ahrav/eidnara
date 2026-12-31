OUTSIDE use: a prototype on the seat's branch: the suite's words for an author's mistake name their place and their cause; a third rule was tried and is not kept

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4). Branch `eid-outside/eid-1/outside-h448-ergonomics`, cut from the default branch at `0c8b9e4804`; no pull request. Four commits: `85f7b852e5` (the tool, the scripts, the records, and the probe in `portable_build.rs`), then the prototype in three: `b957775c5f`, `7091c3baef`, `227ef958a3`. The prototype is 5 files of `crates/portable-conformance`: `src/case.rs` (+130 −32), `src/suite.rs` (+8 −1), `src/case/tests.rs` (+30), `tests/cases.rs` (+42 −17), `tests/version_2_checks.rs` (+18 −4). This text replaces the ones of 16:19 and 16:42 UTC, which described its first parts.

**What it does.** It changes words and no rule: nothing more is refused, nothing less, and no verdict of a run changes. Both case directories of the tip load and pass as before (51 and 83 cases on the scripted provider).

1. A call that its binding does not allow says what stands in the way (`OUTSIDE-use-refusal-names-a-source-where-a-gateway-is-wrong`). One function of `Declared`, `shut`, gives the clause: the gateway holds no binding at the step; the call sends another gateway's handle; or what the binding holds at the step, with its version. Six returns end in it: the Find's and the Read's "… the binding does not allow answers denied", and the four copies of "no answer to this `reach` (`end`, `write`, `capture`), which the binding does not allow, is …", which are now one function, `no_answer`.
2. A file in another form says where (`OUTSIDE-use-refusal-with-no-place-in-the-file`): `load_case` walks the file's value and the case's own encoding together (`parting`, 27 lines) and names the first place where they part, as `steps[44].find.expect.excludes`.
3. The refusal of a Find of an alias that joins another Find names the steps of the Finds, as its neighbour `bounds` does for a pool's count.
4. A request that does not decode says why: the five returns of "the call's request is malformed, so it is refused" end with the fault that the contract crate's own `request_fault` names for the line, in the form a gateway's log holds one.
5. In the run, the reason of a missed count holds the reports where they are missed too (`suite.rs`, `found`; `OUTSIDE-use-runners-part-on-a-short-deadline`).

**The tables again on the prototype** (`records/mistakes-prototype/`, `records/mistakes-v2-prototype/`, `records/setup-words-prototype/`; `diff` against the tables of the tip). 7 of the 70 rows of the first table change and 16 of the 39 of the second, and no other row:

```
14   … or a word as an object, at capability
57   … or a word as an object, at steps[3].find.expect.excludes
22   step 3: a source the binding does not allow answers denied: "frist" holds no binding at this step
25   step 5: a Read the binding does not allow answers denied: "first" holds no binding at this step
63   step 4: a Read the binding does not allow answers denied: the binding of "first", of version 1, holds ["find", "reed"] of ["memory"] at this step
29   step 3: the call's request is malformed, so it is refused: {"what":"out_of_range","member":"deadline_ms"}
w17  step 6: no answer to this `write`, which the binding does not allow, is Written { memory: "template" }: "secnd" holds no binding at this step
w03  … is Written { memory: "template" }: the binding of "second", of version 2, holds ["find", "read"] of ["memory"] at this step
w14  … is Written { memory: "template" }: the binding of "second", of version 1, holds ["find", "read", "write"] of ["memory"] at this step
e05  step 4: no answer to this `reach`, which the binding does not allow, is Reached: the binding of "run", of version 2, holds ["find", "read", "end"] of ["memory", "shared"] at this step
e14  step 17: … is Reached: the binding of "run", of version 2, holds ["find", "read", "reach", "end"] of ["memory"] at this step      (behind the case's own end of "shared")
e08  a Find of an alias that a `reach` mapped joins no other Find: the Finds at steps 11, 19
```

On a real build, the base case with every deadline at 1 ms: `fail at step 3: the answer holds 0 results, not 1, and the reports are [SourceReport { source: "memory", coverage: Unavailable }], not [SourceReport { source: "memory", coverage: Complete { freshness: Current } }]`. The file of 405 members with one empty list: `…, at steps[44].find.expect.excludes`.

**Tests.** Rows of four existing tests hold the new words, and one unit test is new; each expectation is worked by hand from the row's own steps or from the contract's words. `tests/cases.rs`: `check_refuses_each_find_and_read_expectation_no_answer_can_meet` (a Find and a Read on the unbound gateway `z`; a Find of `derived` on `g`; a Read of `derived` on `h`, whose Bind asks `["read"]`; a Find on `g` that sends the handle of `h`; a Find with a limit of 33, whose fault is `out_of_range` of `limit`) and `a_case_file_in_another_form_than_its_own_or_with_a_member_twice_is_refused` (each of its seven forms with its place). `tests/version_2_checks.rs`: `the_calls_behind_an_end_expect_only_what_it_leaves_of_the_binding` (behind an end of `north` the binding holds `["memory", "south"]`; behind an end of the binding it holds `[] of []`) and `the_calls_around_a_reach_expect_only_what_the_map_of_their_binding_allows` (the joined Finds stand at steps 12 and 13). New, in `src/case/tests.rs` beside `run_unchecked`: `a_find_that_misses_its_count_beside_its_report_fails_with_both`, a Find of an unavailable store that expects one result of a complete search; it rejects a judge that stops at the count. All five fail on the code of `0c8b9e4804` and pass on the prototype (`records/prototype/extended-tests-on-the-tip.txt`). The `write` and `capture` copies of the two sentences have no row of their own; they call the same functions with their own gateway, handle and line.

**Checked on the prototype's last commit** (this host, once each): `cargo fmt --all -- --check`; `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`, clean; `RUSTDOCFLAGS="-D warnings" cargo doc --locked -p portable-conformance --no-deps`; `cargo test --locked -p portable-conformance --no-fail-fast`, 351 of 351; `-p daemon --test portable_build`, 58 of 58; `--test portable_gateway`, 377 of 377; `bun test scripts/fault-cases.test.ts`, 44 of 44 (`records/seams/8-the-prototype/`); `scripts/forbid-comment-markers.sh`. GitHub ran no check on the branch (0 check runs on `7091c3baef` at 16:42 UTC; the last commit's state is in the result). Not run: the workspace's whole test suite and `bun run check:repo`.

**What I tried and did not keep.** Two things.

- A rule: refuse a case whose `capability` names a source and an operation that no Bind of the case asks together (`OUTSIDE-use-leftover-capability-runs-on-one-runner`). On that build both directories load and rows 53, 55 and 56 are refused at the load, but 3 of the crate's 350 tests fail, and each builds such a case on purpose (`cases.rs:1181`, `references.rs:1080`, `version_2_checks.rs:1417`). The crate's own tests hold a capability beside the Binds to be a case's right, so the rule is a change of the grammar and the lead's to rule on (`records/prototype/trial-with-the-capability-rule.*`).
- My first words for a binding that stands, "the Bind of "run" asks … of …" (commit `b957775c5f`). The second table showed them wrong behind an `end`: the loader's record of a binding then holds what the `end` left, and the words laid that on the Bind. From `7091c3baef` on they say what the binding holds at the step.

**Also on the branch, outside the prototype.** One ignored test at the end of `crates/daemon/tests/portable_build.rs` (19 lines, first commit): the probe that runs a directory named by `H448_DIR` on a real build. It is the seat's instrument and no part of what I propose.

**Limits.** The words are judged by one reader. The clauses print lists and expectations as Rust prints them (`["find", "read"]`, `Written { memory: "template" }`), which I left so. A source that the binding holds and that no `reach` has mapped yet gets the clause with that source in its list, which is true and does not say "no reach yet". The reason of a missed count grows by the two lists of reports, which is long where a Find asks many sources.
