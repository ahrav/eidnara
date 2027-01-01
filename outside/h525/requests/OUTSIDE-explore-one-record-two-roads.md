OUTSIDE explore: a Find over memory, the live records and the index answers one record of the remote twice, and the index's older copy can stand where the live copy the host sent in the same Find does not

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h525 (explore, fields), for the source's statement O3.4, clauses "the host combines local candidates with authorized live results" and "freshness is reported for each source". Since #2644 a host has two roads for a record of its remote system into one Find: a reference of its local index (`host_references`, found by the fields it handed in, which hold no content) and a live candidate (`host_records`, its fields as fetched for this question, content among them). Where it takes both in one Find, the tip ranks the two copies of one record as two records. Nothing in the answer is wrong by the contract: the client rule forbids two results of one source and key, not of one key (`docs/portable-contract.md`, line 1340). No document says that a record can stand twice, or what a host does then.

**The build and the run.** Default branch at `c3d6bb2bfd`, x86_64, built as the README's Install block says, but for its inputs: the eight locked inputs came from the release `eidnara-2026.12.29` on GitHub (`gh release download`, `sha256sum -c`: the tarball OK, 8 of 8 inputs OK against `release/production-inputs.lock.json`), not by `bun run inputs:fetch`. Payload-manifest digest `f79aac349e1cae5b553056355014e7d401b554758caf6f9d6aadad42755818dd`, `eidnara-host --version`: `sha256: b84dd3ff117ab6a21a71a758b5725299441124ccd51c3684f48452ddb283a412`. One daemon under a data root and a configuration directory of the seat's own; request lines to `eidnara-host gateway` on a version 2 binding that lists `memory`, `host_records` and `host_references`.

**Word for word (`bun cases.ts <tip's eidnara-host> h525-cases-tip`, the file `cases/c-tip.txt`).** The index holds three tickets as handed in a day before, each `["quillfeather ticket N","state: open"]`: `ticket/41` at revision 6, `ticket/42` at 2, `ticket/43` at 1. The host fetched ticket 41 for the question (it is closed now) and sends it live.

c1, limit 2:
`{"find":{"request_id":"f4","handle":"H","query":"quillfeather","sources":["memory","host_records","host_references"],"limit":2,"deadline_ms":5000,"candidates":[{"source":"host_records","key":"ticket/41","revision":7,"fields":["quillfeather ticket 41","state: closed","closed by Dana after the fix"]}]}}`
`{"request_id":"f4","results":[{"source":"host_records","key":"ticket/41","revision":7},{"source":"host_references","key":"ticket/41","revision":6}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"},{"source":"host_records","outcome":"complete","freshness":"current"},{"source":"host_references","outcome":"complete","freshness":"stale"}]}`
Both places hold ticket 41. Tickets 42 and 43 hold the word and are no results. The one record stands once as `current` and once as `stale`.

c2, the same candidate, query `quillfeather open`, limit 2:
`{"request_id":"f5","results":[{"source":"host_references","key":"ticket/41","revision":6},{"source":"host_references","key":"ticket/42","revision":2}],"sources":[… as above …]}`
The first result is the index's copy of ticket 41, which says `open`. The live copy, which says `closed` and which the host sent in this Find, is no result; ticket 43, which is open, is kept out by it.

c3, limit 4, the host also sends `{"source":"host_records","key":"ticket/43","revision":1,"fields":[]}` for a ticket its fetch found gone: the answer still holds `{"source":"host_references","key":"ticket/43","revision":1}`. A candidate with no field masks nothing at the tip.

