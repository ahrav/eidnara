OUTSIDE explore: result table, part 2 (for and against the statement, the sentences, what is not established)

## What I need

Nothing. This is an outside seat's result table for the lead. Part 1 (`OUTSIDE-explore-result-table.md`) holds the runs and their counts.

## What I have

Seat h409 (explore, fields; O3.2). The statement: a reference-only source leaves identifiers and permitted metadata alone in the store, and the host rechecks access and fetches the current revision when needed.

### H. Each thing I tried, in its order

| # | What I did | What I saw | The count |
| --- | --- | --- | --- |
| 1 | Handed a changed record in from a count that had fallen back by a gap, on the landed scripted provider | `changed(revision 1)`; the Find names the earlier revision by the earlier fields and nothing by the new ones | 6 of 6 gaps; `gap + 1` sends by the next count, 2 to 36 by doubling |
| 2 | Handed new fields in at an unchanged revision from such a count | `changed(revision 1)`, the host's own pair; the earlier fields stand | 1 of 1; 1,049 of 18,929 schedules end so with the host settled |
| 3 | Gave a reader back behind a `retire`, from such a count | `missing()` twice; the Find names nothing | 2 of 2 |
| 4 | Handed in once at the largest order | every later `refer` `changed`, behind a `retire` `missing`; one above is `malformed_request` | 4 of 4 |
| 5 | Retired under the old key and handed in under a new one | `written`, `written`; the Find names the new revision | 2 sends |
| 6 | Deleted a workspace on the scripted provider behind a hand-in | `the delete Ok(None); Find Some(1)` | 1 of 1 |
| 7 | Ran every schedule of one key and one reader up to five changes at the landed rule, for three hosts | three kinds of wrong end that the host holds as settled | part 1, table B |
| 8 | Laid the first prototype over the provider (an answer names the order, a `retire` carries one) | 0 wrong ends for a host that keeps its count; 222 and 235 left for one that keeps nothing | table B |
| 9 | Put the second prototype into the scripted provider (the fence at a write, and the count anew) | 0 dead and 0 lost for every host of one process; 0 of all three with the count anew | tables B, C |
| 10 | Ran all 134 landed case files behind each form of the fence | 119, 118, 118, 117 pass against 119 | table E |
| 11 | Drew 1,000,000 schedules a row at eight changes, three faults, two restarts | the same zeros and the same kinds | table C |
| 12 | Ran a host of two processes | the fence at a write leaves 40 dead and 20 lost of 223,236; the order named leaves 0 | table D |
| 13 | Moved the fence to the Bind, and tried a new Bind at a takeover | each takes those to 0; the first parts from one landed case more | tables D, E |
| 14 | Wrote the two shortest wrong schedules as case files with the fence's answers, and sent the same lines by the test itself | the loader refuses both ("no answer to this `write`, which the binding allows, is Denied"); sent directly, landed answers `written` and each fence `denied` | 2 of 2 files; `OUTSIDE-explore-the-fences-denied-is-a-third-cause.md` |
| 15 | Ran the schedules again with no line ever held | at the landed rule a host that keeps its count ends right in every schedule; one that keeps nothing still ends stale | 0 of 3,652; 176 of 4,034 (table B) |
| 16 | Drew 3,000,000 schedules a row at twelve changes, four faults, three restarts | the same zeros and the same kinds | table C |

### I. For the statement

- For a host of one process that keeps its count and its unanswered lines across its restart, no explored schedule ends with the store naming a record that is deleted or closed to the reader, or naming other fields or another revision than the record's, while the host holds the key as settled: 0 of 15,028, 0 of 467,874, and 0 of 1,000,000 drawn. The first half of the statement can be kept through the contract as landed by such a host.
- At the landed rule every dead and every lost end needs a line that reaches the store late: with no line ever held, a host that keeps its count ends right in every schedule, also where it loses its unanswered lines (0 of 3,652; 0 settled of 29,372; 0 of 1,000,000 drawn). The stale ends need a fallen count alone.
- Nothing of a record's content is in any of these runs: a hand-in is a key, a revision, an order and two short fields, and the store's answers name a pair and no field. I searched no file for content; the seats h224, h291 and h349 did.
- The second half (the host rechecks and fetches) is the host's own and was not run. What a Find names is what the host would fetch and check; a dead pointer is therefore refused at the host's fetch and shows the reader no content.

### J. Against the statement: each case in which it was not met

1. **A dead pointer stands and the host holds the key as settled.** A hand-in that its gateway still holds reaches the store behind the `retire` of a host that no longer knows the line: a host that ended and started again (148 of 14,762 with one fault; 3,491 of 445,322 with two; 970 of 1,000,000 drawn), or the second process of a host (592 of 223,236). The store then holds and matches the key and the fields of a record whose access ended. `OUTSIDE-explore-a-held-hand-in-passes-the-retire.md`.
2. **Fields that the host no longer permits stand, and the answer does not say so.** Behind a fallen count a hand-in of new fields at an unchanged revision is `changed` with the host's own pair: 1,049 of 18,929; 39,227 of 956,601; 8,691 of 1,000,000 drawn; 13,438 of 322,201 for two processes with a count each. `OUTSIDE-explore-changed-at-the-hosts-own-pair-hides-the-earlier-fields.md`.
3. **The current revision cannot be handed in.** Behind a fallen count the store goes on naming the earlier revision; the host's fetch by the key still gets the record as it is, so no stale content passes, but the record is found by its earlier fields alone until `gap + 1` sends, or about log2 of the gap by doubling, have passed. In the drawn run a host that keeps nothing ends 512,113 of 1,000,000 schedules knowing that its pointer is out and with no order that passes. `OUTSIDE-explore-a-fallen-count-closes-the-key.md`.
4. **A live record has no pointer and the host holds the key as settled** (the late `retire`): 51 of 15,028; 2,825 of 467,874; 996 of 1,000,000 drawn; 800 of 223,236 for two processes. Nothing is kept that should not be; the reader does not find what the reader may read. `OUTSIDE-explore-the-late-retire-counted.md`.
5. **The scripted provider keeps a deleted workspace's pointers**, and no case holds what a delete does to one. `OUTSIDE-explore-the-scripted-delete-leaves-references.md`.

