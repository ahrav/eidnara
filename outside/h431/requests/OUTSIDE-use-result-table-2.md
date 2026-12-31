OUTSIDE use: result table of seat h431, part 2 of 3: the cases, and one row for each different answer of the cases s01 to s11 and s32 to s34

## What I need

Nothing. This is an outside seat's result table for the lead. Part 1 is `OUTSIDE-use-result-table.md`, part 3 is `OUTSIDE-use-result-table-3.md`.

## What I have

The rows are made by `bun ~/research/outside/table.ts` from the records `~/research/outside/cases/<case>.txt` and `<case>.answers.json`: for each Find, the version bound, the answer's report of each source (outcome, gap, freshness), the number of results of each source, and the word of the gateway's log line with its `fault`. Requests of one case with equal rows share a row. Build: default branch at `d52946016b`, but for s30.

### The cases

| Case | The state |
| --- | --- |
| s01 | version 1, `ws-o34` with four memories that hold `quillfeather`, two live records sent |
| s02 | version 2, the same; f2 names `host_records` first |
| s03 | the host's fetch is an hour old: it sends `ticket/41` at revision 6, "open", while its tracker holds revision 7, "closed" |
| s04 | version 1: no `candidates` member (f1, f3) and an empty list (f2), as where the tracker gave nothing |
| s05 | version 2: the same three |
| s06 | four memories and five live records hold the one term; `limit` 3, 4 and 5; f4 asks `host_records` alone |
| s06v2 | version 2, `host_records` named first; `limit` 3 and 32 |
| s07 | a member more: `fetched_at_ms` in a candidate, `candidates_freshness` and `candidates_complete` beside the list |
| s08 | each bound on candidates, at it and one past it |
| s09 | one faulty record among 300 (a line of 49 KB) and among 600 (98 KB) |
| s10 | no `deadline_ms`, the line 65,536 and 65,537 bytes long |
| s11 | eight rules on candidates, each broken once: a key twice, an entry of `memory`, an entry of an unasked source, an empty list where no source takes one, revision -1, revision as text, `fields` as one string, no `fields` |
| s14 | the Bind listed `memory` alone |
| s15 | memory switched off in the daemon's user file (`{ "memory": { "enabled": false } }`) |
| s16 | `eidnara-host gateway --scan-bound 2` |
| s17 | a deadline of 1 ms, two live records |
| s18, s18b | the daemon stopped under a bound gateway; then a new gateway with no daemon |
| s19 | the Bind lists `host_references` too |
| s20, s27 | the tool mode (`gateway --tools`), its launch listing `memory` and `host_records` |
| s21, s21v2 | keys sent out of order; matching in a field; a query with no term; a query that matches nothing |
| s22 | 600 and 1,024 records of control bytes: the line bound |
| s23 | 1,024 records of 4,096 bytes at deadlines of 5,000, 20, 5 and 1 ms; 100 and 2 records at 1 ms |
| s24 | `ws-o34b`: a memory of 2 December beside the live record of 30 December that supersedes it |
| s25 | an unknown handle; an empty key; an entry with no field |
| s26 | fifteen kinds of text, each held by a memory and by a live record |
| s28, s28b | one Find 40 times on each of two gateways |
| s30 | the pinned build of release 1 |
| s31 | nine lines for the words of `fault` not yet met: no JSON, no operation, a member twice (`limit`, `candidates`, a key in an entry), `candidates` as `null` and as an object, a revision `1.0`, a field that is no text |
| s32 | the host tries to correct the memory that the live record supersedes (a `write` of `memory`); then the seeding mode corrects it |
| s33 | the reader's access to the live source ends during a binding: an `end` of `host_records`, then the three Finds left to the host, then an `end` of the binding |
| s34 | the largest `limit`, 32: `ws-o34d` with forty memories that hold `marlowdeck`, three live records that hold it, `host_records` named first |

### The rows, s01 to s11

