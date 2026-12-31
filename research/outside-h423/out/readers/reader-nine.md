READER ANSWERS

Q1:
(a) The documents give none. The pinned release 1 build binds version 1 alone, and the default branch's gateway lists no `write` and no `host_references`, so a `refer` there answers `denied`. The nearest command, `cargo test --locked -p portable-conformance --test references`, runs case files on a scripted Rust value and prints no report.
(b) README 1337-1339 "No program of this repository serves `host_references` to a host's own lines yet"; README 1331-1332 "lists no `write` yet, nor the source `host_references`"; contract 1931 "No `write` yet"; 1968 "This build serves no `reference` source".
(c) sure

Q2:
(a) I send `refer` at: (1) the record's creation, for each principal who can read it; (2) a grant; (3) a grant behind a `retire`; (4) a change of the record's revision; (5) a handed-in field that no longer holds or is no longer permitted; (6) a Find result whose revision is not the record's present one; (7) a resend, unchanged, of a `refer` with unknown outcome. A new Bind needs none.
(b) 668-671 "at the record's creation, at a grant and at a grant behind a `retire`, and hands it in again ... when the record's revision changes or when a field"; 674-675 "hands it in again"; 1246 "send each `refer` of its key whose outcome is unknown again"; 672 "a new Bind calls for no hand-in". A field newly added that was never handed in: no sentence found; I guessed a new hand-in.
(c) sure for (1) to (7); guess for the added field

Q3:
(a) A `write` of `host_references` with `refer`: same key, same revision, the whole new `fields` list, and an `order` above the last one sent for that key, workspace and principal. One line for each principal it was handed in for, on that principal's binding.
(b) 670-672 "at a higher `order` ... the fields of a later hand-in take the place of the earlier ones"; 1032-1033 "rises with each new hand-in, also where the revision stays".
(c) sure

Q4:
(a) A `refer` with the key, the new revision, the same fields and a higher `order`, once for each principal it was handed in for.
(b) 670 "hands it in again, at a higher `order`, when the record's revision changes".
(c) sure

Q5:
(a) My own access check refuses the principal at once. On a version 2 binding bound for that workspace and that principal, I first resend any `refer` with unknown outcome, then send one `retire` (key, revision as handed in) for each key on my list and wait for each answer. Then I send `end`, or end the process, on each gateway that reaches the workspace for that principal. Reversed: the `end` retires nothing, each later `retire` there answers `denied`, the references still stand and match, and I must bind a new gateway for that workspace and principal to retire them.
(b) 676-680 "each such `retire` ahead of an `end` ... behind either the binding takes no `retire`"; 535 "retires no reference"; 576-577 "sends `end` to each gateway"; 1246 "defer the `retire` unless".
(c) sure on the order; fairly sure that the `end` is required

Q6:
(a) I fetch the record through my own access for this reader. If the fetch passes, I show the record as it stands (revision 6) and send a `refer` with the key, revision 6, the current fields and a higher `order`. I send no Read. If the fetch shows deletion or ended access, I show nothing and send a `retire`.
(b) 674-675 "shows the record as it stands and hands it in again"; 1237 "reread it through the host's own access for this reader instead of sending Read".
(c) sure

Q7:
(a) I show at most the 2 records that passed my fetch. I send a `retire` for each of the 30, wait for the answers, then send the same Find again, a bounded number of times, until a Find's results all pass or none is left. To a tool caller I forward nothing of the first answer, only the answer of a Find whose results all passed. If my bound runs out, I forward the results that passed with `host_references` reported `partial` and the gap `read_interrupted`.
(b) 675-676 "retires the reference when the record is deleted ... before it asks again"; 684-687 "asks the same Find again once the `retire`s are answered ... forwards the answer of such a Find alone"; 705-706 "says nothing of the host's records".
(c) sure

Q8:
(a) The workspace, the principal, the key or a digest of it, and the order. Nothing else stays: no revision and no fields. It keeps these for as long as the store stands.
(b) 1645-1647 "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else".
(c) sure

Q9:
(a) I never resend the line; it took no effect. Causes: (1) no Bind yet or an unknown handle: bind this gateway. (2) Binding of version 1, or Bind without `write` in `operations` or `host_references` in `sources`: bind a new gateway with them. (3) The build lists no `write` capability for the source: no new Bind of that build helps. (4) Binding made while memory was off or the configuration file unreadable: repair, then a new gateway (my guess at the action). (5) I ended the source or the binding: new gateway. (6) Wrong form or source name: correct the line (my guess at the action).
(b) 126-129 "for `host_references` it must be `refer` or `retire`"; 149-150; 1091-1093; 1245 "or was made while memory was off, or the host has ended the source"; 1245 "no new Bind of that build changes the answer".
(c) fairly sure

Q10:
(a) 20 `refer` lines, one on a binding of each principal, so 20 Binds and 20 gateway processes unless a binding for a principal already stands. Bound at once: at most 15 on the default branch's build and 4 on release 1's build. Neither serves `host_references`; for a build that does: no sentence found. I would bind in batches.
(b) 687-689 "under the principal it was handed in for ... and under no other"; 441 "A gateway process holds one binding"; 1028-1029 "holds no field for a workspace, a principal"; 1893-1894 "at most fifteen gateways at a time"; 1835-1838 "at most four".
(c) fairly sure

