OUTSIDE use: table of mistakes (part 2 of the bet): 70 ordinary mistakes of a case's author and what the suite answers

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h448 (use, ergonomics; O4.4), host x86_64 by `uname -m`, default branch at `0c8b9e4804`, debug build, 31 December between 15:25 and 16:45 UTC. The base file is `outside/h448/cases/base/shared-case-2-corrected-twice.json` on the branch `eid-outside/eid-1/outside-h448-ergonomics`: a new shared case of 14 steps, one step a line. Each row changes one thing in it (the edit is one `sed` line of `outside/h448/mistakes.sh`), puts the file alone into a directory and gives the directory to `load_cases` and, where the loader takes it, to `run` on `ScriptedProvider::new()` through `outside/h448/author` (`h448-author <dir> release`). The rows that the loader took ran a second time as one directory on a real build of the checkout (`outside/h448/taken.sh`, through one ignored test that the branch adds to `crates/daemon/tests/portable_build.rs`; its report names `contract_version` 1, `bound_versions` [1, 2], `build` `737453485686d4f49e70fffdb4e33cdea9b2462cd2f781c44282e3f0583353d7`, `host_revision` `h448-author`). Each row ran once; the whole table taken a second time with the same build gave the same bytes. The words stand word for word in `outside/h448/records/mistakes/<id>.txt`, the table as tab-separated values in `table.tsv`, the two runs of the taken rows in `taken.scripted.json` and `taken.real-build.json`. This text replaces the one of 15:50 UTC, which held 67 rows; rows 68 to 70 are new and no other row changed.

**Counts.** 70 mistakes and the base file. The loader refused 58 and took 12.

