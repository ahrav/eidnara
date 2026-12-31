OUTSIDE explore: result table of seat h465, part 2 of 2: the words by runner, the planted faults, the decisions, and what was left

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h465 (explore, fields), host x86_64, default branch at `77cc66a206`, branch `eid-outside/eid-1/outside-h465-fields` at `9956e93e39`. Part 1 lists each thing tried.

**The words.** For each of the 64 words that an answer can carry: the count of case files that pass in the run and drew the word there, under `fixtures` (1) and `fixtures-version-2` (2), on the scripted provider (`s`), the tip's build (`t`) and the pinned build (`p`); `joint` counts the files that pass on the scripted provider and on the tip's build and drew the word from both; `e` counts the files whose expectations state the word for that operation, as a string or as a member's name (a search, `expected.jq`).

```
operation kind word | s1 | s2 | t1 | t2 | p1 | joint | e1 | e2
bind refusal unsupported_version | 2 | 0 | 2 | 0 | 2 | 2 | 2 | 0
bind refusal malformed_request | 1 | 1 | 1 | 1 | 1 | 2 | 1 | 1
bind refusal directory_unresolved | 2 | 0 | 2 | 0 | 2 | 2 | 2 | 0
bind refusal reserved_path_present | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
bind refusal daemon_unreachable | 3 | 1 | 3 | 1 | 3 | 4 | 3 | 1
bind refusal already_bound | 2 | 2 | 2 | 2 | 2 | 4 | 2 | 2
bind refusal daemon_busy | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
bind outcome bound | 50 | 83 | 41 | 41 | 38 | 82 | 50 | 83
bind retention reference | 0 | 78 | 0 | 0 | 0 | 0 | 0 | 1
bind retention transient | 0 | 78 | 0 | 37 | 0 | 37 | 0 | 2
bind retention durable | 0 | 78 | 0 | 37 | 0 | 37 | 0 | 2
bind unsupported_reason needs_inference | 0 | 2 | 0 | 0 | 0 | 0 | 0 | 2
find refusal malformed_request | 2 | 5 | 2 | 5 | 2 | 7 | 2 | 5
find outcome complete | 47 | 79 | 38 | 39 | 35 | 77 | 45 | 72
find outcome partial | 3 | 3 | 1 | 2 | 1 | 3 | 3 | 3
find outcome denied | 3 | 16 | 3 | 13 | 3 | 16 | 3 | 16
find outcome unavailable | 5 | 4 | 5 | 3 | 5 | 8 | 5 | 4
find gap scan_bound | 3 | 3 | 1 | 2 | 1 | 3 | 3 | 3
find gap deadline | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
find gap read_interrupted | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
find freshness current | 48 | 74 | 39 | 39 | 36 | 78 | 46 | 70
find freshness stale | 5 | 10 | 0 | 0 | 0 | 0 | 5 | 4
find label inferred | 42 | 69 | 33 | 37 | 32 | 70 | 2 | 1
find label outdated | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0
find label disputed | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0
find scope workspace | 0 | 62 | 0 | 31 | 0 | 31 | 0 | 0
find scope principal | 0 | 6 | 0 | 4 | 0 | 4 | 0 | 0
read refusal malformed_request | 2 | 4 | 2 | 4 | 2 | 6 | 2 | 4
read outcome content | 30 | 56 | 26 | 28 | 26 | 54 | 30 | 52
read outcome changed | 6 | 12 | 5 | 4 | 5 | 9 | 6 | 12
read outcome missing | 12 | 19 | 10 | 10 | 10 | 20 | 12 | 19
read outcome denied | 6 | 12 | 6 | 11 | 5 | 17 | 6 | 12
read outcome unavailable | 4 | 1 | 4 | 1 | 4 | 5 | 4 | 1
read label inferred | 30 | 56 | 26 | 28 | 26 | 54 | 2 | 0
read label outdated | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0
read label disputed | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0
read scope workspace | 30 | 54 | 26 | 26 | 26 | 52 | 0 | 0
read scope principal | 0 | 4 | 0 | 2 | 0 | 2 | 0 | 0
reach refusal malformed_request | 0 | 2 | 0 | 2 | 0 | 2 | 0 | 2
reach refusal directory_unresolved | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 1
reach refusal reserved_path_present | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
reach refusal daemon_unreachable | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 1
reach refusal daemon_busy | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
reach outcome reached | 0 | 23 | 0 | 21 | 0 | 21 | 0 | 23
reach outcome denied | 0 | 10 | 0 | 10 | 0 | 10 | 0 | 10
end refusal malformed_request | 0 | 1 | 0 | 1 | 0 | 1 | 0 | 1
end outcome ended | 0 | 6 | 0 | 5 | 0 | 5 | 0 | 6
end outcome denied | 0 | 3 | 0 | 3 | 0 | 3 | 0 | 3
write refusal malformed_request | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1
write refusal write_id_reused | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 3
write refusal record_protected | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
write outcome written | 0 | 25 | 0 | 0 | 0 | 0 | 0 | 15
write outcome changed | 0 | 9 | 0 | 0 | 0 | 0 | 0 | 7
write outcome missing | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 7
write outcome denied | 0 | 11 | 0 | 8 | 0 | 8 | 0 | 11
write outcome unavailable | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1
capture refusal malformed_request | 0 | 2 | 0 | 1 | 0 | 1 | 0 | 2
capture outcome accepted | 0 | 7 | 0 | 0 | 0 | 0 | 0 | 7
capture outcome idle | 0 | 3 | 0 | 0 | 0 | 0 | 0 | 3
capture outcome work | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 6
capture outcome taken | 0 | 6 | 0 | 0 | 0 | 0 | 0 | 6
capture outcome expired | 0 | 1 | 0 | 0 | 0 | 0 | 0 | 1
capture outcome denied | 0 | 7 | 0 | 5 | 0 | 5 | 0 | 7
capture outcome unavailable | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0
```

