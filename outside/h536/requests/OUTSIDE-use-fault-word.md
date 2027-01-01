OUTSIDE use: the gateway's log calls a `retire` of `host_references` that lacks its new `order` "out_of_range" in the member `retire`, where three other missing members read "missing_member"

## What I need

Nothing. This is an outside seat's finding for the lead: a word for the list.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5 (a mismatched version leaves an explicit gap). Build: the default branch at `3f0574875c`, behind #2721, release build (program sha256 `73a5affafd86…`), `eidnara-host gateway` on a binding of version 2 that lists `memory` and `host_references` with `write`; cell N3, `outside/h536/records-tip-3f05/N3-the-fault-of-a-form.jsonl` on the seat's branch.

**What I saw.** Seven writes that the gateway refuses, each answered `{"request_id":…,"refusal":"malformed_request"}`, and the `fault` on the log line of each:

| The line's form | `fault` on the gateway's log |
| --- | --- |
| `"retire":{"key":"k","revision":1}` of `host_references`: no `order`, the form of the contract until 11:17 UTC on 1 January | `{"what":"out_of_range","member":"retire"}` |
| `"retire":{"key":"k","order":1}` of `host_references`: no `revision` | `{"what":"missing_member"}` |
| `"refer":{"key":"k","revision":1,"order":1}`: no `fields` | `{"what":"missing_member"}` |
| `"refer":{"key":"k","revision":1,"fields":[]}`: no `order` | `{"what":"missing_member"}` |
| `"refer":{…,"note":"x"}`: a member that the contract does not name | `{"what":"unknown_member"}` |
| `"retire":{"key":"k","revision":1,"order":1}` of `memory`: an `order` that this source does not take | `{"what":"out_of_range","member":"retire"}` |
| `"retire":{"key":"k","revision":1,"order":9007199254740992}` of `host_references`: an order above its bound | `{"what":"out_of_range","member":"retire"}` |

So the refusal is explicit in each case, and the statement is met. The word beside it leads the engineer the wrong way in the first and the sixth: a `retire` whose one fault is that `order` is absent, or present for `memory`, reads as a value out of its range, in the same words as the seventh, which is one. The engineer who meets the first is the one whose host sends the `retire` as every text before #2721 gave it, and who has the log line alone to say what changed: it names the form and a range, and no member. The README says of this member (line 1238): "`fault` names the rule that the request broke and, where there is one, the member: correct the request there". Neither `README.md` nor `docs/portable-contract.md` lists the words of `fault` (`grep -c "missing_member\|unknown_member\|out_of_range"` reads 0 in both).

**Where it stands.** `crates/portable-contract/src/request.rs` line 1114: the rule that a `retire` holds `order` exactly for `host_references` is judged in the form's range check, `retire.order.is_some() == (source == HOST_REFERENCES_SOURCE)`, since the member is optional in the type and its presence hangs on `source`; line 1076 then names the form's word as the member of an `out_of_range`. The presence of every other member is judged in the decode, which says `missing_member` or `unknown_member`.

**What I would change.** The smallest: where that one condition fails, the fault reads `missing_member` for a `retire` of `host_references` without `order` and `unknown_member` for one of another source that holds it, as the other five lines of the table read; the range of the `order`'s value stays `out_of_range`. Or the words of `fault` get one sentence in the README beside line 1238 that says that `out_of_range` in a form's member also covers a member that the source asks for or does not take. I built neither; it is a word on an operator's surface and changes no answer.

**What this does not show.** One run; the seven lines are the seat's own and no host's. No released build ever took a `retire` of `host_references` without `order` (the gateway served the source from 05:05 UTC to 11:17 UTC on 1 January on the default branch alone), so the first line is met by a host written from those six hours' text, or by any engineer who leaves the member out.
