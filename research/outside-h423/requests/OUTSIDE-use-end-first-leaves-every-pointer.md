OUTSIDE use: an access end has two written acts and no order; `end` first leaves every pointer of the reader who left, and the retire then needs a new gateway bound in her name

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h423 (use, usability; O3.2). Build: the default branch's tip `4a6ff1b9eb`, host x86_64, on the scripted provider (`ScriptedProvider::optional_operations().with_write()`), the one thing at the tip that serves `host_references`.

**What the documents say of the moment a reader's access ends.** Four places of `docs/portable-contract.md`, and none puts them in an order:

- 669: "It retires the reference when the record is deleted or the principal's access ends".
- 576: "So a host that takes a workspace from a principal sends `end` to each gateway that reaches it for that principal, or ends that gateway."
- 535: "An `end` of `host_references` retires no reference."
- 597 to 601: "From the instant it writes an `end`, or begins to end a gateway in order to take a source or the binding from its principal, ... The host drops every key, revision and text it holds under the affected source or handle no later than the first of these: the answer to `end`, ...". For `host_references` the keys are the host's own, and its list of them is what every `retire` needs.

**What I did.** The same scripted day as in my finding on handing in, with one change: when carol leaves, the host reads the section End first. It sends `end` for `host_references` on carol's binding and then the `retire` of each of the six pointers it handed in for her. From `research/outside-h423/second` on the branch `eid-outside/eid-1/outside-h423-usability`:

```
CARGO_TARGET_DIR=../../../target cargo run --offline --bin day -- end-first <dir>
```

Run twice, equal byte for byte with the handles cut (`day-end-first.tsv` 10,598 bytes, sha256 `c4b2629a9c00593f...`; `day-end-first.transcript` 106,865 bytes).

**What I saw, word for word** (`day-end-first.transcript`, lines 141 to 146, and `day-end-first.notes`):

```
gw-carol-5 > {"end":{"handle":"@H@","request_id":"e-109","source":"host_references"}}
gw-carol-5 < {"request_id":"e-109","outcome":"ended"}
gw-carol-5 > {"write":{"deadline_ms":1000,"handle":"@H@","request_id":"w-110","retire":{"key":"doc-01","revision":1},"source":"host_references","write_id":"h423-write-111"}}
gw-carol-5 < {"request_id":"w-110","outcome":"denied"}
```

and so for each of the six: `retire doc-01@1 for carol: {"outcome":"denied","request_id":"w-110"}` to `retire doc-06@1 for carol: {"outcome":"denied","request_id":"w-120"}`. 6 of 6 retires denied, 0 pointers taken out.

The table's column "pointers that stand for no reader", seen from outside by a Find for each field's word under each principal on a fresh binding: 0 in row 08, then 6 (`carol:doc-01` to `carol:doc-06`) in row 09 and in every row to the day's end (rows 09 to 14, across the host's own restart in row 10 and the store's restart in row 11). Under the other order (retire, then nothing more), the same column reads 0 in rows 09 to 12 of `day-letter.tsv`.

The cure, row 15: `the cure: a new gateway is bound for carol, who left, and each pointer the host still lists for her is retired` costs 1 Bind in the name of the principal whose access has ended, on a gateway process of its own, and 6 `retire` lines, each `written`; the column then reads 0. It can be done only by a host that kept its list of carol's keys, which line 600 read to the letter has it drop.

The same in the smallest form, `cargo run --offline --bin probe`, part B: behind `{"end":{...,"source":"host_references"}}` answered `ended`, the Find on that binding reports `denied`, the `retire` answers `denied`, and a new gateway bound for the same principal finds both pointers: `"results":[{"key":"doc-1","revision":7,"source":"host_references"},{"key":"doc-never-2","revision":1,"source":"host_references"}]`.

**The action table sends the host the wrong way.** The row `denied` says of a `write`: "the binding does not allow this write of this source, or was made while memory was off; no `reach` makes the write allowed", and ahead of it: "bind a new gateway if the binding should allow the request". It does not name the cause met here (the host itself ended the source), and the cure it leads to is a Bind for a principal who is gone.

**Three fresh readers** (three helper sessions with the documents alone; `research/outside-h423/out/readers/`). Asked for "the exact sequence of requests your host sends about that principal": 3 of 3 wrote retire first and `end` last, and 3 of 3 wrote that they inferred it: "No single sentence orders retire before end" (reader three), "`retire` before `end`: no sentence found; inferred from 535 and 537-538" (reader one), "No single sentence gives the order retire, then end" (reader two). 3 of 3 listed among their stops that lines 597 to 603 pull against keeping the list of keys that a later `retire` needs, and reader one added: "After an `end` sent first, retiring needs a new Bind for a principal whose access has ended. No sentence says whether that is intended." They are sessions of language models and no persons.

**Against O3.2.** With `end` sent and acknowledged, which is the act that the section End gives for taking a source from a principal, the key, the revision and the fields of six records stand at the provider for a reader whose access has ended, and are matched by any later binding in her name. Nothing of a record's text is there. The host's half (its own fetch) still shows her nothing.

**Where it stands.** The documents: lines 535, 576, 597 to 603, 669 and the row `denied` at 1230. The provider does what they say, and the case file `reference-forms-of-each-source.json` holds it ("an end closes the source on its gateway to every form and retires no pointer"). No code is at fault.

**What I would change.** One sentence at 669, behind "or the principal's access ends": "It sends each such `retire` ahead of an `end` of the source or of the binding and ahead of the gateway's end, since neither retires a reference and behind either the binding takes no `retire`; the rule on what the host holds under an ended source does not reach the host's own list of the keys it handed in." And five words in the row `denied`: "or the host has ended the source". Beyond sentences, and so the lead's while new work is paused: an access end costs one `retire` a key on a binding in the leaver's name (6 here, 1,001 for a reader of 1,000 records in `cargo run --offline --bin scale 100 1000`), so a `retire` that names no key (seat h349 prototyped one) would make it one line.

**The two other ways of taking a binding from a reader do the same** (`cargo run --offline --bin probe`, part I). An `end` with no `source`: `{"outcome":"ended","request_id":"e-1"}`, then the `retire`: `{"outcome":"denied","request_id":"w-2"}`. A gateway that is ended with no `end`: nothing is retired. A new gateway bound in carol's name then finds both pointers (`"results":[{"key":"doc-1","revision":1,"source":"host_references"},{"key":"doc-2","revision":1,"source":"host_references"}]`) and retires them, each `written`.

**What this leaves unestablished.** A real build, since none serves the source.
