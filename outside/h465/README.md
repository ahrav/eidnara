# Outside seat h465 (explore, fields): the words that the case files draw from both runners

Statement O4.4 of the campaign's source: the shared acceptance cases stand as fixtures that a scripted provider and the
real build both run, and each joint test result names the host revision, the Eidnara build and the contract version.

The idea comes from chip verification: a reference model and the device under test are driven by one stimulus, a
scoreboard compares their outputs, and functional coverage counts which values of the specification the stimulus drew.
Here the scripted provider is the model, a real build the device, the case files the stimulus, and a bin is a word that
an answer of the contract can carry.

Host x86_64, default branch at `77cc66a206`, 31 December 2026. The requests of the seat hold the findings:
`OUTSIDE-explore-words-drawn`, `OUTSIDE-explore-no-label-through-an-alias`, `OUTSIDE-explore-a-report-lists-its-words`,
`OUTSIDE-explore-result-table` and `OUTSIDE-explore-result`.

## Where the code stands

- `crates/daemon/tests/portable_build/outside_h465.rs`: the recorder at the suite's provider interface, the planted
  faults, the ledger of the words and the comparison answer by answer, and the tests that write the records here.
- `crates/portable-conformance/src/drawn.rs`, with `Report::drawn` in `suite.rs` and `tests/drawn.rs`: a report lists
  the words that its run's answers held.
- `cases/`: five case files of the seat's own, run by a test of the first file.
- `mutant-*.patch`: four faults of a label, one line of the gateway each, which the second request applies in the
  working tree, runs and puts back. `three-finds-state-their-sources.patch`: four expectations of three case files,
  run and not applied.

## To run it again

```
export PATH=/opt/node/line-24/bin:$PATH
OUT=<a directory>; SCRATCH=<a directory of your own under $TMPDIR>
H465_OUT=$OUT TMPDIR=$SCRATCH cargo test --locked -p daemon --test portable_build -- outside_h465
cd $OUT
awk -f simple.awk scripted.v1.tsv scripted.v2.tsv tip.v1.tsv tip.v2.tsv pinned.v1.tsv > simple.tsv
awk -f words.awk defined.tsv simple.tsv > words.tsv
awk -f crosses.awk scripted.v1.tsv scripted.v2.tsv tip.v1.tsv tip.v2.tsv pinned.v1.tsv > crosses.tsv
awk -f answers.awk scripted-both.v1.answers.tsv scripted.v2.answers.tsv other=1 tip.v1.answers.tsv tip.v2.answers.tsv
awk -f answers.awk scripted.v1.answers.tsv other=1 pinned.v1.answers.tsv
```

The `awk` and `jq` files stand in this directory; give each by its path. Without `H465_OUT` the seven tests that write
records do nothing, and the five that assert run: about 91 s together on this host.

## The files

- `defined.tsv`: the 64 words that an answer can carry, by operation and kind, read off
  `crates/portable-contract/src/answer.rs`.
- `simple.awk`, `words.awk`, `crosses.awk`, `parted.awk`, `answers.awk`, `expected.jq`: the tables' programs.
- `records/<runner>.<set>.tsv`: one line for each case file and bin (runner, set, place, file, result, operation,
  version of the binding, place in the answer, word, count). `scripted` is `ScriptedProvider::new()` under `fixtures`
  and `optional_operations().with_write()` under `fixtures-version-2`; `scripted-both` is `both_versions()`; `tip` is a
  debug build of the commit; `pinned` is the pinned build of release 1.
- `records/<runner>.<set>.answers.tsv`: each statement, store state and answer in its order, with names in the place of
  handles, keys, revisions and work ids.
- `records/<runner>.<set>.report.json`: the run's report, as the prototype writes it.
- `records/words.tsv`, `crosses.tsv`, `answered-expected.txt`, `expected.tsv`: the tables.
- `records/answer-by-answer.tsv`: the runner of the generated lane over every case file.
- `records/planted.tsv`, `planted-runs.tsv`, `planted-situations.tsv`: the planted faults by file, by whole run, and
  by whole run with each fault confined to one version of the binding and one class of the source.
- `records/one-file-deep.txt`, `bounds-table.tsv`, `stated-table.tsv`: the crosses that one file alone draws from both
  runners, and what the case files' requests state against the contract's bounds (`bounds.jq`, `stated.jq`,
  `bounds.awk`).
- `requests/`: the seat's requests as filed.
- `records/mutant/`: what the test targets printed on the gateway with the patch applied, and on the unchanged tree.

Four runs of the five recorded runs gave the same bytes for every sample file.
