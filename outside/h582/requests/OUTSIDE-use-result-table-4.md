OUTSIDE use: result table, part 4 of 4: what a refused refer leaves of its order, and hand-ins at the contract's bounds

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h582 (use, ergonomics; for the source's statement O3.2). Session `o`, made by `outside/h582/mk-bounds.sh`, run by `outside/h582/run-one.sh` on the release build of the default branch at `4660e6fa98` that part 3 describes (the payload of `bun run payload:release`, its inputs taken from the release `eidnara-2026.12.29` and checked 8 of 8 against the lock), on `eid-outside/eid-1/outside-h582-ergonomics`. Two runs on fresh data roots, `out/run-o-1-release` and `out/run-o-2-release`: `cmp` finds their tables (28 lines) and their searches equal.

| id | what was sent | answer | log line holds |
| --- | --- | --- | --- |
| o01 | a first refer of a key at order 5 with a link that carries a password | `denied` | denied, form refer |
| o02 | the key at the same order 5 without the link | `written doc/o-same r1` | written, form refer |
| o03 | a refer of a second key at order 1 (control) | `written doc/o-over r1` | written, form refer |
| o04 | that key at order 2 with the link | `denied` | denied, form refer |
| o05 | a Find for the field that stood ahead of the refused hand-in | `1 result(s); complete, stale` | complete |
| o06 | that key at the same order 2 without the link | `written doc/o-over r2` | written, form refer |
| o07 | fields of 512 bytes together, 499 of them quotation marks | `written doc/o-quotes r1` | written, form refer |
| o08 | fields of 512 bytes together, 499 of them the control character U+0001 | `written doc/o-ctl r1` | written, form refer |
| o09 | 16 fields of 32 bytes each | `written doc/o-16 r1` | written, form refer |
| o10 | a key of 512 bytes | `written <the key of 512 bytes> r1` | written, form refer |
| o11 | a key that holds a tab and a line feed | `written <the key as sent> r1` | written, form refer |
| o12 | a key that holds U+0000 | `written <the key as sent> r1` | written, form refer |
| o13 | a field that holds U+0000 | `written doc/o-fnul r1` | written, form refer |
| o14 | 16 empty fields | `written doc/o-empty r1` | written, form refer |
| o15 | revision 0 and order 0 | `written doc/o-zero r0` | written, form refer |
| o16 | revision 2^53-1 and order 2^53-1 | `written doc/o-max r9007199254740991` | written, form refer |
| o17 | a key and a field with letters outside the basic plane | `written doc/o-🚢-hafen r1` | written, form refer |
| x07 | a Find for the marker of o07 | `1 result(s); complete, stale` | complete |
| x08 | a Find for the marker of o08 | `1 result(s); complete, stale` | complete |
| x09 | a Find for the marker of o09 | `1 result(s); complete, stale` | complete |
| x10 | a Find for the marker of o10 | `1 result(s); complete, stale` | complete |
| x11 | a Find for the marker of o11 | `1 result(s); complete, stale` | complete |
| x12 | a Find for the marker of o12 | `1 result(s); complete, stale` | complete |
| x13 | a Find for the marker of o13 | `1 result(s); complete, stale` | complete |
| x15 | a Find for the marker of o15 | `1 result(s); complete, stale` | complete |
| x16 | a Find for the marker of o16 | `1 result(s); complete, stale` | complete |
| x17 | a Find for the marker of o17 | `1 result(s); complete, stale` | complete |

What the rows add up to, all of it for the statement:

- A `refer` that is refused for its text leaves nothing, its order included: the same key at the same order without the link was `written` (o01, o02), also where a reference stood under the key (o03, o04, o06), and that reference stayed as it was meanwhile (o05). The contract: "The provider keeps nothing of such a `refer`, and a reference that stands under the key stays as it was." The search of the data root and the gateway's log: 0 files hold the plain field that stood beside the link in o01 and in o04, 0 hold the link's password, 0 hold the field of o03 once o06 had taken its place, and the two fields that stand are found in `kernel.sqlite` (`out/run-o-1-release/scan-behind-the-stop.tsv`, 6 rows).
- At every bound that the contract gives, the hand-in was `written` and a Find gave the key and the revision back as they were sent, compared as JSON values (10 of 10: o07 to o13, o15 to o17): 512 bytes of fields of which 499 are quotation marks, and of which 499 are the control character U+0001, both of which the stored form escapes to more bytes; 16 fields of 32 bytes; a key of 512 bytes; a key with a tab and a line feed; a key and a field with U+0000; revision and order 0; revision and order 2^53-1; letters outside the basic plane in the key and in a field. Sixteen empty fields were `written` too (o14) and, having no word, are found by no Find.
- No sentence of the documents is contradicted by a row of this part.

Also run behind part 3, on the same release build:

- The tool mode, for the README's sentence "The tool mode serves no `host_references`: a Find of it reports `denied`". `eidnara-host gateway --tools '<bind>'` with a `<bind>` of versions 1 and 2 whose `sources` list `memory` and `host_references`; an `initialize` of revision `2025-11-25`; two calls of `memory_find`. The launch's line in the log lists one capability, `memory`, and none for `host_references`; a Find of `host_references` alone answered `{"request_id":"call-1","results":[],"sources":[{"source":"host_references","outcome":"denied"}]}` with the second text block "Do not resend; the binding does not allow the request."; a Find of both answered `complete` and `current` for `memory` and `denied` for `host_references`. The sentence holds (`outside/h582/out/tool-mode/`, one run).
- A second whole run of `run-all.sh` on the release build (`out/run6-release`): its table equals the first's (`cmp`, 429 lines). With it the run-to-run spread of the release build's times is known: a refused `refer` a median 0.401 and 0.440 ms, a `refer` that is written 4.30 and 4.33 ms.
- The prototype on a release build, two runs (`out/run7-prototype-release-1`, `-2`); the figures stand in the request `OUTSIDE-use-prototype-log-names-the-member`.

The rows of "The caller's action for each word", followed to the letter behind each answer (the fourth part of the bet), on the debug build of the default branch at `4660e6fa98`:

| answer | the row's act | lines until the record is found again | run |
| --- | --- | --- | --- |
| `changed` behind a `refer` | "it hands the record in again at an `order` above every order that it can have sent for the key" | 1 (`written`; a Find gives it by the new field and not by the old) | s02 to s05, `out/run-s-1` |
| `missing` behind a `refer` | the same | 1 | s07 to s09 |
| `unavailable` | "send it again a bounded number of times ... with the same `write_id`, form, pair, content, `order` and `fields`" | 1 (at a deadline of 5,000 ms behind one of 1 ms) | n05 to n07, `out/run-n-1` |
| `malformed_request` | "Fix the request; the same line is refused again" | as many as the engineer needs to find the member: the log's `fault` names the rule and the form (the finding `OUTSIDE-use-fault-names-the-form`) | a05 and thirteen more |
| `denied`, the binding | "bind a new gateway if the binding should allow the request" | 1 Bind and the line again | c01 to c03, c12 against b1 |
| `denied`, memory off or an archive | "the host sends it again ... when it learns of the end in another way or at times of its own choosing" | 1, once memory is on (l04) | l01, l04, l05 |
| `denied`, the `refer` refused for its text | "a new binding neither lifts an archive nor has the provider take such a `refer`"; the row does not say how the host tells this case from the one above | never: 3 of 3 sends on three gateways `denied`, no Find names the record; 7 further `write` lines where the host goes looking for the member | r11 to r33, `out/run-r-1`; `out/run2/m.table.tsv` |

The search behind the sessions `r` and `s`: 0 files hold the field that stood beside a refused link or label, a field that a later hand-in replaced, or one that a `retire` took out; the field that stands is found (`scan-behind-the-stop.tsv` of each).