Release 1 as it is published: the 37 case files of the tag `contract-release-1` stand at the tip with the same bytes (`cmp` of each against `git show contract-release-1:…`: 0 differ). Over those 37 the pinned build passes 31 and is not served 6, as the README says, and of the 31 words that version 1 defines for an answer the files draw 22 from the pinned build, 5 from the scripted provider alone (`stale`, and `outdated` and `disputed` in a Find and in a Read) and 4 from neither (`daemon_busy`, `reserved_path_present`, `deadline`, `read_interrupted`).

Read with the `e` columns: the label `inferred` is answered in 42 and 69 files by a Find and in 30 and 56 by a Read, and stated by 2 and 1, and by 2 and 0. The scope words are stated by no expectation and held by a rule of the run, which fails a provenance that is not the memory's. No rule of the run holds the label of a memory under no stated caution: with every label of a Find taken away the files fail only where one states a label or counts the user's own statements (2 of 42, 5 of 69).
The planted faults, each a change of one member in every answer that holds it. `changed` counts the files in which the fault changed an answer and `pass` those of them that still pass, on the scripted provider that serves every file; `run` is the verdict of the whole run of the directory on the scripted provider that lists what the tip's gateway lists.

```
fault | changed v1 | pass v1 | changed v2 | pass v2 | run v1 | run v2
FindLabelDropped | 42 | 40 | 69 | 64 | fails | fails
ReadLabelDropped | 30 | 28 | 56 | 52 | fails | passes
FindResultsReversed | 21 | 14 | 22 | 20 | fails | fails
FindCompleteSaidPartial | 47 | 2 | 79 | 7 | fails | fails
FindCurrentSaidStale | 46 | 2 | 74 | 4 | fails | fails
FindLastResultDropped | 44 | 0 | 79 | 1 | fails | fails
ReadSourceKindAnother | 30 | 0 | 56 | 10 | fails | fails
ReadLineageAnother | 30 | 0 | 56 | 10 | fails | fails
ReadCategoryAnother | 30 | 0 | 56 | 4 | fails | fails
ReadRationaleLonger | 30 | 0 | 56 | 4 | fails | fails
FindUnavailableSaidDenied | 5 | 0 | 4 | 0 | fails | fails
FindAuthorDropped | 0 | 0 | 24 | 0 | no change | fails
ReadAuthorDropped | 0 | 0 | 22 | 0 | no change | fails
ReadMissingSaidDenied | 12 | 0 | 19 | 0 | fails | fails
ReadUnavailableSaidMissing | 4 | 0 | 1 | 0 | fails | fails
ReadChangedNamesTheNextRevision | 6 | 0 | 12 | 0 | fails | fails
BindListsAFurtherVersion | 2 | 0 | 0 | 0 | fails | no change
BindNamesAnotherPrincipal | 50 | 0 | 83 | 0 | fails | fails
```

Under what the tip's gateway lists, the runs of `fixtures-version-2` that fail do so in one file for a Find's label (`capture-of-an-alias-binding.json`) and for a Read's `unavailable` (`coverage-of-each-source.json`), and in two for a Find's order; under `fixtures` a label fails two files, of which a real build is served one (`label-inferred.json`).

How deep the joint coverage is: of the 183 crosses of an answer (operation, version of the binding, place, word; without what a Bind lists), 124 are drawn from both runners, 46 of them by one file alone and 18 by two (`outside/h465/records/one-file-deep.txt`). Among the 46: `unavailable` of a Find on `memory` and of a Read through an alias under version 2, `partial` with `scan_bound` on `memory` under each version, the two refusals of a `reach`, and a result through an alias that is a principal's own.

