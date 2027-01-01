OUTSIDE use: answer to the lead's question 1 of 07:01 UTC: `mark_disputed` by itself fails at the tip as `mark_stale` does, and with the cure in `change` the whole `portable_gateway` binary passes, 458 of 458; no standing test turns

## What I need

Nothing. This is an outside seat's answer to a question of the lead, with its two runs.

## What I have

Seat h507 (use, usability; statement O5.1), x86_64 Linux, Rust 1.98.1, 1 January 2027. Branch `eid-outside/eid-1/outside-h507-usability`, commits `0e4cbc00bc` (the test, one test a mark) and `fa1aae20e8` (the cure as a check), pushed 07:12 UTC; no pull request.

**1. `mark_disputed` by itself, at the default branch's tip** (07:06 UTC; log `outside/h507/logs/17-mark-tests-one-a-mark-at-the-tip.log`). My looped test stopped at `mark_stale`, so I made it a helper and one test a mark (`0e4cbc00bc`). For the run the two other Rust files that my branch changes were checked out from `c3e239dc3e` (`crates/portable-gateway/src/tools.rs`, `crates/daemon/tests/portable_gateway/tool_writes.rs`), so the crates were the tip's with the seat's tests alone added to `write_effects.rs`. As printed:

```
$ cargo test -p daemon --test portable_gateway --locked -- a_correct_of_equal_words a_correct_of_a_marked_record
test write_effects::a_correct_of_equal_words_leaves_a_disputed_mark_standing ... FAILED
test write_effects::a_correct_of_equal_words_leaves_a_stale_mark_standing ... FAILED
test write_effects::a_correct_of_a_marked_record_has_the_label_of_a_new_one ... ok
thread 'write_effects::a_correct_of_equal_words_leaves_a_disputed_mark_standing' (1824) panicked at crates/daemon/tests/portable_gateway/write_effects.rs:847:5:
assertion `left == right` failed: mark_disputed: {"content":{"category":"DECISION","rationale":"a copper reason","summary":"a velvet harbor"},"outcome":"content","provenance":{"author":"p-1","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"},"revision":2}
  left: String("inferred")
 right: "disputed"
thread 'write_effects::a_correct_of_equal_words_leaves_a_stale_mark_standing' (1825) panicked at crates/daemon/tests/portable_gateway/write_effects.rs:847:5:
assertion `left == right` failed: mark_stale: {"content":{"category":"DECISION","rationale":"a copper reason","summary":"a velvet harbor"},"outcome":"content","provenance":{"author":"p-1","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"},"revision":2}
  left: String("inferred")
 right: "outdated"
test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 455 filtered out; finished in 11.27s
```

So a `correct` of equal words takes a `mark_disputed` off as it takes a `mark_stale` off: the answer is `written`, revision 2, served as `inferred`.

**2. The cure as a check** (`fa1aae20e8`). `crates/portable-gateway/src/write.rs`, in `change`, where the Read of the pair answers `content`: the record is held as protected also where `lifts_a_mark(change.content, content, provenance)` holds, a new function of four lines: the label is `Label::Outdated` or `Label::Disputed` and the sent content equals the content that the Read answered (the three strings, by `MemoryContent`'s own equality). 28 lines changed in `write.rs`, the import of `Label` among them. The look-up of an earlier effect still comes first, so a write sent again that took effect before is answered `written` ahead of the refusal; a `correct` in other words and a `retire` are not held.

The seat's two tests now expect what the lead ruled: the `correct` of equal words answers `record_protected`, and again under the same `write_id`; the store's tip does not move; the Read of the pair that the caller read still carries the mark's label.

```
$ cargo test -p daemon --test portable_gateway --locked          (whole; log outside/h507/logs/18-portable-gateway-whole-with-the-cure.log)
running 458 tests
test write_effects::a_correct_of_a_marked_record_has_the_label_of_a_new_one ... ok
test write_effects::a_correct_of_equal_words_leaves_a_disputed_mark_standing ... ok
test write_effects::a_correct_of_equal_words_leaves_a_stale_mark_standing ... ok
test result: ok. 458 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 44.57s
```

**Which standing tests turn: none.** The binary held 456 tests before the seat's two; all 456 pass with the cure, `a_correct_of_a_marked_record_has_the_label_of_a_new_one` (a `correct` in other words) and `each_word_of_a_write_carries_the_plain_gateways_answer_and_its_rows_sentence` among them. `cargo fmt --check` and `cargo clippy -p portable-gateway --all-targets --locked` are clean.

**What the check leaves open.** (a) The clause of the contract's section on this build that names the case is not written. (b) The comparison is of the sent strings with what Read answers, so for a record whose stored rationale is capture's object, Read's replaced text is what is compared; such a record is refused ahead of it as capture's. (c) A record that carries the label `inferred` alone is not held: an equal `correct` of an unmarked record still writes a revision of the same words. (d) The tool mode's sentence at `record_protected` on this branch (the seat's first prototype) does not name this case. (e) Run of the seat's own beside the lead's: `cargo test -p portable-conformance --locked`, `-p portable-gateway -p portable-contract` and `-p daemon --test portable_build`, whose result stands in `outside/h507/logs/19-further-suites-with-the-cure.log` and in the seat's result note; the workspace's other tests, the end-to-end suite and GitHub's checks were not run.

**Added 07:22 UTC: the seat's own runs beside the lead's, at `fa1aae20e8`.** `cargo test -p portable-conformance --locked`, `cargo test -p portable-gateway -p portable-contract --locked` and `cargo test -p daemon --test portable_build --locked`: 766 passed, 0 failed in all (log `19-further-suites-with-the-cure.log`, the `test result` lines of each binary). The seat's end-to-end test of a typed rule corrected through the tool mode passes 4 of 4 on a release build of that commit (`e2e-typed-rule-at-the-cure-run1.txt`). The workspace's other tests and GitHub's checks were not run.

**Added 07:29 UTC: the cure seen in the tool mode.** The tool mode of the branch's release build (`fa1aae20e8`) over the installed daemon of the tip's build (a check and no install: the README asks for one build in both places), record `cu01-cure-in-the-tool-mode.txt`: a note written by `memory_write`, marked stale by the person in Pi; the tool's Read answers `"label":"outdated"`; a `correct` with the note's own words answers `{"refusal":"record_protected"}`, and again under its `write_id`; the Read behind it is still `outdated` at revision 1; a `correct` in other words answers `written`, revision 2, served as `inferred`. The second block at the refusal is my first prototype's, whose list of protected records does not name this case (point (d) above).
