OUTSIDE use: one live record out of its bounds refuses the whole spanning Find, memory's part too; the answer gives no cause, and the log names no entry and, in 10 of 28 refusals, no member

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h431 (use, ergonomics), for the source's statement O3.4, clause "the host combines local candidates with authorized live results", read at the third place where the product speaks to a host's engineer: the refusal. A host hands the provider what a changing system of its own gave it, and one record of that system can break a rule on candidates. The contract's rules are kept by the build as written; the finding is what the engineer is told.

**The build and the run.** Default branch at `d52946016b`, x86_64, built as the README's Install says; payload-manifest digest `784dd52ed8da640558af1d7331abc9af0b46e7112641d2ef72ce5be1f77a7663`. Request lines sent to `eidnara-host gateway` on a version 1 or version 2 binding that lists `memory` and `host_records`; standard error recorded. Records: `~/research/outside/cases/s07.txt`, `s08.txt`, `s09.txt`, `s10.txt`, `s11.txt`, `s20.txt`, `s22.txt`; the generators `gen-bounds.ts`, `gen-long.ts`, `gen-edge.ts`, `gen-heavy.ts` beside them.

**The ordinary case (s09, `long-key-among-300`).** 300 live records of about 150 bytes each, as a tracker's list gives them, and one more whose key is 513 bytes long; the line is 49,809 bytes. The answer, whole: `{"request_id":"long-key-among-300","refusal":"malformed_request"}`. No memory is searched and no live record is ranked: the reader gets nothing of either source. The log line: `{"event":"answered","request_id":"long-key-among-300","outcome":"malformed_request","fault":{"what":"out_of_range","member":"candidates"},…}`. The same line stands for a record whose `fields` hold 4,097 bytes together (`fields-4097-bytes`), which the text of an ordinary ticket passes, for 17 fields, for a revision of 2^53, for a negative revision, for a key that a second record repeats, and for a record that names a source the Find does not ask: seven rules, one line, and the entry at fault among up to 1,024 is not named.

**The count.** 28 Finds that carried candidates were refused (two more, refused for `limit` 33, named `limit` and are the control). In 28 of 28 the answer is `refusal: malformed_request` and nothing else; for a line past the line bound it holds no `request_id` either (s22: 1,024 records of 4,083 control bytes each, every record inside its own bound, the line about 25 MB; answer `{"refusal":"malformed_request"}`, log `{"event":"answered","outcome":"malformed_request","fault":{"what":"unread"},…}`). The log's `fault`:

| What the request broke | Case | The log's `fault` |
| --- | --- | --- |
| a key of 513 bytes; `fields` of 4,097 bytes; 17 fields; revision 2^53; revision -1; a key sent twice; an entry of a source the Find does not ask | s08, s09, s11 f1, f3, f5 | `{"what":"out_of_range","member":"candidates"}` (11 refusals) |
| an entry that names `memory`; `candidates` where no asked source takes them; `candidates` in a tool call | s11 f2, f4; s20 call-3 | `{"what":"not_served","member":"candidates"}` (3) |
| a revision written as text, `fields` written as one string, in a line of at most 65,536 bytes | s09, s11 f6, f7 | `{"what":"wrong_type","member":"candidates"}` (3) |
| the same revision written as text among 600 records (98,514 bytes) | s09 | `{"what":"wrong_type"}` (1) |
| 1,025 entries | s08 | `{"what":"out_of_range"}` (1) |
| an entry without `fields` (49,201 and 98,401 bytes; and a short line) | s09, s11 f8 | `{"what":"missing_member"}` (3) |
| a member that no table lists, in an entry or beside `candidates` | s07 f1, f2, f3 | `{"what":"unknown_member"}` (3) |
| no `deadline_ms`, the line 65,536 bytes long by its candidates | s10 | `{"what":"missing_member","member":"deadline_ms"}` (1) |
| no `deadline_ms`, the line 65,537 bytes long | s10 | `{"what":"missing_member"}` (1) |
| a line past 16,777,216 bytes | s22 | `{"what":"unread"}` (1) |

17 lines name `candidates`, 10 name no member, 1 names `deadline_ms`; none names the entry.

**Where the documents stand.** README, the bullet "The gateway": "On the line of a request that the gateway refused with `malformed_request`, `fault` names the rule that the request broke and, where there is one, the member: correct the request there; no start helps." That is all the published documents say of it. `cat README.md docs/*.md packages/*/README.md | grep -c` counts 0 for each of `out_of_range`, `unknown_member`, `missing_member`, `wrong_type`, `repeated_member`, `not_json`, `no_operation` and `"what"`. The words are explained in one place, the rustdoc of `portable_contract::Rule` and `request_fault` (`crates/portable-contract/src/request.rs`, lines 575 to 690 at `d52946016b`), which also holds what the runs show: "A fault inside a list's entry … names the list or the form, or no member" and "A line over 64 KiB is not read for its member" (`REREAD_BYTES`, line 673). A host written in another language has the README alone, and the README names no bound of 65,536 bytes. A spanning Find passes it with seventeen records of 4,000 bytes.

**What it costs the engineer.** `out_of_range` beside `candidates` reads as a count or a size out of range; for a key sent twice or an entry of an unasked source nothing is out of any range, and the rule broken is found only by reading the contract's section on records the host owns against every entry. My own first `refer` (s19, a `write` of `host_references` without `order`) was answered `malformed_request` with `{"what":"missing_member"}`: the missing member was found by rereading Write's table. A host therefore checks every record against every rule on candidates before it sends, as the example of ticket #2602 (in work) does in its own code; the product's refusal is of no help in finding the record.

**What I would change, smallest first.**
1. In the README, beside the sentence on `fault`: the words of `what`, one line each, with what each covers for `candidates` (a key sent twice and an entry of an unasked source are `out_of_range`); that a fault inside an entry names the list or no member; and that a line of more than 65,536 bytes names a member only for a value out of its range.
2. In the fault of a list's entry, the entry's place in the list, a number: it is no text of the request, so the rule of `each_line_gets_one_answer_and_the_log_names_no_request_text` holds, and a host with 1,024 records finds the one.

A prototype of change 1 stands on the branch `eid-outside/eid-1/outside-h431-ergonomics` as commit `88fb06f01b`: the README's bullet "The gateway" names the nine words of `what` and the two rules, and a test of the contract crate (`the_readme_names_the_word_of_every_rule_of_a_fault`) holds the list; it fails at the README of `d52946016b` and where a word is left out. The nine words were each met in a run (case s31 added `not_json`, `no_operation` and `repeated_member`), and the pinned build of release 1 writes the same log line as the default branch's build for each of the 31 refused lines of s07, s09, s10, s11 and s31.