**The stimulus side, from the files alone** (a search of the requests and statements of the 134 files with `outside/h465/bounds.jq`; no run). Of the bounds of the contract's table the case files state a value at a bound for four fields: a Find's `limit` (32 in one file, with 0 and 33 refused), a Find's `deadline_ms` (5,000 in six files, with 0 and 5,001 refused in one; every other Find states 1,000), a candidate's `revision` (2^53 - 1 in one file) and a put's `lineage` (4,097 bytes, one over the bound, in two files). Elsewhere the largest that any file states: 9 entries of a list of 16, 14 bytes of a name of 256, 15 of a word of 64, 26 bytes of a query of 4,096, 3 candidates of 1,024, 2 search fields of 16 with 59 bytes of 4,096, 21 bytes of a key of 512, 108 bytes of a text field of 512 KiB, 68 bytes of a `write`'s content of 128 KiB, 3 parts of an offer of 32 (`records/bounds-table.tsv`). The contract crate's `tests/bounds.rs` names each of these bounds for the decoder that both runners share, so this is no hole of the suite by itself. It says that no case file holds a provider to a record or an answer at a bound, but `read-out-of-bounds.json`, and that no Find of a case file states a deadline that a provider could miss.

**Decisions of the seat**, each as the owner's rules leave it to the session:

1. Which words count. I took the 64 that the contract crate encodes for an answer, by operation: the refusal words that each operation's encoder lets through, the outcome words with `bound`, and the gap, freshness, label, scope, retention and reason words. The open sets (a capability's operations by source, a source kind) stand in the cross table alone. Reason: a list that a reader can check against one file, `answer.rs`.
2. Which scripted provider is the model. `ScriptedProvider::new()` for the release's directory, as the suite's own tests run it, in the table of the words; `both_versions()` in the comparison with the tip's build, since a refused Bind lists the versions served; `optional_operations().with_write()` for version 2's directory. Reason: each is the mode that the crate's page names for that use.
3. What the comparison names. Handles, keys of `memory`, their revisions and work ids are named by their order; a key and a revision of `host_records` and `host_references` stand as they are, since the host chose them. Reason: a name in the place of a host's own revision would hide a build that answers another one.
4. Where the prototype stands. The recorder, the ledger and the faults are tests of the daemon's crate; `Report::drawn` is 270 lines of the conformance crate; the five case files stand in `outside/h465/cases` and in no directory of the product. Reason: no change of a ticket's files, and one build tree.
5. The checkout stood at `ec3143933c` of 19 December; I moved it to the tip of the remote, `77cc66a206`, and cut the branch there. Reason: the goal's line "Read the tip of your minute".
6. I ran no review panel and opened no pull request, by the lead's bounds.

**Avenues not taken**, one line each:

- The stimulus side of the same coverage, run and not only read: bins at the bounds of the contract's table for requests and stored records, with the recorder at the same interface, and case files at the bounds on both runners. What prompted it: the paragraph above, and `out-of-range.json:14`, the one Find at two upper bounds, which states no `sources`.
- Coverage counted inside the gateway over every test of the repository: which words a process of `eidnara-host gateway` has written under any test. What prompted it: `deadline` and `read_interrupted` are held over a fixture daemon, and by my search no test expects either from a process.
- The generated lane's runner taught `reach` and `end`: it would hold up to 19 more files answer by answer with no recorder, those of `fixtures-version-2` whose steps are the lane's and a `reach` or an `end` alone. What prompted it: 17 files that it does not carry for a `reach` and 3 for an `end`, operations that the tip's build serves.
- More one-line faults in the gateway for the members that hang on one file: a Find's label on `memory` under version 2, a Read's `unavailable` under version 2. What prompted it: the second table above.

**What stays unestablished.** One host, one debug build of the tip and the pinned build of release 1; the files in the loader's order; counts and no times, with zero spread in four runs. The 64 words are a reading of one source file. The search of the expectations is a search of strings by operation. Four faults of one line each were made in the gateway's code and run against three to six test targets; the workspace's other tests and the TypeScript tests were not run against them. The scoreboard compares what the contract crate decodes, not the bytes of a line, and names what a provider chooses, so two providers that choose their keys or revisions wrongly in the same way read alike.

**Requests of the seat:** OUTSIDE-explore-bet (answered "received" at 18:05 UTC), OUTSIDE-explore-words-drawn (answered "received" at 18:28 UTC), OUTSIDE-explore-no-label-through-an-alias (answered "received" at 19:12 UTC), OUTSIDE-explore-a-report-lists-its-words (answered "received" at 19:38 UTC), OUTSIDE-explore-result-table (two parts, each answered "received" at 19:38 UTC), OUTSIDE-explore-result (answered "received" at 19:59 UTC), and OUTSIDE-explore-stopped-call: one call of mine, `python3 --version`, typed by mistake at about 20:02 UTC, which the host's guard stopped with status 126 before any interpreter started.
