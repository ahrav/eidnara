OUTSIDE use: result table, part 2 of 3 (the two providers on the same lines, the run's report, the two real builds under the walk, and each sentence on the provider's half beside the case that holds it)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h444 (use, usability; O3.2), host x86_64, the default branch read at `0ca1ba89e8`; branch `eid-outside/eid-1/outside-h444-usability`, everything under `research/outside-h444/`.

### E. The same lines on two providers

Each probe is a case file of my own under `probes/`, run through the crate's public interface (`run_dir`) on my provider ("second") and on the crate's scripted provider in the mode its page names for version 2's cases (`ScriptedProvider::optional_operations().with_write()`, "scripted"): `./probe.sh <name>`. Two runs of all, equal (`probes-run1.tsv`, `probes-run2.tsv`). Where two probes share a letter they differ in the expectation alone.

| probe | the line asked | second | scripted | what it shows |
| --- | --- | --- | --- | --- |
| `p2` | a pointer and a memory of one workspace, an operator's `delete`, then a Find of both | pass | pass | both keep the pointer and its fields behind the delete; the memory is gone |
| `p2b` | the same day with the expectations of the specification's KTD13: behind the delete nothing is found, a `refer` at the old order is `missing`, one above it is taken | fail | fail | both find the pointer behind the delete ("step 7: the answer holds 1 results, not 0"); my provider under `deleterefs` passes it |
| `p3a` / `p3b` | three pointers, scan bound 2, one Find: the two handed in last, or the two least keys | pass / fail | fail / pass | **differ**: mine reads the latest hand-in first, the scripted one the least key first ("the references are {("doc-1", 7), ("doc-2", 7)}, not {("doc-2", 7), ("doc-3", 7)}") |
| `p4` | a `refer` at order 2^53-1, a `retire`, a `refer` again | pass | pass | both answer the last `missing`: a key retired at the highest order takes no later hand-in |
| `p5a` / `p5b` | a memory and a pointer that hold the one term alike, limit 1, the pointer's source first or the memory's first | pass / pass | fail / pass | **differ**: mine puts first the source that stands first; the scripted one answers the memory in both (`"own" is found`), since its ranking sets a memory ahead of a candidate that holds as many terms |
| `p6a` / `p6b` | a query `delt`, a field `delta` | pass / fail | pass / fail | alike: both match inside a longer word |
| `p7a` / `p7b` | a query `harbor-delta`, a field `delta` | fail / pass | pass / fail | **differ**: the scripted one takes two terms at the hyphen, mine one |
| `p8b` | a Find on a binding made ahead of a `restarted` | fail | pass | **differ**, and mine is the one that departs: the crate's page says the store stays lost to such a gateway until its close; my base, h269's script, serves it. None of the ten reference files tells (`p8a`, which expects the pointer found, is refused by the loader) |
| `p1` | a `refer` with `"extra": {"text": ...}` | pass | pass | with the prototype; at the tip the loader refuses the file ("unknown field `extra`") |
| `p1b` | a `refer` with a fifth member inside the form | refused | refused | the loader refuses it at the tip and on the branch ("unknown field `text`") |
| `proto` | the prototype's case file of the source: a `refer` with a member beside its form is refused and hands in nothing | pass | pass | and `fail` at step 2 on my provider under `refertext` ("it answers written") |
| `proto2` | the prototype's second file: the same on a binding whose Bind listed no `write` | pass | pass | and `fail` at step 2 under `refertext` ("it answers denied"); it passes on a debug build of the tip (`runs/probe-proto2-build-tip.json`) |

Three lines that the documents let both providers read their way (`p3`, `p5`, `p7`) and one where mine breaks a sentence of the crate's page that no reference file holds (`p8`). The bet expected at least two. `p3` is the finding `OUTSIDE-use-latest-first-needs-what-the-class-does-not-name.md`. `p5` is outside seat h423's avenue 3 seen from the other side: the contract's rule for equal results (line 849: "the one whose source stands earlier in the Find's `sources` comes first") never applies between a memory and a pointer on the scripted provider, so a host cannot bring a pointer ahead of a memory by the order of its sources there, and can on a provider that ranks by terms alone. `p7` is the contract's own leave ("Which parts of a query count as terms is the provider's").

### F. What the run's report tells of the pointer source

