OUTSIDE use: a report names a case by its sentence and no file, while the README and the rustdoc name cases by their files

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h569 (use, usability; O1.6), default branch at `6925c2742b7881f851db3ac8619f60f878279849`, 1 January 2027.

**What I saw.** A client's author who gets a failed case has, in the report, the case's `name` and a `step`:

```
jq -c '.cases[]|select(.result=="fail")' r3.json      (crates of the tip, the package of eidnara-2026.12.29, version 2's files)
{"name":"one Find over memory, a mapped alias and the host's own records answers one ranked list and a report for each source, and a later Find answers from its own candidates alone: the new revision, and nothing of the first","result":"fail","step":8,"reason":"the reports are [SourceReport { source: \"north\", … }], not […]"}
```

`step` is an index into the `steps` of a file, and the report names no file: `jq -c '.cases[0]|keys'` gives `["name","result"]`, and an entry of `not_served` holds `case` (the same sentence) and `capability`. The names of the 146 case files of the tip (51 and 95) are sentences of 58 to 456 characters, median 148.

The documents speak of cases the other way round. The README's section on the pinned build names 6 case files by file name (`find-stale.json`, `hide.json`, …), and the two rustdoc pages that a client's author reads (`portable_conformance`, `ThroughProgram`) name 41 by their stem, among them the ones that a client's author must know apart: "Of version 2's files `end-denied`, `end-of-an-alias` and `end-of-a-binding` go on with a gateway behind an `end` that is `denied` … A program whose client ends its gateway there … fails them with no fault of its own." To learn whether a failed case is one of those, I wrote a loop: for each file of the directory, `jq -r .name` and a comparison with the report's names (95 files; it named `coverage-of-each-source.json`, `end-of-a-binding.json`, `end-of-an-alias.json` and `reach-refused-sets-nothing.json` for the four that fail in a gateway's place). `grep -l` with the sentence works too, once its quotes are escaped.

**Where it stands.** `crates/portable-conformance/src/suite.rs`: `CaseReport { name, result }` (line 117) and `NotServed { case, capability }` (line 149). `run_dir` knows each file (`load_set`, `case.rs` near line 957, which holds `file` for a refused case's error), and since #2467 the report holds the set's count and digest in `case_set`.

**What I would change.** Either of two, the first a word of a document and the second a member:

1. One sentence in the README's paragraph on a run's report: "a case is named by the `name` of its file; `grep -lF "<the name>" <the directory>/*.json` finds the file, whose `steps` the report's `step` counts from 0."
2. A member `file` (the file's name) beside `name` in a case's entry and in `not_served` where `run_dir` ran. It changes the JSON of a joint result, so it is the lead's to weigh against the first.

**Limits.** I looked at the reports of this seat's runs alone (JSON by `serde_json::to_string_pretty(&report)`, as the README says to keep it). I did not look for a tool of the tree that maps names to files; the README names none.
