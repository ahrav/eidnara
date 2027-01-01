OUTSIDE use: the log's `fault` reads `out_of_range` of `retire` for the `order` that a host of 31 December leaves out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, debug build of `eidnara-host`, host x86_64, `eidnara-host gateway` over a daemon of that build. Runs: `outside/h582/run-all.sh` on `eid-outside/eid-1/outside-h582-ergonomics`, session `a`; three runs with the same lines (`out/run2/table.tsv`, `out/run3/table.tsv`, and the first by hand).

**What I did.** #2721 (landed 11:17 UTC on 1 January) gave the `retire` of `host_references` a third member, `order`. A host written from the contract as it stood on 31 December sends a `retire` with `key` and `revision` alone. I sent that line and thirteen other ordinary mistakes in a `refer` or a `retire`, and read what the engineer is given: the answer, and the `fault` on the gateway's log line, of which the README says "On the line of a request that the gateway refused with `malformed_request`, `fault` names the rule that the request broke and, where there is one, the member: correct the request there; no start helps."

**What I saw.** Every answer is `{"request_id":"…","refusal":"malformed_request"}`. The log lines (request id and times apart):

| case | the mistake | `fault` on the log line |
| --- | --- | --- |
| a05 | a `retire` with `key` and `revision` and no `order` | `{"what":"out_of_range","member":"retire"}` |
| a31 | a `refer` with no `write_id` | `{"what":"missing_member","member":"write_id"}` |
| a13 | a `refer` of 17 fields | `{"what":"out_of_range","member":"refer"}` |
| a14 | a `refer` whose one field holds 513 bytes | `{"what":"out_of_range","member":"refer"}` |
| a15 | a `refer` at the order 2^53 | `{"what":"out_of_range","member":"refer"}` |
| a26 | a `refer` with an empty key | `{"what":"out_of_range","member":"refer"}` |
| a27 | a `refer` whose key holds 513 bytes | `{"what":"out_of_range","member":"refer"}` |
| a16 | a `refer` whose revision is a string | `{"what":"wrong_type","member":"refer"}` |
| a30 | a `refer` whose field is a number | `{"what":"wrong_type","member":"refer"}` |
| a17 | a `write` that holds `refer` and `retire` | `{"what":"out_of_range"}` |
| a10 | a `refer` that holds a member `content` beside its four | `{"what":"unknown_member"}` |
| a12 | a `write` that holds `content` beside the form | `{"what":"unknown_member"}` |
| a19 | a `write` that names a `workspace` | `{"what":"unknown_member"}` |
| a20 | a `refer` with a deadline of 6,000 ms | `{"what":"out_of_range","member":"deadline_ms"}` |

Two things in it for the engineer:

1. The one line that a landed change of this day makes every earlier host send, the `retire` with no `order`, is told as a value out of its range in `retire`. Both values of that `retire` are in range; what the request broke is a missing member, and a member missing at the top of the line is told as one (`missing_member`, `write_id`). The engineer who "corrects the request there" looks at a key of 10 bytes and a revision of 4.
2. Inside a form the member is the form: five different mistakes in a `refer` (the count of fields, their bytes, the order, an empty key, a long key) read the same `out_of_range` of `refer`, and two of type the same `wrong_type` of `refer`. The README's sentence holds to its letter ("where there is one, the member"); the member that it names is one level above the one to correct.

That `unknown_member` names no member is right for this source, and I would leave it: the name of an unknown member is the caller's text, and the two lines above with a record's text in such a member (a10, a12) left 0 bytes of it in the data root and the logs (`out/run2/scan-behind-the-stop.tsv`, the rows `BODYMARKa10`, `BODYMARKa12`).

**Where it stands in the code.** `crates/portable-contract/src/request.rs`: `WriteRequest::out_of_range` answers `Some(self.form.word())` for every failure of `WriteForm::in_range`, the missing `order` of a `retire` of `host_references` among them (`order` is an `Option`, and whether it is required depends on the source, so the decode cannot call it missing).

**What I would change, small.** Have `WriteForm::in_range` say which rule failed where it is the `order` of a `retire`: `{"what":"missing_member","member":"order"}` for a `retire` of `host_references` that lacks it, and `{"what":"unknown_member"}` for a `retire` of `memory` that holds it. That is the one fault of the fourteen that sends the engineer to the wrong place. Naming the member of a form for the others (`fields`, `order`, `key`) is a wider change of the same function and the lead's to weigh; or one clause of the README: "for a fault inside a form the member is the form".

**For the statement.** Nothing here touches what the store keeps. It is the cost of the host's half of O3.2 on the day the request changed: a host that cannot send its `retire` leaves every reference of a deleted record and of a reader who lost access standing until its engineer finds the missing member, and the line that should say so says "out of range".