- The provider that serves the source, over the ten reference files: `"passed":true`, `"bound_versions":[1,2]`, `"not_served":[]`, `"contract_version":1` (`runs/refs-base.json`). `contract_version` is the version that the release states, as the README says; that the run held version 2's source is read from `bound_versions` and from the cases' names.
- The same provider with no pointer source (`SECOND_MUT=norefs`): `"passed":false`, 0 pass, 0 fail, 10 not served, each entry of `not_served` with `{"source":"host_references","operation":"write"}` or `find` (`runs/refs-norefs.json`). A run in which no case passed does not read as passed, so a provider's author is not told "green" for a source that was never asked. Nothing to change here.
- A provider that names the class `reference` and keeps anything at all reads `passed`: the suite holds the word of the class (`suite.rs`, lines 845 to 857 and 925 to 934) and no store. That is the finding on the missing check.

### G. The two real builds under the walk

`./build-walk.sh <name> <eidnara-host> <directory> <start arguments>`: a daemon under a data root (39 and 34 bytes of path) and a configuration directory of the seat's own, one gateway, the walk with `--unserved`, a search of the data root and of the captured logs while the daemon runs, `stop`, `status` read `stopped`, a search again. Each build twice, the answers and the 17 marker rows equal between the runs, and a third time with four revisions added as decimal text, 21 rows, 0 found again (the records under `runs/build-walk-*` are the third run's). Both daemons are stopped and their data roots removed.