| case | request | version | the answer's reports | results | the log line |
| --- | --- | --- | --- | --- | --- |
| s01 | f1 | 1 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s02 | f1 | 2 | memory: complete current; host_records: complete current | 4 memory, 2 host_records | `complete` |
| s02 | f2 | 2 | host_records: complete current; memory: complete current | 2 host_records, 4 memory | `complete` |
| s03 | f1 | 1 | memory: complete current; host_records: complete current | 4 memory, 1 host_records | `complete` |
| s04 | f1, f2 | 1 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s04 | f3 | 1 | host_records: complete current | 0 host_records | `complete` |
| s05 | f1 | 2 | memory: complete current; host_records: unavailable | 4 memory, 0 host_records | `unavailable` |
| s05 | f2 | 2 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s05 | f3 | 2 | host_records: unavailable | 0 host_records | `unavailable` |
| s06 | f1 | 1 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s06 | f2 | 1 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s06 | f3 | 1 | memory: complete current; host_records: complete current | 4 memory, 1 host_records | `complete` |
| s06 | f4 | 1 | host_records: complete current | 3 host_records | `complete` |
| s06v2 | f1 | 2 | host_records: complete current; memory: complete current | 0 host_records, 3 memory | `complete` |
| s06v2 | f2 | 2 | host_records: complete current; memory: complete current | 5 host_records, 4 memory | `complete` |
| s07 | f1, f2, f3 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"unknown_member"}` |
| s08 | at-1024-entries | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | at-1025-entries | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range"}` |
| s08 | fields-4096-bytes | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | fields-4097-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | fields-16 | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | fields-17 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | key-512-bytes | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | key-513-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | revision-2^53-1 | 2 | memory: complete current; host_records: complete current | 3 memory, 0 host_records | `complete` |
| s08 | revision-2^53 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s08 | limit-33 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"limit"}` |
| s09 | long-key-among-300 … repeated-key-among-600 (4) | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s09 | text-revision-among-300 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type","member":"candidates"}` |
| s09 | text-revision-among-600 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type"}` |
| s09 | no-fields-among-300, no-fields-among-600 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member"}` |
| s09 | limit-33-beside-600 | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"limit"}` |
| s10 | no-deadline-at-65536-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member","member":"deadline_ms"}` |
| s10 | no-deadline-at-65537-bytes | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member"}` |
| s11 | f1 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s11 | f2 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s11 | f3 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s11 | f4 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"not_served","member":"candidates"}` |
| s11 | f5 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"candidates"}` |
| s11 | f6, f7 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"wrong_type","member":"candidates"}` |
| s11 | f8 | 1 | refused: `malformed_request` | | `malformed_request` `{"what":"missing_member"}` |

### The rows of s32 to s34, run last

| case | request | version | the answer's reports | results | the log line |
| --- | --- | --- | --- | --- | --- |
| s32 | f1-before, f2-after-the-correction | 2 | memory: complete current; host_records: complete current | 1 memory, 1 host_records | `complete` |
| s33 | f1-may-read | 2 | memory: complete current; host_records: complete current | 4 memory, 1 host_records | `complete` |
| s33 | e1-end-the-live-source | 2 | refused: `malformed_request` | | `malformed_request` `{"what":"out_of_range","member":"source"}` |
| s33 | f2-named-with-no-candidates | 2 | memory: complete current; host_records: unavailable | 4 memory, 0 host_records | `unavailable` |
| s33 | f3-named-with-an-empty-list | 2 | memory: complete current; host_records: complete current | 4 memory, 0 host_records | `complete` |
| s33 | f4-not-named | 2 | memory: complete current | 4 memory | `complete` |
| s33 | f5-behind-the-end | 2 | memory: denied; host_records: denied | 0 memory, 0 host_records | `denied` |
| s34 | f1-one-term-largest-limit | 2 | host_records: complete current; memory: complete current | 0 host_records, 32 memory | `complete` |
| s34 | f2-two-terms-largest-limit | 2 | host_records: complete current; memory: complete current | 1 host_records, 31 memory | `complete` |
| s34 | f3-the-live-source-alone | 2 | host_records: complete current | 3 host_records | `complete` |
| s34 | f4-memory-alone | 2 | memory: complete current | 32 memory | `complete` |

The row of the `end` is from the case record; the script lists Finds alone. In s32 the `write` answers `{"request_id":"w1-the-host-corrects","outcome":"denied"}`, and behind the seeding mode's correction the Read of the first Find's pair answers `{"request_id":"r1-the-pair-of-the-first-find","outcome":"changed","key":"mem_5dcf8732d43e0ab47dc6b60f56c801fd","revision":2}`.
