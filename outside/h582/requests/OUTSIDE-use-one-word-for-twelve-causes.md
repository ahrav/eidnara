OUTSIDE use: one answer and one log line for twelve causes of a hand-in that is not taken

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Build: the default branch at `4660e6fa98794ec18b45ca6887db35b3507e9959`, `cargo build --locked -p daemon --bin eidnara-host` (debug), host x86_64, a daemon of that build over a development payload (a directory with `bin/tool` and `notices.txt`, as the daemon crate's own tests make one) under a data root of its own, and `eidnara-host gateway` driven a line at a time. Three runs, equal line for line: `outside/h582/run-all.sh` on `eid-outside/eid-1/outside-h582-ergonomics`, tables `outside/h582/out/run2/table.tsv` and `run3/table.tsv` (`cmp` finds no difference; the first run by hand gave the same 408 lines).

**What I saw.** A `refer` of `host_references` that is not taken for any of twelve causes gets the same answer, byte for byte, and the same line in the gateway's log on standard error (request id and the two times apart):

```
{"request_id":"…","outcome":"denied"}
{"event":"answered","request_id":"…","outcome":"denied","form":"refer","duration_us":N,"wait_us":N}
```

| case | cause, as I made it | what the host has to do |
| --- | --- | --- |
| c12 | a `refer` ahead of any Bind | bind |
| a29 | a handle of no binding | bind |
| c01 | a binding of version 1 | bind a new gateway with version 2 |
| c02 | Bind's `sources` did not list `host_references` | bind a new gateway that lists it |
| c03 | Bind's `operations` did not list `write` | bind a new gateway that lists it |
| a36 | the host has sent an `end` of the source | bind a new gateway |
| c04 | the binding was made while memory was off | the hand-in is owed: send it again later |
| c07 | the workspace is archived | the hand-in is owed: send it again later |
| a21 | the scanner reads a secret in the key | never send it again; change the key |
| a22 | the scanner reads a secret in a field | never send it again; change the field |
| a24 | the key holds a mark of the store (`<REDACTED:password>`) | never send it again; change the key |
| c10 | the principal's name reads as a secret | no `refer` of this principal is ever taken |

Three further causes (`put` of `host_references`, a `refer` sent to `memory`, a `refer` sent to `host_records`; cases a11, a18, a28) give the same answer and the same log line less its `form`. A `retire` gives the pair of lines with `"form":"retire"` for memory off, an archive and an ended source (c05, c08, a37). The daemon's own log (`.eidnara-coordination/eidnara.log`) holds no line for any of them; its only lines of a run are three of the start and, for each time that I turned memory off and on again, the two on the user's file ("was read whole and turns memory off", "is absent and leaves memory on"): 7 lines in `out/run2/logs/daemon.eidnara.log`.

So the engineer who operates the host has three opposite acts behind one word (bind again; send again later; never send again), and neither the answer, nor the gateway's log, nor the daemon's log says which. The contract says so of the answer in its row for `denied` ("No answer of this contract names that cause or tells that it has ended, so the host sends it again ... when it learns of the end in another way or at times of its own choosing"). What the row does not say is how a host tells the hand-in that is owed from the one that will never be taken: a host that follows the row for a `refer` which the scanner refuses sends it again "at times of its own choosing" for as long as it runs, each time `denied`, and the record is never found. In a run of its own (`outside/h582/run-one.sh` with the sessions `r1`, `r2`, `r3`; `out/run-r-1/table.tsv`), two such lines, one with a link that carries a password and one with the label `issue_key=PORT-1234`, each sent with its `write_id`, order and fields on three gateways of one store, were `denied` 3 of 3 times each, a Find for the two records held no result each time, and the search finds 0 bytes of the plain field that stood beside each.

**What a host can do with the answers alone (run, not in the documents).** Two lines that leave nothing in the store tell the three classes apart:

1. The host's own Bind answer tells the first class (version 2, the capability `host_references` with `write`, no `end` sent).
2. A `retire` of a key that the host never handed in: `denied` where the binding reaches no memory (case l02, on a binding made while memory was off), `missing` where the binding takes writes of the source (l03; also under a principal whose name is refused, l06). The contract gives both answers ("A `retire` of a key never handed in answers `missing`"; "No `retire` ... gives a key with none its first"), and a search of the data root for the probe's key finds 0 bytes of it.
3. Where that `retire` answers `missing`, the `refer` is one that the provider refuses for its own text. A `refer` of a plain key with no field then tells the principal's name (`denied`, l07) from the key and the fields (`written`).

Which member it is can be learned only by handing parts in. `outside/h582/bisect.sh` does it for a record of a ticket tracker with the key `PORT-1234` and 16 fields, of which the eleventh is `issue_key=PORT-1234` (`outside/h582/record-port-1234.txt`; the finding `OUTSIDE-use-labels-the-store-refuses` says which ordinary labels are refused): behind the first `denied` the host sends 7 more `write` lines (the probe `retire`, the key with no field, four halves of the fields, the record without the field), uses 7 orders of the key, and the reference stands with a part of its fields from the fourth line to the ninth (`outside/h582/out/run2/m.table.tsv`):

```
2  the record as the host holds it: the key and 16 fields   denied
3  a retire of a key never handed in                        missing
4  the key with no field                                    written
5  fields 1 to 8                                            written
6  fields 9 to 12                                           denied
7  fields 9 to 10                                           written
8  fields 11 to 11                                          denied
9  the record without field 11                              written
10 a Find for a word of the record                          1 result, complete, stale
```

**Where it stands in the code.** `crates/portable-gateway/src/lib.rs`, `write_decoded` (the binding and step 4 answer `Denied`); `crates/portable-gateway/src/write.rs`, `Sending::answer` (`memory_is_on` answers `Denied`) and `hand_in` (`is_masked(&it.key)` and the daemon's `invalid_input` both answer `Denied`); `crates/portable-gateway/src/serve.rs`, `Answered` and `Note` (the log line has `fault` for a `malformed_request` and `cause` for a Bind refused with `daemon_unreachable`, and nothing for a `denied`); `crates/daemon/src/kernel_routes/reference.rs`, `Refer::is_taken` (the key, each field and the stored form of the fields are scanned; the refusal names none).

**What I would change, small.**

- A word of the documents (no code): in the contract's row for `denied`, behind "No answer of this contract names that cause", one sentence for a host: "A `retire` of a key that the host never handed in tells the two apart and changes nothing: `denied` there says that the binding takes no write of the source now, and the hand-in is owed; `missing` says that it does, and the `refer` is one that the provider refuses, which no later send changes." I ran both halves of that sentence (l02, l03, l06).
- One member on the gateway's log line, as `fault` is one for `malformed_request`: on the line of a `refer` that the provider refuses for its own text, the member that it read the secret in (`key`, `fields` or `principal`), and no text of it. The line is the operator's, it is a function of the request and of Bind's own `principal` alone, so it tells nothing of the store, of the memory switch or of an archive. With it the first `denied` says that a field is the cause and that no later send helps, so the probe `retire` and the key with no field fall away (5 further lines in place of 7); which field it is still takes the halves. The request `OUTSIDE-use-prototype-log-names-the-member` has it built and run.
- The README's sentence on the log ("The line of a `refer` or a `retire` of `host_references` also holds `form`, which reads `refer` or `retire`") does not hold for the lines of a `refer` or a `retire` that is refused with `malformed_request`: 14 of 14 such lines in the run hold `fault` and no `form` (a05, a10, a12 to a17, a19, a20, a26, a27, a30, a31). Add "that is not refused with `malformed_request`", or give those lines `form` as well.

**For the statement.** None of this breaks O3.2: a hand-in that is not taken leaves nothing (`OUTSIDE-use-result-table-3` has the search: 0 of 40 markers of such lines in the data root and the logs, with the references that stand found as the control). It is the host's half, "the host rechecks access and fetches the current revision when needed", that the one word weighs on: a record whose hand-in is refused for its text is never a result, and the engineer is not told that this is so, nor for which record, nor why.
