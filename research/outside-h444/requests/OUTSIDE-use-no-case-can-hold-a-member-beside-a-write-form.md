OUTSIDE use: a provider that takes a text beside a pointer and keeps it passes all 83 case files, and no case file can state the line that would tell

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch's tip `0ca1ba89e8`. The chair: the developer of a second provider that serves `host_references`, with the three published texts.

**The sentences.** `docs/portable-contract.md`, lines 1013 to 1015: "A `write` holds no field for a workspace, a principal, a project, a harness, a writer, a source kind or a class. A body that holds one, two forms, no form, or any other field these sentences do not list, is refused with `malformed_request`." Lines 399 to 401: "no request carries a class, and a request with a member that states one is refused with `malformed_request`." For a pointer these are the lines that keep a host's mistake out of the store: a host that sends the record's text beside the pair is to be told so at once, with nothing kept.

**What I did and saw.** My provider under the variant `refertext` (`SECOND_MUT=refertext`, `research/outside-h444/provider.ts` on `eid-outside/eid-1/outside-h444-usability`) takes a `refer` that carries a member `text` or `content`, beside the form or inside it, answers `written` and keeps the text in the pointer's row. Over the 83 files of `fixtures-version-2` it does what the provider that refuses the line does: 62 pass, 6 fail, 15 not served, the same six files, 0 of 10 reference files failed, in two runs (`variants-final-a.tsv`, `variants-final-b.tsv`). The retention walk of my other finding shows what it kept: the markers T1 and T2 once each in the store file, and the two answers `written` where the contract gives `malformed_request` (`runs/walk-refertext.tsv`).

I then wrote the case that would tell, and the loader refused it, in both shapes:

```
$ ./probe.sh p1     (a write step with "extra": {"text": "..."} , at the tip)
the case directory was refused: CaseError { file: ".../probes/p1/pointer-with-a-text-beside-it.json", reason: "unknown field `extra`, expected one of `gateway`, `source`, `write_id`, `deadline_ms`, `form`, `handle_of`, `name`, `expect` at line 6 column 305" }
$ ./probe.sh p1b    (a fifth member inside the form: {"refer": {..., "text": "..."}})
the case directory was refused: CaseError { file: ".../probes/p1b/pointer-with-a-text-inside-it.json", reason: "unknown field `text`, expected one of `key`, `revision`, `order`, `fields` at line 6 column 294" }
```

So at the tip no case file can hold a `write` with a member beside its form, two forms, or a member inside a form. Counted over the 83 files: 240 `write` steps, 50 of them a `refer`, each with its four members alone; 12 members `extra` in 4 files, on a Bind, a Find or a Read and on no `write`; two `write` steps expect `malformed_request`, both in `reference-fields-bound.json` and both for the bound of `fields`. A Bind, a Find and a Read step each take `extra` (`crates/portable-conformance/src/case.rs`, `BindCall` line 381, `FindCall` line 687, `ReadCall` line 776), and `fixtures-version-2/members-name-no-workspace.json` uses it for a Find and a Read; `WriteCall` (line 525, `deny_unknown_fields`) has none, and the run sends every `write` with an empty map (`suite.rs` line 1086, `let extra = Map::new();`). The crate's own test of planted faults on the reference files (`tests/references.rs`, 72 kinds of fault) plants none of this kind, since no case could catch it.

**A prototype** (on the branch: `case.rs`, `provider.rs` and `suite.rs` of the crate, 12 lines added and 4 removed, one case file, and the two tests named below): `WriteCall` takes `extra` as `FindCall` does (boxed, so that the step's type keeps its size and clippy's `large_enum_variant` stays quiet), the loader holds it to members that are no field of the request (`extra_ok(&self.extra, &WRITE_FIELDS)`) and, by the rule it already has for a line that does not decode, to the expectation `refused: malformed_request`; the run sends the members. With it the case file `fixtures-version-2/write-with-a-member-beside-its-form.json` loads: a `refer` with a `text` beside it, a `refer` with `retention` beside it, a `put` of `memory` with `workspace` beside it, each expected refused, and a Find that expects no memory and no pointer.

```
$ ./probe.sh proto            second     pass      scripted  pass
$ ./probe.sh proto refertext  second-refertext  fail  step 2: expected the `write` to answer Refused(MalformedRequest), it answers written
```

The crate's own tests told me what a new case file owes, in three red assertions that I then met on the branch: the count of the directory in `tests/suite.rs` (79 to 80) and in `tests/version_2.rs` (83 to 84), and that test's rule that each file of version 2 fails on a provider with one planted fault ("cases with no planted fault: {.../write-with-a-member-beside-its-form.json}"), for which I added the fault `PassesOverMembersOfAWrite` beside the existing `PassesOverMembersOfAFind` and `PassesOverMembersOfARead`; the new case fails on it at step 2. With these, `cargo test -p portable-conformance --offline --locked --no-fail-fast` ends with status 0: 350 tests passed and 0 failed over 16 test targets, run again with the member boxed; `cargo clippy -p portable-conformance --all-targets --all-features --offline --locked -- -D warnings` and `cargo fmt --all -- --check` end with status 0 at the branch's head `cc5e5d2d9b`. I did not run the daemon crate's tests, which run the directory on a real build.

**What I would change.** Give a `write` step the `extra` that the other steps have, and add the one case file; the planted-fault test can then hold a fault "takes a member beside the form". A member inside a form (`{"refer": {..., "text": ...}}`) stays beyond a case file, since the form is the contract crate's closed type; a note on the crate's page that a provider's own test holds it would do.

**The limits.** The variant is planted by me in a provider of my own; I did not run the real build, which serves no `write` of this source. The prototype does not carry `extra` for a `write` sent again (`AgainCall`), for a `reach`, an `end` or a `capture`, where the format has none either.