### K. Each sentence of the documents that a run touches

| Sentence | Where | What the run says |
| --- | --- | --- |
| "A host takes it from a count that does not fall back while the store stands." | `docs/portable-contract.md`, lines 1005 to 1006 | Incomplete: nothing says what a host does once it has fallen back; `changed` and `missing` name no order (rows 1 to 4 of table H) |
| "compare the pair it names with the host's own record and decide again under the rules for references" | the action table, `changed` | Misleads where the pair is the host's own: the fields sent did not replace the ones that stand (row 2) |
| "for a `refer` the caller has nothing to do" | the action table, `written` | Contradicted by the late `retire`: behind this `written` a held `retire` takes the pointer out (case 4) |
| "no reference stands under the key for this workspace identity and principal" | the action table, `missing` of a `write` of `host_references` | Holds at the answer and no longer: a held hand-in stands one line later (case 1) |
| "Ahead of a `retire` of `host_references`, send each `refer` of its key whose outcome is unknown again ... and defer the `retire` unless each such `refer` answers" | the action table, `unavailable` | Incomplete: it binds a host that still knows the line; no sentence carries the duty across the host's own end or to a second process |
| "An `order` on a `retire`. ... the loss is on the safe side and the host's next hand-in repairs it." | the spec #2433, what waits | The host has no next hand-in, since its last answer was `written`; and the other direction, a late hand-in behind a `retire` that found nothing, is not on the safe side and is not named |
| "taken from something that never falls back, such as a clock" | the spec #2433, KTD4 | A clock that was stepped is a count that fell back; a day's step is 28 sends a key by doubling |
| "A late `refer` is therefore never a first hand-in on the real build." | the spec #2433, KTD11 | Holds for a key that was handed in before; in the dead schedule the late `refer` is the key's first, since the `retire` ahead of it answered `missing` and left nothing |
| "A workspace's delete takes the rows as it takes every decision" | the spec #2433, KTD13 | The scripted provider's delete leaves them (row 6), and no case holds either |
| "a `write` and a `capture`, which are denied, never are" (shed) | `crates/portable-gateway/src/serve.rs`, the documentation of `serve_arrivals` | Read, not run: once #2079 serves a `write`, whether a `write` that waited is shed decides how late a line that the gateway has read can be |

### L. The bet's expectations against what was found

1. "A host that follows the action table alone never hands in again behind a fallen count; a rename is answered `changed` with the host's own pair; probing costs about log2 of the gap; one hand-in at the largest order closes its key": each found. By the contract's own wording (the next count) the cost is `gap + 1`; doubling is named nowhere.
2. "No unsafe end for a host that keeps its unanswered lines; at least one for a host that does not, beside the late `retire`": found (0; 148 and 3,491; 51 and 2,825).
3. "The prototype: one more send a key behind any gap, and zero ends of both kinds": found for a host that keeps its count (2 sends; 0, 0, 0). Not found for a host that keeps nothing: 222 dead and 235 stale stay, each a line of the ended host that passes its successor's. That sent me to the second prototype, which I had not planned.

### M. What did not hold

- My first form of the fence did not hold for a host of two processes; I had filed it as holding "for every host". The correction is `OUTSIDE-explore-the-fence-for-a-host-of-two-processes.md`.
- My first count anew let a `retire` on a new gateway keep the old order, so the next hand-in of that gateway was refused (652 open ends at three changes); the rule now marks a gateway that has only retired a key, and the tables are of the corrected rule.
- The fence at the Bind, which needs no rule of the host, parts from a landed case that I had not expected to meet (two workspace ids of one project).

### N. What is not established

- No real build was run: the tip serves no `reference` source, and its gateway no `write`. Every count is of the scripted provider's rule. The ticket's branches of #2435 were read in two places (the row's answer, the name of the delete's test) and not run.
- The counts are of schedules inside the stated bounds (one key, one reader, at most five changes, two faults, one restart; eight, three and two in the drawn run). They say that a kind of end exists and how the rules compare; they do not say how often a host meets one.
- How late a line can be on a real build: read from the gateway's source, not measured.
- A host that ends the gateway it leaves and waits for its exit before it goes on was not modelled; it narrows a held line to one that the daemon already has.
- More than two processes, a process that comes back after it stopped, a lease between processes, two keys that a host changes in one act.
- The fence on the real build: where the number of a route stands in the daemon, and whether a restart ends every older gateway there, as it does on the scripted provider.
- Times: none measured and none claimed; every figure is a count.