- Of the 58 refusals, every one names the entry it refuses. 24 give a line and a column, 17 a step counted from 0, 11 are about the entry itself (extension, subdirectory, link, editor's file, second file of one case name, unreadable file), 3 speak of the case as a whole (16, 17, 18), and 3 name no place in the file (14, 57, 58: `OUTSIDE-use-refusal-with-no-place-in-the-file`). 8 list the words that would be right (`expected one of …`: 05, 06, 07, 08, 09, 12, 40, 45).
- Three refusals speak of a source or a Read where the gateway or the Bind is wrong (22, 25, 63: `OUTSIDE-use-refusal-names-a-source-where-a-gateway-is-wrong`).
- Of the 12 taken: 5 pass on both runners and are no mistake by the contract (11: a category is a free string; 43: CR LF is JSON's own white space; 51: under version 1 a second principal of the workspace reads its memory; 68 and 69: a Bind may ask a word that no build lists). 1 fails on both at the right step with the same words (54). 1 is a file of version 2 that the release set's provider does not serve and the real build passes (31). 4 are taken in silence and leave a case that a runner never runs: 30, 53 and 56 are `not_served` on both runners, 55 passes on the scripted provider and is `not_served` on the real build (`OUTSIDE-use-leftover-capability-runs-on-one-runner`). 1 passes on the scripted provider and fails on the real build (70: `OUTSIDE-use-runners-part-on-a-puts-writer`).

**Columns.** id | the mistake | refused or taken | five marks | the words. The five marks of a refusal: the words name the entry; give a line and a column; give a step; hold the wrong word; hold the right word (`y`, `n`, or `-` where the row has no such word). The words are the loader's reason behind the entry's path; where the entry is not the case file, its name stands in the words.

```
00 | the base file, as written | taken | ----- | scripted provider: pass; real build: pass
01 | a comma behind the last step | refused | yyn-- | trailing comma at line 19 column 3
02 | a byte-order mark at the head of the file | refused | yyn-- | expected value at line 1 column 1
03 | a comment line between two steps | refused | yynn- | expected value at line 10 column 5
04 | the limit written as a string | refused | yynyn | invalid type: string "5", expected u32 at line 8 column 87
05 | the case member capability misspelled | refused | yynyy | unknown field `capabilty`, expected one of `name`, `capability`, `scan_bound`, `steps` at line 3 column 13
06 | the member deadline_ms of a Find written deadline | refused | yynyy | unknown field `deadline`, expected one of `gateway`, `query`, `sources`, `limit`, `deadline_ms`, `candidates`, `handle_of`, `extra`, `name`, `expect` at line 8 column 97
07 | the statement find written finds | refused | yynyy | unknown variant `finds`, expected one of `workspace`, `put`, `correct`, `retire`, `erase`, `delete`, `caution`, `hide`, `store`, `bind`, `reach`, `end`, `write`, `capture`, `find`, `read`, `close` at line 8 column 12
08 | the expectation includes written include | refused | yynyy | unknown field `include`, expected one of `refused`, `count`, `user_stated`, `includes`, `excludes`, `all_or_none`, `labels`, `before`, `references`, `sources`, `equal_to`, `prefix_of` at line 8 column 140
09 | the outcome content written contents | refused | yynyy | unknown variant `contents`, expected one of `content`, `changed`, `missing`, `denied`, `unavailable` at line 9 column 134
10 | the freshness current written fresh | refused | yynyn | [{"freshness":"fresh","outcome":"complete","source":"memory"}] is no value the contract defines at line 8 column 233
11 | the category DECISION in lower case | taken | ----- | scripted provider: pass; real build: pass
12 | the statement find written Find | refused | yynyy | unknown variant `Find`, expected one of `workspace`, `put`, `correct`, `retire`, `erase`, `delete`, `caution`, `hide`, `store`, `bind`, `reach`, `end`, `write`, `capture`, `find`, `read`, `close` at line 8 column 11
13 | the member limit twice in one Find | refused | yyny- | an object names "limit" twice at line 8 column 97
14 | the capability written as null | refused | ynny- | the file writes a value by position, as an explicit default or null, or a word as an object
15 | no name | refused | yyn-y | missing field `name` at line 19 column 1
16 | an empty name | refused | ynn-y | the case has no name
17 | an empty list of steps | refused | ynn-n | the case names a capability and expects no Bind to be accepted
18 | a workspace and a put, and no call | refused | ynn-- | the case names a capability and expects no Bind to be accepted
19 | a Find that expects nothing | refused | yny-y | step 3: an unnamed call expects nothing of its answer
20 | a Find with no expect member | refused | yyn-y | missing field `expect` at line 8 column 107
21 | a Read of a memory that no step states (vlave) | refused | ynyyn | step 4: "vlave" is not declared before this step
22 | a Find on a gateway that no Bind names (frist) | refused | ynynn | step 3: a source the binding does not allow answers denied
23 | a put into a workspace that no step states (shard) | refused | ynyyy | step 1: "shard" is not declared before this step
24 | a second Bind of a gateway that no close ended | refused | ynyyy | step 8: "first" holds a binding already, so a Bind on it is refused with already_bound
25 | a Read on a gateway behind its close | refused | ynyn- | step 5: a Read the binding does not allow answers denied
26 | a count of 2 where one memory stands | refused | ynyyn | a Find's count passes the memories its pool holds: the Finds at steps 3
27 | content expected of a pair behind a correction | refused | ynyyn | step 10: content names the memory read at its latest pair
28 | a limit of 0 with a result expected | refused | ynyny | step 3: the expected results cannot fit the count and the limit
29 | a deadline of 0 ms with a result expected | refused | ynynn | step 3: the call's request is malformed, so it is refused
30 | a Bind that offers version 3 and expects bound | taken | ----- | scripted provider: not_served, capability:version:3; real build: not_served, capability:version:3
31 | both Binds offer version 2, run as the release set is | taken | ----- | scripted provider: not_served, capability:version:2; real build: pass
32 | the file named .jsn | refused | ynnyy | shared-case-2-corrected-twice.jsn: a case directory holds regular `.json` files alone, and no link
33 | the file named .JSON | refused | ynnyy | shared-case-2-corrected-twice.JSON: a case directory holds regular `.json` files alone, and no link
34 | the file in a subdirectory of the case directory | refused | ynny- | shared: a case directory holds regular `.json` files alone, and no link
35 | a copy of the file under a second name, the case name unchanged | refused | ynnny | a second case is named "shared case 2, corrected twice: a pair that a search answered ahead of two corrections reads changed behind a restart, and the latest pair reads the second correction"
36 | an editor backup beside the file (name ends in ~) | refused | ynny- | shared-case-2-corrected-twice.json~: a case directory holds regular `.json` files alone, and no link
37 | an editor swap file beside the file | refused | ynny- | .shared-case-2-corrected-twice.json.swp: a case directory holds regular `.json` files alone, and no link
38 | a README.md beside the file | refused | ynny- | README.md: a case directory holds regular `.json` files alone, and no link
39 | the file is a symbolic link to a file kept elsewhere | refused | ynny- | a case directory holds regular `.json` files alone, and no link
40 | the key of a Read written as the memory name alone | refused | yynyy | unknown variant `valve`, expected one of `first`, `latest`, `ahead`, `unwritten`, `host` at line 9 column 68
41 | two cases in one file, as a list | refused | yyn-- | invalid type: map, expected a string at line 2 column 0
42 | an empty file | refused | yyn-- | EOF while parsing a value at line 1 column 0
43 | lines that end in CR LF | taken | ----- | scripted provider: pass; real build: pass
44 | a file that its owner cannot read (mode 000) | refused | ynn-- | Permission denied (os error 13)
45 | the store state restarted written restart | refused | yynyy | unknown variant `restart`, expected one of `unavailable`, `restarted`, `behind` at line 13 column 23
46 | a close and a store state in one step | refused | yyn-- | expected value at line 12 column 34
47 | the limit written 5.0 | refused | yynyy | invalid type: floating point `5.0`, expected u32 at line 8 column 87
48 | a Find that includes a memory no step states (vlave) | refused | ynyyn | step 3: "vlave" is not declared before this step
49 | a second closing brace behind the case | refused | yyn-- | trailing characters at line 21 column 1
50 | the steps in braces, not brackets | refused | yyn-y | key must be a string at line 5 column 5
51 | the second Bind names the principal alcie | taken | ----- | scripted provider: pass; real build: pass
52 | both Reads behind the restart name no memory | refused | yny-y | step 10: content and changed name a memory, and no other outcome does
53 | the capability names the source memroy | taken | ----- | scripted provider: not_served, capability:source:memroy, operation:read; real build: not_served, capability:source:memroy, operation:read
54 | a query misspelled (eihgt) with one result expected | taken | ----- | scripted provider: fail, step:12, reason:the answer holds 0 results,  not 1; real build: fail, step:12, reason:the answer holds 0 results,  not 1
55 | the capability line of the file it was copied from (derived, find), which no step asks | taken | ----- | scripted provider: pass; real build: not_served, capability:source:derived, operation:find
56 | the capability names write, which no step sends | taken | ----- | scripted provider: not_served, capability:source:memory, operation:write; real build: not_served, capability:source:memory, operation:write
57 | an empty excludes list in a Find | refused | ynnn- | the file writes a value by position, as an explicit default or null, or a word as an object
58 | the capability written as a list of two words | refused | ynny- | the file writes a value by position, as an explicit default or null, or a word as an object
59 | an Emacs lock beside the file (a link that names no file) | refused | ynny- | a case directory holds regular `.json` files alone, and no link
60 | a .DS_Store beside the file | refused | ynny- | .DS_Store: a case directory holds regular `.json` files alone, and no link
61 | the store state restarted written as an object | refused | yynn- | invalid type: map, expected unit at line 13 column 28
62 | the first Bind asks no source and expects bound | refused | ynyn- | step 2: a Bind expects malformed_request exactly when its request is malformed
63 | the first Bind asks the operation reed | refused | ynynn | step 4: a Read the binding does not allow answers denied
64 | the first Bind expects bound: true | refused | yynyy | invalid type: boolean `true`, expected struct variant BindExpect::Bound at line 7 column 202
65 | a Read of a stated memory expects missing | refused | ynyyn | step 4: "valve" is live and the binding reaches and sees it, so a Read of its key is not missing
66 | the put pasted twice | refused | ynyy- | step 2: "valve" is declared twice
67 | a correct one step ahead of the put of its memory | refused | ynyy- | step 1: "valve" is not declared before this step
68 | the first Bind asks find, read and reed | taken | ----- | scripted provider: pass; real build: pass
69 | the first Bind asks the sources memory and memroy | taken | ----- | scripted provider: pass; real build: pass
70 | the put names the writer usr | taken | ----- | scripted provider: pass; real build: fail, step:1, reason:the provider failed: the seeding mode failed: eidnara-host gateway: seeding rejected (invalid: invalid_input); nothing was written
```

**What a pass leaves unestablished.** The base file is one small case of version 1; the steps that version 2 adds stand in a table of their own (`OUTSIDE-use-table-mistakes-2`). A refused file reaches no provider, so 58 rows say nothing of the real build. The marks for "wrong word" and "right word" are a search for one word that I chose for the row, and say nothing of whether a reader finds the sentence clear; where I judged that, a finding says so.