**The count, on records that were not made for it.** Local memory: 162 memories seeded from `docs/DECISIONS.md` and the "Done" entries of `docs/ROADMAP.md` at `c3d6bb2bfd`. The remote: the 1,180 pull requests that the default branch merged (not #1448), each with the instants of its commits and of its merge, so that it has a state at any instant: it exists from its first commit, is `open` until its merge, and holds the subjects of the commits made by then. The questions are asked at T1 = 2027-01-01T00:00Z, when the remote holds 1,161 records (20 open). A reference's fields are the title and `state: open|merged`; a live candidate's are those and the commit subjects. Three indexes, each under a principal of its own: `level` (handed in at T1: 1,161 references, 0 behind), `day` (handed in at T1 less 24 hours: 1,119 references, 50 of them behind, since their pull request was merged since, and 42 records not in it), `week` (T1 less 7 days: 698 references, 7 behind, 463 records not in it). The live page of a question is what a tracker gives for its words: the records that hold one of them, the newest first, at most 100. 1,915 questions (926 of one word that stands in a memory and in a title, 680 of two to four words from decision headings and titles, 309 of the form `open <word>`), each at `limit` 5, 10, 16 and 32: 7,660 Finds of all three sources for each index (`bun drive.ts tip-<index> <tip's eidnara-host> <index> live,index,naive,overask,ledger`; the road `naive` is this Find; `bun analyze.ts <index> tip-<index>` writes the rows).

| index | limit | Finds | answers with a key twice | places that went to second copies | records of the remote that should stand in the answer and do not | answers equal to the target |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| level | 5 | 1,915 | 176 | 177 | 69 | 1,739 |
| level | 10 | 1,915 | 294 | 345 | 95 | 1,621 |
| level | 16 | 1,915 | 450 | 632 | 133 | 1,465 |
| level | 32 | 1,915 | 746 | 1,432 | 181 | 1,169 |
| day | 5 | 1,915 | 161 | 162 | 64 | 1,751 |
| day | 10 | 1,915 | 276 | 323 | 86 | 1,631 |
| day | 16 | 1,915 | 419 | 587 | 127 | 1,480 |
| day | 32 | 1,915 | 705 | 1,349 | 170 | 1,192 |
| week | 5 | 1,915 | 85 | 86 | 49 | 1,830 |
| week | 10 | 1,915 | 156 | 183 | 52 | 1,759 |
| week | 16 | 1,915 | 236 | 331 | 84 | 1,679 |
| week | 32 | 1,915 | 411 | 735 | 103 | 1,504 |

The target is each record of the remote once: by its live copy where the host sent one in this Find, else by the index's copy, in the build's own order. It is computed by the seat's model of the build's one ranked list (`analyze.ts`), which gives the tip's own answer, the same source, key and revision at each place, in 114,900 of the 114,900 Finds of the three runs (five roads, four limits), so the model is the build's rule and not a guess at it.

So with an index that is level, 9.2% of the spanning answers at `limit` 5 and 39.0% at 32 hold a record twice, and 176 to 746 of 1,915 answers are not the target. By family, every limit together, on the level index: one-word questions hold a key twice in 757 of 3,704 Finds and lack no record (every record there holds one term, so a second copy fills a place that nothing else claimed: the answer reads longer than the remote's matches are, as on the `day` index 9 results for 7 records in question `w1-2` at 10); questions of two to four words hold a key twice in 760 of 2,720 Finds and lack a record of the target in 394 (14.5%), since there a second copy with two terms stands ahead of another record's only copy with one.

**The index's older copy in the live copy's place (index `day`).** In 268 of 7,660 Finds the answer holds a reference whose record changed since the hand-in and whose live copy the host sent in the same Find (19, 47, 79 and 180 such results at the four limits). In the 1,236 Finds of the form `open <word>` that is 144 Finds, and in 79 of them the index's copy stands in the answer and the live copy does not: the reader who asks for open pull requests is shown merged ones under `complete`, and the reports are the same words as in every other Find.

**The reports.** In 22,980 of 22,980 Finds of all three sources: `memory:complete:current host_records:complete:current host_references:complete:stale`. They are the same for the level index and for the one a week behind, which lacks 463 of the remote's 1,161 records. In each of the 4,115 Finds counted above with a key twice (the sum of the column), one record has two freshness words.

**Where in the code.** `crates/portable-gateway/src/find.rs` at `c3d6bb2bfd`: `search` ranks the candidates (`candidates`, line 618), reads and ranks the references as candidates (`read_references`, line 759; its cut at the limit is line 824), appends the second list to the first (line 1097), sorts by term count and the source's place in the request (line 1102) and cuts (line 1103). No step compares a reference's key with a candidate's. `docs/portable-contract.md`, line 650: "No two entries share a source and a key", said of the candidates of one request.

**What I would change.** The smallest thing is a sentence for a host (the next finding but one, `OUTSIDE-explore-host-rule-twice-the-limit`: ask for twice the limit, drop the references whose key was sent, cut; exact here up to `limit` 16 and not above). The change that ends it at every limit is in the provider: a reference whose key stands among the Find's candidates is no result of that Find (the next finding, `OUTSIDE-explore-live-copy-speaks-for-its-key`, with a prototype and the comparison).

**Limits.** One repository's records, questions drawn from the records and no person's, a tracker's page that is a model (a word match, the newest first, 100). My bet expected more than a third of the host's places to go to second copies; it is 2.1 to 5.0% of them (177 of 3,549 at `limit` 5 on the level index, 183 of 8,554 at 10 on the week's). The Finds name `host_records` ahead of `host_references`; the other order is in the result table. Files: `~/research/outside/` and `outside/h525/` on `eid-outside/eid-1/outside-h525-fields`: `cases/c-tip.txt`, `tables-tip-level.md`, `tables-tip-day.md`, `tables-tip-week.md`, `runs/`.
