OUTSIDE use: result table, part 1 of 4: every answer to a hand-in, case by case

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959` (read 20:10 UTC on 1 January), `cargo build --locked -p daemon --bin eidnara-host` (debug), host x86_64, a daemon of that build over a development payload (a directory with `bin/tool` and `notices.txt`, as the daemon crate's own tests make one) under a data root of the run's own, and `eidnara-host gateway` driven a line at a time with an environment that holds `PATH`, `HOME`, `XDG_CONFIG_HOME` and `XDG_DATA_HOME` alone. Branch: `eid-outside/eid-1/outside-h582-ergonomics`; scripts and records under `outside/h582/`.

How to make it: `outside/h582/run-all.sh <eidnara-host> <scratch dir> <out dir>` (sessions a to m; about 20 s) and `outside/h582/run-n.sh` with the same arguments (session n). Runs: the first by hand (`out/run1`), two of `run-all.sh` on fresh data roots (`out/run2`, `out/run3`: `cmp` finds their `table.tsv` equal, 429 lines, and the 408 lines of the first run, which had no session l or m, equal to their first 408), two of `run-n.sh` (`out/run-n-1`, `out/run-n-2`: equal, 13 lines). One further run of each script on a release build of the same source, installed by the README's Install block (`out/run5-release`, `out/run-n-3-release`; part 3 says how), gives the same 429 and 13 lines (`cmp`). Each row below is one line of `out/run2/table.tsv` or `out/run-n-1/table.tsv`: the case's id, what was sent, the answer's word (with the pair that it names, or the count of a Find's results with the source's outcome and freshness), and the members of the gateway's log line for that request id beside `event`, `request_id` and the two times. Every secret-looking string in a case is made up.

Sessions: a (one binding of version 2 for `p-1` in `ws-a`, with `memory` and `host_references`, `find`, `read`, `write`, `end`); b, c, d (a binding of version 1; one that does not list the source; one that does not list `write`); e (bound while `{ "memory": { "enabled": false } }` stood in the user file); f (bound under `workspace archive`); g (a principal named `AKIAQ7ZXMPLE5KD3WV2N`); h (no Bind); k (`ws-j` behind the operator's `workspace delete-memory`); l1 to l3 (the owed hand-in and the probe); n (deadlines of 1 ms and a daemon stopped under the binding).

| id | what was sent | answer | log line holds |
| --- | --- | --- | --- |
| b1 | bound: version 2, memory and host_references, find read write end | `bound` | bound |
| a01 | written: a first refer (control) | `written doc/plan-7 r4` | written, form refer |
| a02 | written: the same refer sent again | `written doc/plan-7 r4` | written, form refer |
| a03 | changed: a refer at a lower order | `changed doc/plan-7 r4` | changed, form refer |
| a04 | changed: a refer at the same order with other fields | `changed doc/plan-7 r4` | changed, form refer |
| a05 | a retire with no order, as the text of 31 December had it | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"retire"} |
| a06 | changed: a retire below the order of the hand-in | `changed doc/plan-7 r4` | changed, form retire |
| a07 | written: a retire at the order of the hand-in | `written doc/plan-7 r4` | written, form retire |
| a08 | missing: a refer of the retired key at its last order | `missing` | missing, form refer |
| a09 | missing: a retire of a key never handed in | `missing` | missing, form retire |
| a10 | a refer that holds a member content beside its four | `malformed_request` | malformed_request, fault {"what":"unknown_member"} |
| a11 | a put of host_references | `denied` | denied |
| a12 | a write that holds content beside the form refer | `malformed_request` | malformed_request, fault {"what":"unknown_member"} |
| a13 | a refer of 17 fields | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"refer"} |
| a14 | a refer whose one field holds 513 bytes | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"refer"} |
| a15 | a refer at the order 2^53 | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"refer"} |
| a16 | a refer whose revision is a string | `malformed_request` | malformed_request, fault {"what":"wrong_type","member":"refer"} |
| a17 | a write that holds refer and retire | `malformed_request` | malformed_request, fault {"what":"out_of_range"} |
| a18 | a refer sent to the source memory | `denied` | denied |
| a19 | a write that names a workspace | `malformed_request` | malformed_request, fault {"what":"unknown_member"} |
| a20 | a refer with a deadline of 6000 ms | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"deadline_ms"} |
| a21 | a refer whose key has the form of a cloud key id | `denied` | denied, form refer |
| a22 | a refer whose field is a link with a password | `denied` | denied, form refer |
| a23 | a refer whose two fields read as a secret side by side | `written doc/side-mka23 r1` | written, form refer |
| a24 | a refer whose key holds a mark of the store | `denied` | denied, form refer |
| a25 | a Read of the source | `denied` | denied |
| a26 | a refer with an empty key | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"refer"} |
| a27 | a refer whose key holds 513 bytes | `malformed_request` | malformed_request, fault {"what":"out_of_range","member":"refer"} |
| a28 | a refer sent to the source host_records | `denied` | denied |
| a29 | a refer under a handle of no binding | `denied` | denied, form refer |
| a30 | a refer whose field is a number | `malformed_request` | malformed_request, fault {"what":"wrong_type","member":"refer"} |
| a31 | a refer with no write_id | `malformed_request` | malformed_request, fault {"what":"missing_member","member":"write_id"} |
| a32 | a refer at order 0 (control: the least order) | `written doc/zero-mka32 r1` | written, form refer |
| a33 | found: a Find of a standing reference (control) | `1 result(s); complete, stale` | complete |
| a34 | a Find for a word of a refused hand-in | `0 result(s); complete, stale` | complete |
| a35 | ended: an end of the source | `ended` | ended |
| a36 | a refer behind the end of the source | `denied` | denied, form refer |
| a37 | a retire behind the end of the source | `denied` | denied, form retire |
| a38 | a Find behind the end of the source | `0 result(s); denied` | denied |
| b2 | bound: version 1 alone | `bound` | bound |
| c01 | a refer on a binding of version 1 | `denied` | denied, form refer |
| b3 | bound: version 2, sources memory alone | `bound` | bound |
| c02 | a refer on a binding whose Bind did not list the source | `denied` | denied, form refer |
| b4 | bound: version 2, operations find alone | `bound` | bound |
| c03 | a refer on a binding whose Bind did not list write | `denied` | denied, form refer |
| b5 | bound while memory is off | `bound` | bound |
| c04 | a refer on a binding made while memory is off | `denied` | denied, form refer |
| c05 | a retire on a binding made while memory is off | `denied` | denied, form retire |
| c06 | a Find on a binding made while memory is off | `0 result(s); complete, stale` | complete |
| b6 | bound under an archive of the workspace | `bound` | bound |
| c07 | a refer under an archive of the workspace | `denied` | denied, form refer |
| c08 | a retire under an archive of the workspace | `denied` | denied, form retire |
| c09 | a Find under an archive of the workspace | `0 result(s); complete, stale` | complete |
| b7 | bound for a principal whose name has the form of a cloud key id | `bound` | bound |
| c10 | a refer under a principal whose name reads as a secret | `denied` | denied, form refer |
| c11 | a Find under that principal | `0 result(s); complete, stale` | complete |
| c12 | a refer ahead of any Bind | `denied` | denied, form refer |
| bj | bound: ws-j behind the operator's delete | `bound` | bound |
| d01 | a Find for a reference that stood ahead of the delete | `0 result(s); complete, stale` | complete |
| d02 | the same refer as ahead of the delete, at its order 1 | `missing` | missing, form refer |
| d03 | the refer at order 2 | `written primary_key=48213 r1` | written, form refer |
| d04 | a Find for it | `1 result(s); complete, stale` | complete |
| bl1 | bound while memory is off | `bound` | bound |
| l01 | the refer, on a binding made while memory is off | `denied` | denied, form refer |
| l02 | a retire of a key never handed in, on that binding | `denied` | denied, form retire |
| bl2 | bound anew once memory is on again | `bound` | bound |
| l03 | a retire of a key never handed in, on the new binding | `missing` | missing, form retire |
| l04 | the same refer sent again with its write_id, order and fields | `written doc/owed-mkl01 r1` | written, form refer |
| l05 | a Find for it | `1 result(s); complete, stale` | complete |
| bl3 | bound for a principal whose name has the form of a cloud key id | `bound` | bound |
| l06 | a retire of a key never handed in, under that principal | `missing` | missing, form retire |
| l07 | a refer with a plain key and no field, under that principal | `denied` | denied, form refer |
| bn | bound: ws-n | `bound` | bound |
| n01 | written: a refer at the revision 4821 (control) | `written doc/alpha-mkn01k r4821` | written, form refer |
| n02 | a Find for the revision's number | `0 result(s); complete, stale` | complete |
| n03 | a Find for a word of the key | `0 result(s); complete, stale` | complete |
| n04 | a Find for a word of a field (control) | `1 result(s); complete, stale` | complete |
| n05 | a refer with a deadline of 1 ms | `unavailable` | unavailable, form refer |
| n06 | a Find for the refer of 1 ms | `0 result(s); complete, stale` | complete |
| n07 | the same refer with a deadline of 5000 ms | `written doc/dl-mkn05k r1` | written, form refer |
| n08 | a retire with a deadline of 1 ms | `unavailable` | unavailable, form retire |
| n09 | a Find behind the retire of 1 ms | `1 result(s); complete, stale` | complete |
| n10 | the same retire with a deadline of 5000 ms | `written doc/dl-mkn05k r1` | written, form retire |
| n11 | a refer behind the daemon's stop | `unavailable` | unavailable, form refer |
| n12 | a retire behind the daemon's stop | `(no answer: the gateway had ended, or 70 s passed)` | (no line) |

What the rows add up to:

- Answers other than `written` to a `refer` or a `retire`, and how many causes I made for each: `denied` 15 for a `refer` (12 with `form` on the log line, 3 without: a11, a18, a28; l01 and l07 repeat c04 and c10) and 3 for a `retire` (a37, c05, c08; l02 repeats c05); `malformed_request` 14 (7 different `fault` values); `changed` 3 (a03, a04, a06); `missing` 5 (a08, a09, d02, l03, l06); `unavailable` 3 (n05 and n08 at a deadline of 1 ms, n11 behind the daemon's stop; the log line is the same for the three, and the gateway's last line `{"event":"daemon_lost"}` with status 1 tells the third).
- One answer and one log line stand for 12 causes of a `refer` that is not taken (the finding `OUTSIDE-use-one-word-for-twelve-causes`).
- Every `changed` and `missing` answered as the contract's section "References" gives it; I found no case in which an answer said "not taken" and the reference stood, or the reverse: each `denied`, `changed`, `missing` and `unavailable` `refer` was followed by a Find or by the search of part 3, and none of them stood (n05, n06: the `refer` of 1 ms was not found and the same line at 5,000 ms was `written`; n08, n09: the `retire` of 1 ms left the reference found).
- A reference is found by a word of its fields and by no word of its key and not by its revision (n02, n03, n04), as the README says ("finds them by the words of the fields it handed in").
- The hand-in that was `denied` while memory was off was `written` when sent again with its `write_id`, order and fields on a binding made once memory was on (l01, l04, l05), as the contract's row for `denied` says.
- Sentences that a row contradicts: the README's "The line of a `refer` or a `retire` of `host_references` also holds `form`" for the 14 lines refused with `malformed_request` (they hold `fault` and no `form`). No sentence of `docs/portable-contract.md` is contradicted by a row of this part.
