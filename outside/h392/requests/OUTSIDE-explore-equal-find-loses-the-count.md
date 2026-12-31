OUTSIDE explore: a Find held equal to a Find that counts the user's statements fails on the suite's own provider

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h392 (explore, fields; for the source's statement O4.4), found 02:25 UTC on 31 December; host x86_64 (`uname -m`); default branch at `74b2e19ffc`; branch `eid-outside/eid-1/outside-h392-fields`, the generator at `519870e078`.

**What I saw.** My bet makes variants of the case files that change one thing the contract does not weigh, and holds each variant to its original's result on the same provider. One kind of variant sends each Find once more right behind itself and holds the second answer to the first by `equal_to`, nothing else. Of 2,834 variants of version 2's 72 files on the crate's own scripted provider (`ScriptedProvider::optional_operations().with_write()`, the provider that the crate's own test runs that directory on), one turned, and it is this kind: the variant of `fixtures-version-2/capture-by-tool-and-assistant.json`. The loader takes the file (`load_cases` reads it and `Case::check` passes), and the run fails it at the added Find:

```
turn  scripted-write.version-2  stutter-equal  applied=true  6  the same words from a tool and from the assistant, [...]  {"result":"pass"}  {"result":"fail","step":6,"reason":"a result names a key no put of the case returned"}
```

The variant is the file's seven steps with one more behind them (the file as a whole stands on the branch as `outside/h392/cases/equal-to-a-counting-find/capture-by-tool-and-assistant.json`, SHA-256 `2337c57b…c281a`):

```
{"find":{"gateway":"g","query":"delta","sources":["memory"],"limit":5,"deadline_ms":1000,"name":"h392-find-5","expect":{"user_stated":0,"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}}}
{"find":{"gateway":"g","query":"delta","sources":["memory"],"limit":5,"deadline_ms":1000,"expect":{"equal_to":"h392-find-5"}}}
```

The first Find is the file's own, with a name added; the second is the same request. The scripted provider answers both alike, and what it stored of the `result` that was `taken` stands in both answers under a key that no put of the case returned. The first Find is allowed that key, since it states `user_stated`; the second is not.

**The command, and its output word for word** (the case alone in a directory; `H392_ONLY=none` runs the directory as it stands and no round):

```
H392_OUT=<a directory> H392_PROVIDER=scripted-write H392_DIR=<the directory with the one file> H392_ONLY=none \
  cargo test --locked -p portable-conformance --test outside_h392
base  scripted-write.own  shard=0/1  cases=1  passed=false  build=scripted-provider-0.1.0  seconds=0.0
```

and the report's one case: `{"result":"fail","step":6,"reason":"a result names a key no put of the case returned"}`.

**Where it stands.** The loader and the run read one pair of Finds in two ways.

- The loader joins the two expectations: `FindExpect::joined`, `crates/portable-conformance/src/case.rs` lines 3528 to 3549 ("What an answer equal to an earlier Find's meets: this expectation and the earlier one's together"), with `joined.user_stated = self.user_stated.or(prior.user_stated);` at line 3542. So to the loader the second Find counts as the first does, and the case is one that an answer can meet.
- The run takes the allowance from the Find's own member alone: `let counts = find.expect.user_stated.is_some() && state.may_hold_a_quotation(&find.gateway);` (`crates/portable-conformance/src/suite.rs` line 1534), and a result under a key that no put returned passes only where `counts` holds (lines 1576 to 1581). The comparison with the earlier answer comes behind it (lines 1615 to 1619), so the equal answer never reaches it.

The page of `FindExpect::user_stated` says of such results "which no other expectation admits" (`case.rs` line 669), so the run does what that sentence says; it is the loader that reads `equal_to` as carrying the count. Either way the crate's promise, that the loader refuses "an expectation that no answer can meet" of a provider that stores a statement, does not hold for this file: an answer that equals the first is failed for its key, and one that leaves the statement out is failed for the difference.

**What it costs.** No shared-case file and no file of the tree is wrong: the tree's files restate `user_stated` at each joined Find (`capture-result-twice.json` has `{"user_stated":1,"equal_to":"taken"}`). Four files of version 2 hold a counting Find (`capture-answered`, `capture-by-tool-and-assistant`, `capture-by-user`, `capture-result-twice`); one turned and not four because, where the count is 1, the loader refuses my copy for another of its rules (for `capture-by-user.json` with my copy behind its last Find: "a prefix expects another answer than the Find it is a prefix of: the Finds at steps 6, 7"), and my generator leaves a copy out that the loader refuses. What is closed to an author is a case that holds "the same Find answers the same" behind a capture where it cannot restate the count, and a failure there reads as a provider's fault. No real build serves `capture` yet (#2167 is in work), so no joint result is wrong today.

**What I would change.** One of two, each small. (a) In the run, a Find counts where it states `user_stated` or is held equal to a named Find that counted: one set of names in `CaseState`, filled where a counting Find has a name, and `counts` read from the Find's own member or from that set (about 8 lines of `suite.rs`); the page's "which no other expectation admits" then names the join. (b) Or the loader refuses an `equal_to` to a Find that states `user_stated` unless the Find restates it, in `FindExpect::joined`. I would take (a), since the loader already reads the join that way.

**Added 03:28 UTC, behind the filing: (a) stands on the branch** as the commit `e7f4618135` ("a prototype: a Find held equal to one that counts the user's statements takes what that one took"): `suite.rs` +12 -1 (one set of names in `CaseState`, `counts` read from the Find's own member or from that set), one sentence of the page of `FindExpect::user_stated`, and the test `a_find_held_equal_to_one_that_counts_the_user_s_statements_takes_what_that_one_took` in `crates/portable-conformance/tests/outside_h392_lane.rs`, which holds the variant on the scripted provider. Without the change of `suite.rs` the test fails with `left: [Pass, Fail { step: Some(6), reason: "a result names a key no put of the case returned" }]`, `right: [Pass, Pass]`; with it the crate's tests pass whole (`cargo test --locked -p portable-conformance`: 18 test programs, 318 tests passed, 0 failed), and `cargo fmt --all -- --check` and the crate's clippy run are clean. The change only allows more, so no case that passed before it can fail by it.

**Limits.** One provider (the scripted one, in the mode that serves `write` and `capture`), one file, found by a generated variant and not by a case of the tree; I looked for no second place where the loader and the run part.