| | the pinned build of release 1 | a debug build of the tip over the development payload |
| --- | --- | --- |
| program | `release/contract-build-linux-x64-gnu.tar.xz.b32`, sum checked, started as the README's block gives | `cargo build -p daemon --bin eidnara-host` at the branch (its sha256 `07074f4b…1453`), started with `--payload-dir` and the two settings of the daemon crate's own tests |
| Bind (versions 1 and 2 offered) | `bound` | `bound` |
| five well-formed `refer` and `retire` lines | `malformed_request` each | `denied` each |
| a `refer` with a text beside or inside its form, one past the bound of its fields | `malformed_request` each | `malformed_request` each |
| a `put` to the source | `malformed_request` | `denied` |
| four Finds of the source | `host_references:denied` each | `host_references:denied` each |
| a Find of `memory` by a marker | `memory:complete` | `memory:complete` |
| a Find of `host_records` with one marked candidate | not sent (no capability) | `host_records:complete` |
| a Read of the source | `denied` | `denied` |
| markers found in the data root, daemon running | 0 of 17 in 19 files, 54,502,345 bytes | 0 of 17 in 20 files, 1,776,187 bytes |
| markers found in the logs (the gateway's standard error, `start`, `status`, `stop`) | 0 of 17 in 4 files, 2,869 bytes | 0 of 17 in 4 files, 2,998 bytes |
| markers found behind the stop | 0 of 17 in 12 files, 54,332,868 bytes | 0 of 17 in 13 files, 1,606,636 bytes |

The control (`runs/build-walk-release-1-control.txt`): one memory seeded by the README's statement with a marker in its summary is found by the same search, in `kernel.sqlite-wal` while the daemon runs and in `kernel.sqlite` and one object under `kernel/artifacts/objects/` behind the stop. So the zeros are zeros of a search that reads these files. The gateway's log holds one line an answer with the request id, the outcome and two durations (`runs/build-walk-tip-gateway.err`), and nothing of a key, a field or a query.

For the statement, at the tip: the builds that a person can hold keep nothing of a host's pointer lines, of a candidate of `host_records`, or of a query, in any file under the data root or in the gateway's log. What this leaves open is in part 3.

### H. Each sentence on the provider's half, beside what holds a provider to it

"Held by" names the published file that fails the variant which breaks the sentence (table B of part 1), `reference-` left off.

| # | the sentence (line of `docs/portable-contract.md`) | held by |
| --- | --- | --- |
| 1 | the source is defined under version 2 alone (218) | `of-its-principal`, `version-1-binding` and nine more (`refv1`) |
| 2 | the capability lists `find` and `write`, the class `reference`, no `candidates` (219) | `capability` (`noclass`); the suite's rule on every Bind answer (`refread`) |
| 3 | for the source the form must be `refer` or `retire` (129) | `forms-of-each-source` (`refput`) |
| 4 | `fields`: 0 to 16 strings of at most 512 bytes together (1008) | `fields-bound` (`fieldsover`) |
| 5 | a body with any other field is refused (1013) | **no file at the tip**; the prototype's file (`refertext`) |
| 6 | a `refer` is `written` with no known order or above the last (1066) | `handed-in-again`, `order` (`anyorder`) |
| 7 | the standing one, sent again equal, is `written` (1067) | `order` and two more (`samechanged`) |
| 8 | any other `refer` is `changed`, or `missing` behind a retire (1068) | `handed-in-again`, `order` (`forgetorder`) |
| 9 | a `retire` of the standing pair takes it out; another revision is `changed` (1069) | `order` (`retireany`), `handed-in-again` and three more (`retiredfound`) |
| 10 | a `retire` of a key never handed in is `missing`, of a retired one `written` (1070) | `order` (`retiredmissing`) |
| 11 | a `write_id` is correlation alone (1071) | `handed-in-again`, `order` (`writeidrefs`) |
| 12 | a result carries the pair as handed in, no label, no provenance (717) | all ten (`reflabel`, `refprov`, `reffields`) |
| 13 | `stale` wherever a term was searched; `complete` and `current` with no term (689) | all ten (`refcurrent`); `stale` (`refstalenoterm`) |
| 14 | found under its principal, in that workspace, under no other (672) | `of-its-principal`, `under-a-scan-bound` (`refotherprincipal`, `refotherworkspace`); any session of the principal (`sessionrefs`) |
| 15 | matches by its fields as a candidate does, across no two fields; no term, no result (820) | `fields-bound` (`refacross`); five files (`refnomatch`) |
| 16 | the scan bound holds and counts the standing references of the principal (880) | `under-a-scan-bound` (`refnobound`) |
| 17 | which records a bounded scan reads first is the provider's (878) | nothing to hold; the crate's page says more than the case asks (finding) |
| 18 | a Read of the source is `denied` (668) | `read`; the suite's rule (`refread`) |
| 19 | an `end` of the source closes it on the gateway and retires no reference (531, 535) | `forms-of-each-source` (`refendserved`, `endretires`) |
| 20 | a reference and a retired order outlive a restart (the crate's page of `StoreState::Restarted`) | `handed-in-again` (`norestart`) |
| 21 | of a standing reference the provider keeps the key, the revision, the order, the fields, the workspace and the principal (1629) | **no file**; the walk (`keepold`); whether more may stand is unsaid (`refkeeptime`) |
| 22 | behind a `retire`: the workspace, the principal, the key or a digest of it, the order, nothing else (1630) | **no file**; the walk (`keepretired`); a unit test of the scripted provider's own map |
| 23 | no content, no length of content, no digest of content (1628) | **no file**; the walk (`keepdigest`) |
| 24 | a `write` on a binding made while memory is off is `denied` (1076) | **no file**: no statement makes such a binding (finding) |
| 25 | what an operator's delete does with a workspace's references | **no sentence, no file** (finding) |
| 26 | what a Find of the source answers on a binding made while memory is off | **no sentence, no file** (finding) |

Of 26 rows, 18 are held by a published file or by the suite's own rule, 1 has nothing to hold, 5 have a sentence and no file (5, and 21 to 24, of which 21 to 23 are one paragraph), and 2 have no sentence. No sentence of the contract was contradicted by a run. One clause of the crate's page was: "as version 2's bounded cases do" (`provider.rs`, line 86), of the latest write first, which the bounded case of this source does not require.

**Added 15:19 UTC: lines that do not parse.** `./build-ill.sh` sends each real build eight lines of the source that are ill formed, each with markers of its own where a key, a field or a text would stand: a line that is no JSON, a `refer` whose revision and fields are strings, one with its key twice, one cut short, an operation `refer` that the contract does not define, a line that is not UTF-8, a Find whose candidate holds a string for its fields, and a `refer` whose request id holds a marker (`ill-walk.ts`; `runs/build-ill-*`). Both builds refuse the first seven `malformed_request`, three of them with no request id; the eighth is `denied` on the tip's build and `malformed_request` on release 1's. Of 19 markers of keys, fields and texts, 0 stand in any file of the data root or in the gateway's log, while the daemon runs (24 files and 1,777,968 bytes on the tip's build, 23 files and 54,504,029 bytes on release 1's) and behind the stop; the marker of the request id stands once, in the gateway's log, as the contract allows (line 61: "It may write a request's `request_id` there as the request sent it"). The tip's log names the kind of fault and, where it has one, the member (`{"what":"wrong_type","member":"refer"}`), and no value. Each build twice, equal. One thing the text leaves open here: the sentence on diagnostics (lines 59 to 63) names the `write_id` and the key of a `write` as never written there, and not the fields, the revision or the order of a `refer`; for `host_records` the sentence at line 644 names "a log" with the file and the store. The builds write none of them.
