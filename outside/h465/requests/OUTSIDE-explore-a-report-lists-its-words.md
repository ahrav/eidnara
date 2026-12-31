OUTSIDE explore: a joint result that lists the words of the contract it drew, and a ledger of the words that no case file draws from both runners (a prototype, with what two kept reports tell with it and without it)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h465 (explore, fields), host x86_64, default branch at `77cc66a206`, branch `eid-outside/eid-1/outside-h465-fields` at `ce54f0313c`. This is the idea that the two other requests of the seat rest on (OUTSIDE-explore-words-drawn, OUTSIDE-explore-no-label-through-an-alias), as a prototype in the conformance crate. It serves O4.4: each joint test result names the host revision, the Eidnara build and the contract version.

**The idea, from chip verification.** A verification run leaves two things beside pass and fail: a coverage report, which says which values of the specification the stimulus drew from the device, and a list of the holes that are waived, each with its reason, kept under version control so that a hole is closed or excused on purpose. A joint result today names who ran (three names, with `bound_versions` and the cases by name) and not what the run drew from the build. Ticket #2467 adds the case set's digest and the build's program; that names the stimulus. The words that came back are the other half.

**The prototype, in two parts.**

1. `Report::drawn` (`crates/portable-conformance/src/drawn.rs`, 256 lines; `suite.rs` +16 −3; `lib.rs` +1; 270 production lines added in all). The run wraps its provider in a provider that hands each call on and counts the words of each answer by operation and kind: a refusal, an outcome, a gap, a freshness, a label, a scope, a retention class, the reason of an operation that a binding does not serve. The report carries them as a map, as `"find outcome complete": 207`. No provider, no case file, no trait and no other member of the report changes; one helper of the crate's tests that writes a report out whole gains the member.
2. The ledger, a test of the daemon's crate (`outside_h465_both_runners_answer_each_shared_file_alike_and_each_word_is_drawn_from_both_or_listed`, in `crates/daemon/tests/portable_build/outside_h465.rs`): it holds the 26 of the contract's 64 answer words that no case file draws from both runners, each with its reason, and fails where a listed word is drawn from both, where a word is neither drawn nor listed, and where an answer holds a word outside the 64.

**Checks, each with what it printed.**

- `cargo test --locked -p portable-conformance --no-fail-fast`: every target `ok`, among them `tests/drawn.rs` (`1 passed`), `tests/suite.rs` (`56 passed`), `tests/through_client.rs` (`40 passed`), `tests/through_program.rs` (`53 passed`), `tests/release.rs` (`5 passed`), `tests/version_2.rs` (`38 passed`), the unit tests (`33 passed`); the command's exit status was 0.
- `cargo test --locked -p daemon --test portable_build --test portable_gateway --no-fail-fast`: `test result: ok. 69 passed; 0 failed … finished in 90.85s` and `test result: ok. 383 passed; 0 failed … finished in 46.13s`.
- Under the repository's runner, `cargo nextest run --profile ci --locked -p daemon --test portable_build -E 'test(/outside_h465/)'`: `Summary [  91.119s] 11 tests run: 11 passed (2 slow), 58 skipped`. The two slow ones are the seat's tests of the wrong builds, each two runs of a directory on a real build; the ledger's test took 48.807 s. The file has since gained a twelfth test, which writes a record alone.
- `cargo fmt --all -- --check`, `cargo clippy --locked -p portable-conformance --all-targets --all-features`, `cargo clippy --locked -p daemon --test portable_build --all-features` and `RUSTDOCFLAGS="-D warnings" cargo doc --locked -p portable-conformance --no-deps` printed no finding.
- `tests/drawn.rs` takes its expected values from outside the code it tests: the 27 words and their counts for the release's cases on the scripted provider are those that the seat's recorder, a second implementation at the provider's interface with its tables made by `awk`, gave for the same run (`outside/h465/records/words.tsv`). The two agreed at the first run of the test, word for word and count for count. The ledger's test holds the same for a real build: the words that each report lists are the words that the recorder kept, for both runners under both directories.

**What two kept reports tell, without the member and with it.** The five reports of the seat's runs, from the files `outside/h465/records/*.report.json` as the prototype writes them (`jq -c '{contract_version, bound_versions, build: .build[0:12], host_revision, words: (.drawn|length), places: ([.drawn[]]|add)}'`):

```
scripted.v1	{"contract_version":1,"bound_versions":[1],"build":"scripted-pro","host_revision":"outside-h465","words":27,"places":1207}
scripted.v2	{"contract_version":1,"bound_versions":[1,2],"build":"scripted-pro","host_revision":"outside-h465","words":50,"places":2672}
tip.v1	{"contract_version":1,"bound_versions":[1],"build":"d8ffc6483629","host_revision":"outside-h465","words":22,"places":972}
tip.v2	{"contract_version":1,"bound_versions":[1,2],"build":"d8ffc6483629","host_revision":"outside-h465","words":36,"places":1389}
pinned.v1	{"contract_version":1,"bound_versions":[1],"build":"560a3d1ae62e","host_revision":"outside-h465","words":22,"places":929}
```

Without the member, a reader of the scripted provider's report and of the tip's build's report of one directory learns which cases were not served and for want of which capability. With it, one line over the two files names what the host has seen from the scripted provider alone:

```
jq -n -r --slurpfile a scripted.v2.report.json --slurpfile b tip.v2.report.json '($a[0].drawn|keys) - ($b[0].drawn|keys) | .[]'
bind retention reference;bind unsupported_reason needs_inference;capture outcome accepted;capture outcome expired;capture outcome idle;capture outcome taken;capture outcome work;find freshness stale;write outcome changed;write outcome missing;write outcome unavailable;write outcome written;write refusal malformed_request;write refusal write_id_reused;
```

and for `fixtures`: `find freshness stale;find label disputed;find label outdated;read label disputed;read label outdated;` (the lines joined by `tr`). For a host's team that is the list of the words which its client has met from a model alone: 14 of 50 under version 2's directory, 5 of 27 under the release's. The same holds for a second repository that runs the suite on the pinned build: its joint result then says by itself that it stands for 22 words.

**What it costs.** 270 production lines in the conformance crate and one member of the report's JSON; no further run, since the count rides on the run that the suite makes anyway (about 2,700 increments of a map in the largest run here; I measured no time, and none would show beside the 48 s of the real build's runs). The ledger costs no run either where it wraps the two standing runs of the directories on a real build; as the prototype stands it makes two runs of its own, 49.03 s on this host.

**What it does not do, and what I leave open.** The list says that a word was drawn, not by which road; the cross table of the first request says more and stays a measurement. A word that the crate does not encode is not listed, so a later build's new word shows in `passed_over` and not here. The member name `drawn`, the key's form (`operation kind word`) and whether the counts or the words alone belong in a joint result are the lead's to rule; I chose the smallest form that the two tests could pin. The ledger's reasons are seven sentences of mine. The list of the 64 words is kept by hand beside the ledger: a word that the contract gains fails the test when a runner first answers it, and a word that no runner answers is not seen, so the list wants a word of the contract crate itself (its enumerations are closed to a match from outside, and `of_reach` in `answer.rs` shows the crate's own way to make an added word fail to build). Two smaller steps stand without either part: the case files of the second request, and the comparison answer by answer.