Q11:
(a) A field may not hold the first sentence of the body; fields hold metadata such as the title and labels. A file path may be the key only if it holds no content, no text made from it and no name I would not leave in the store, since the key or its digest stays after a `retire`. I would use an opaque record id.
(b) 1647-1650 "hands in no field that holds content of the record or text made from it ... chooses a key that holds no content of the record".
(c) sure for the field; fairly sure for the path

Q12:
(a) Recovery: no sentence found. I guessed: send a `refer` with an `order` sure to be above any earlier one, such as Unix milliseconds, or raise it step by step until `written`, then store the count durably. Answers: `written` if the order is above the last one or the line equals the standing one; otherwise `changed` with the standing pair, or `missing` if the key stands retired. `changed` names no order, and the source has no Read.
(b) 1033-1034 "a count that does not fall back while the store stands"; 1081-1084 "Any other `refer` answers `changed` ... or `missing`"; 1026 "bounds of a revision"; 668.
(c) guess for the recovery; sure for the answers

Q13:
(a) For each record, one `refer` on a binding of that workspace and principal: the key, the record's present revision, the permitted fields, and an `order` above the last one I ever sent for that key and principal, including the ones before the `retire`. An order at or below it answers `missing`.
(b) 669-670 "at a grant behind a `retire`"; 1083-1084 "or `missing` if the key stands retired"; 1645-1647 "and the order"; 1032-1033.
(c) sure

Q14:
(a) Now: my own access check refuses the reader, so my fetch keeps every such result from the reader, who is shown nothing of those records. I resend each `retire` a bounded number of times under a new request id with the same `write_id` and pair, after any `refer` with unknown outcome. If the binding must end, I end the gateway process and keep my own list of keys. Later: I send the remaining `retire`s on a new gateway bound for that workspace and principal. Until then the references can still match and take places at `limit`.
(b) 678-681 "sends the `retire`s that are left on a new gateway ... until then its own fetch keeps each such result from the reader"; 673-674; 683-684; 1246; 565-566.
(c) fairly sure

Q15:
(a) I forward the 3 results that passed, and for `host_references` a report with the outcome `partial` and the gap `read_interrupted`. I guessed that the 3 are those of the last Find, in its order. A `partial` report must carry `freshness`; which word: no sentence found, I guessed `stale`.
(b) 686-687 "forwards the results that passed, with the source reported `partial` and the gap `read_interrupted`"; 738-739 "`freshness` ... with `complete` and `partial`"; 704 "reports `stale` wherever a term was searched".
(c) sure on the outcome and the gap; guess on the freshness and on which Find

STOPS:
- A program that answers a host's own `refer` with `written`: none found (README 1337-1339; contract 1931, 1968).
- Recovery from a lost `order` count: 1033-1034 forbids the loss and no sentence gives a way back; `changed` names no order and 668 gives the source no Read.
- The `freshness` word of the host-made `partial` and `read_interrupted` report: 687 names none, 738-739 require one.
- Which Find's "results that passed" are forwarded when the bound runs out (the last Find alone, or all the Finds together): 687 does not say.
- What to forward of other sources, such as `memory`, named in the same forwarded Find when the bound runs out: no sentence found.
- "until a Find's results all pass or none is left" (685): unclear whether "none is left" means a Find with no results or a Find whose results were all taken out.
- A fetch that fails for another cause than deletion or ended access, such as my own store being down: no sentence on whether to retire or ask again.
- How many gateways can be bound at once on a build that serves `host_references`: 1838 (four) and 1894 (fifteen) speak of builds that do not serve it; the crate page's "a fifth gateway bound at once" is the suite's own limit.
- The count of Binds for 20 principals is derived from 441, 688 and 1028; no sentence states it, and no batch form of `refer` is defined.
- A field newly added to a record, or newly permitted, that was never handed in: 670-671 name only a field that "no longer holds" or is no longer permitted.
- A Find of `host_references` on a binding made while memory is off: 1091-1093 give `denied` for a `write`; no sentence for the Find, though 656-658 has one for `host_records`.
- The action after a `denied` caused by memory being off, and after a `denied` for a wrong form: 1245 names the causes and no specific step.
- 576-577 (take a workspace from a principal by `end`) against 678-680 (bind a new gateway for that same principal to send the `retire`s left).
- 1246 "defer the `retire` unless each such `refer` answers" against an access that must end at once: the host's own fetch is then the only guard, for an unbounded time.
- 1086-1087 "a `write_id` is correlation alone" against 1246 "the same `write_id`" on a resend: the documents do not say whether a new `write_id` on a resend of `host_references` matters.
- A file path as a key: 1648-1650 give conditions and no direct yes or no.
- `missing` to a `refer` whose principal may still read the record: 1241 says only that no reference stands; that the next step is a `refer` at a higher `order` is my inference from 669-670.
