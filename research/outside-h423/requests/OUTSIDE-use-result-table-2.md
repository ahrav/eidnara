OUTSIDE use: result table, part 2 (each sentence of the documents on `host_references` held against a run; for and against O3.2; what is not established)

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h423 (use, usability; O3.2), tip `4a6ff1b9eb`, host x86_64. Lines are those of `docs/portable-contract.md` at the tip unless a row says otherwise. "Probe" is `cargo run --offline --bin probe` in `research/outside-h423/second` (parts A to H; `out/probe.txt`; two runs, equal but for the scripted provider's random keys of `memory` in part H); "day" is the scripted day of part 1. Every run that has a `refer` taken is on the scripted provider. Verdicts: **held** (a run shows what the sentence says), **the host's** (a duty that only a host can keep; my host kept it, and no provider can check it), **incomplete** or **misleads** (with the finding that says how), **not runnable** (by a person with what is published).

### E. The sentences

| lines | the sentence, in brief | the run | verdict |
| --- | --- | --- | --- |
| 10 to 11 | version 2 defines `write`, which "hands in or retires a reference of `host_references`" | `first`: `written`; tip build: `denied` | held on the double; no real build (1950) |
| 50 | "A `capture` and a `write` of `host_references` are the host's own lines" | my host forwards none | the host's |
| 128 to 129 | "for `host_references` it must be `refer` or `retire`" | the case `reference-forms-of-each-source` passes (`report`) | held |
| 218 to 220 | the capability "lists `find` and `write`, the class `reference` and no `candidates`" | `{"source":"host_references","operations":["find","write"],"retention":"reference"}` | held |
| 535 | "An `end` of `host_references` retires no reference." | probe B: behind `ended`, a new gateway finds both pointers; day `end-first`: 6 stand | held; see the finding on `end` first |
| 576 to 577 | a host that takes a workspace from a principal "sends `end` to each gateway" | day `end-first` | misleads beside 669: no order is given |
| 597 to 603 | the host "drops every key, revision and text it holds under the affected source" | the cure in row 15 needs the list of keys | misleads for a source whose keys are the host's own |
| 668 | "a Read of it answers `denied`" | `first`: `{"request_id":"r-1","outcome":"denied"}`; both real builds too | held |
| 668 to 669 | "A host shows a reader no result ... before its own fetch ... has passed" | 149 questions, each result fetched first | the host's |
| 669 to 670 | "retires the reference when the record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again" | rows 06, 07, 09, 13, 14 | the host's; incomplete: whether to ask again, and no word on handing in (two findings) |
| 670 to 672 | an unknown outcome of a `refer`: the row `unavailable` | not run; seat h409's ground | not run |
| 672 to 673 | "a dead reference can still match and take a place at `limit`" | row 13: 32 of 32 places | held |
| 673 to 674 | "found under the principal it was handed in for, in that workspace, and under no other" | probe F: bob and alice in another workspace find nothing; the watch of every row | held |
| 689 to 691 | "`stale` wherever a term was searched"; no term: "`complete` and `current`" | every Find of the day; probe C: `""` and `"a"` answer `complete`, `current`, no result | held |
| 691 to 692 | "`complete` for it ... says nothing of the host's records" | row 13: `complete` beside 32 dead results | held as worded; incomplete for what a host passes on (finding) |
| 717 to 718 | a result "carries the key and the revision as handed in, no `label` and no `provenance`" | row 02: `doc-01` at 1 for a record at 2 | held |
| 820 to 821 | a reference matches "by the fields that its `refer` handed in"; one that matches no term "is no result"; "no term matches across two fields" | probe C: fields `["har","bor"]` are not found by `harbor`; a reference with no field is `written` and found by nothing | held |
| 880 to 881 | "The bound holds for a `reference` source ... and counts the references that stand" | probe G: bound 5, 8 standing: `partial`, `scan_bound`, `stale`; the word `late` finds 2 of 5 | held |
| 1008 | `fields`: "0 to 16 strings of at most 512 bytes together" | probe D: 16 `written`, 17 refused; 512 bytes `written`, 513 and 256 with 257 refused | held |
| 1011 | "`order` has the bounds of a revision" | probe D: 9007199254740991 `written`, 9007199254740992 refused | held |
| 1017 to 1019 | "`order` ... rises with each new hand-in, also where the revision stays"; a count "that does not fall back" | day: 0 answers other than `written` with the count kept; probe D: behind the largest order a changed record is `changed`, and behind its `retire` `missing` | held; what a fallen count costs is seat h409's |
| 1026 to 1028 | `written` names "for a `retire` or a `refer` the request's pair" | every `written` of the day | held |
| 1066 to 1072 | the section References | probe A, clause by clause: first hand-in `written`; the same again `written`; a lower order `changed` at 7; the same order with other fields `changed` at 7; a `retire` at another revision `changed`; of the pair `written`; of a key never handed in `missing`; of a retired key `written`; a hand-in of the retired key at its old order `missing`, at a higher one `written` | held, each clause |
| 1076 to 1080 | a binding made while memory is off: a `write` "answers `denied`" | the scripted provider has no such switch; no build serves the source | not runnable; and the text does not say what a Find of the source answers there |
| 1085 to 1086 | a resend "does not settle whether the first send took effect" | not run; seat h409's | not run |
| 1158 | "the keys of ... `host_references` are the host's own" | probe H: a pointer `doc-1` beside records of `memory` | held; incomplete on what a key may hold (finding) |
| 1222 | `stale`: "reread it through the host's own access for this reader instead of sending Read" | my host's fetch | the host's |
| 1225 | `changed` for a `write` of the source: "compare the pair it names with the host's own record and decide again under the rules for references" | probe A: the same order with other fields is `changed` at the host's own pair | incomplete: the section gives answers and no rule to decide by (seat h409 filed the hidden fields) |
| 1226, 1228 | `missing`: "no reference stands under the key"; `written`: "for a `refer` the caller has nothing to do" | day and probe A | held |
| 1230 | `denied` for a `write`: "the binding does not allow this write of this source, or was made while memory was off" | tip build: the build lists no capability; `end-first`: the host ended the source | incomplete: two causes named, two more met (two findings) |
| 1322 to 1325 | the client rule on which answers of a `write` fit | the published client has no `write` | not runnable with the published client |
| 1593 | a key is "the host's own key, and not a name to trust" | none | the host's |
| 1627 to 1628 | "a provider keeps identifiers and the metadata the host permits, and no content, no length of content and no digest of content" | seen from outside alone: a Find names a pointer by the words of its fields and by nothing else; the double's store is a Rust value (`Reference { order, standing }`) | held for the double by its source; not checkable on a build |
| 1630 to 1632 | "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else" | the day's count: 87 of 87 retired keys still answer `missing` at order 0, and none is found by a field's word | held |
| 1632 to 1633 | "A host hands in no field that holds content ... The provider keeps a field as it was sent and cannot tell a name from content." | probe E: a field with the body's first sentence is `written` and found by its words | held; the duty is the host's |
| 1950 | "This build serves no `reference` source." | tip build, part B of table 1 | held |
| README 1329 to 1333 | the suite's test serves the cases; the daemon's test's "report names each case that needs one, or that source, as not served" | both tests pass; `report`: 42 not served, 10 for the source | held; no command is given and the report is not printed (finding) |
| crate page, lines 33 to 36 | "The run holds each result of that source to a pair that stands for its binding's workspace and principal" | `report`: 83 of 83 on the double | held |

Count: 38 rows. Held 25 (three of them also incomplete in what they leave to the host or the reader: 691, 1158 and the README's); the host's 5 (one of them, 669, incomplete); incomplete or misleading as the first verdict 4 (576, 597, 1225, 1230); not run or not runnable 4 (670, 1076, 1085, 1322). Seven sentences of the contract in all are named in a finding as incomplete or misleading: 576, 597, 669, 691, 1158, 1225 and 1230. No sentence was contradicted by a run: the double does what the text says wherever I asked it.

### F. For and against the statement O3.2

"A reference-only source leaves identifiers and permitted metadata alone in the store, and the host rechecks access and fetches the current revision when needed."

**For.** (1) On the one thing that serves the source, a pointer is found by the words of its fields and by nothing else, a result carries the host's pair and no text, and behind a `retire` the key is known and no field finds it (87 of 87). (2) A host written from the landed sentences showed each reader only what its own fetch passed, at the record's present revision, in each of 149 questions under three readings, also where the provider named an older revision (33 of 49 questions under `letter`), where the pointer was dead (80 dead results met in each reading, each retired, none shown) and across the host's and the store's restart. (3) With the retires sent ahead of any `end` and with a hand-in at each change (`careful`), the provider held at every row exactly the fields that the host's records permit each reader: 0 stale, 0 absent, and 0 dead but for the pointers of records removed behind the host's back.

**Against.** (1) No build that a person can install serves the source; both halves hold on paper and in a test double that takes no line. (2) A host that keeps every written duty and adds none leaves fields at the provider that it no longer permits, 6 of 54 at their peak and 4 at the day's end, and a reader is not shown a record by its present title (0 of 1). (3) `end` sent ahead of the retires, which no sentence forbids and one sentence invites, leaves the key, the revision and the fields of six records standing for a reader whose access has ended, until a gateway is bound in her name. (4) A reader who may read five records is shown none at the first question behind 32 dead pointers, beside the word `complete`. (5) The identifiers of an ended access stay for as long as the store stands, no documented act takes them out, and the text lets a key hold what a field may not.

### G. What a pass of mine leaves unestablished

A real build of the source, and with it: what a secret's known form in a field does, what an operator's erase, delete, archive and export do to a pointer, the time of a `refer`, and whether "the key or a digest of it" is kept. A host of several processes and a count that fell back (seat h409 ran these on the double). The program road of `ThroughProgram` (seat h414). What a person, and not a model's session, reads from the paragraph at 668. What a real model does with an empty answer beside `complete`. A binding made while memory is off. A second workspace of one project (the case `reference-of-its-principal` holds it).

### H. The runs

All from `research/outside-h423/second` on the branch, with `CARGO_TARGET_DIR=../../../target`: `cargo run --offline --bin first`; `--bin day -- letter|careful|end-first <dir>` (each twice, equal); `--bin probe` (twice); `--bin report`; `--bin scale <readers> <records>`; `--bin needs`; `--bin gateway` under `PATH=/opt/node/line-24/bin:$PATH bun run walk.ts ../../../target/debug/gateway` (twice, equal). On the real builds, with a data root of the seat's own of 34 and 39 bytes and a configuration directory of the seat's own: `bin/gw.sh <tag> <lines file>` (one gateway, each line in turn), `bin/fan.sh 100 <tag>` (three runs), `bin/held.sh <K> <tag>` (K of 14, 15 and 16; eight runs). The repository's own tests named in part A, each once. Records under `research/outside-h423/out/`.
