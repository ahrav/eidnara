READER ANSWERS

Q1:
(a) The documents give none. No build they name answers a `refer` with `written`: the pinned build binds version 1 alone, and the default branch's gateway binds version 2 but lists no `write` and no `host_references`, so a `refer` there answers `denied`. The nearest thing is `cargo test --locked -p portable-conformance --test references` (also `--test version_2`), which runs the suite's case files on a scripted provider that is a Rust value. It takes no line of my host and prints no report; I did not run it.
(b) README 1337-1339 "No program of this repository serves `host_references` to a host's own lines yet"; README 1329-1335; contract 1931-1932 "No `write` yet ... answers `denied`"; contract 1968 "This build serves no `reference` source"; lib.rs 45-47 "the gateway of the same commit, which lists no `write` ... and no `host_references`".
(c) sure.

Q2:
(a) I send a `refer` at these moments. (1) Record created and the principal can read it: 668-669 "at the record's creation". (2) A principal is granted access: 669 "at a grant". (3) A principal is granted access again after a `retire`: 669-670 "at a grant behind a `retire`". (4) The record's revision changes: 670 "when the record's revision changes". (5) A field I handed in no longer holds or is no longer permitted: 670-671. (6) A Find result's revision is behind the record: 674-675 "hands it in again". (7) A `refer` answered `unavailable`: sent again unchanged, 1246. A new Bind or gateway is no such moment: 672 "a new Bind calls for no hand-in".
(b) Lines as given per moment.
(c) sure.

Q3:
(a) A `refer` with the same key, the same revision and the full new list of `fields`, with an `order` above the last one I used for that key and that principal. I send one such line for each principal that can read the record, on that principal's binding.
(b) 670-672 "at a higher `order`, when ... a field that it handed in no longer holds ... the fields of a later hand-in take the place of the earlier ones"; 1032-1033 "rises with each new hand-in, also where the revision stays".
(c) sure.

Q4:
(a) A `refer` with the same key, the new revision, a higher `order` and the same fields stated again in full, once for each principal that can read the record. Sending nothing would be wrong.
(b) 670 "hands it in again, at a higher `order`, when the record's revision changes"; 671-672 on fields taking the place of earlier ones.
(c) sure.

Q5:
(a) All lines go on a version 2 binding of that workspace and that principal whose Bind listed `write` and `host_references` (and `end`), once per workspace. First, each `refer` of that principal with an unknown outcome is sent again unchanged until it answers `written`, `changed` or `missing`. Second, one `retire` {key, revision} for each key in my list, each awaited; on `changed` I retire again at the pair it names. Third, `end` on each gateway that reaches the workspace for that principal, or I end those gateways. The other way round: the `end` retires nothing, each later `retire` there answers `denied`, and the references stand on in the store. I must then bind a new gateway for that workspace and principal and send the `retire`s there; until then only my own fetch withholds the results.
(b) 675-680 "sends each such `retire` ahead of an `end` ... behind either the binding takes no `retire`"; 535 "retires no reference"; 576-577; 1246 "Ahead of a `retire` of `host_references`, send each `refer` ..."; 1245 "or the host has ended the source".
(c) sure.

Q6:
(a) I run my own fetch for this reader. If it passes, I show the record as it stands now (revision 6) and send a `refer` with the key, revision 6, the current permitted fields and a higher `order`. I send no Read; it would answer `denied`. If the fetch shows the record deleted or access ended, I show nothing and send a `retire` instead.
(b) 673-676 "shows the record as it stands and hands it in again"; 668 "a Read of it answers `denied`"; 1237 "reread it through the host's own access ... instead of sending Read".
(c) sure.

Q7:
(a) I show none of the 30. I send a `retire` (the result's key and revision) for each of the 30 on this reader's binding, wait for the answers, and send the same Find again. I repeat this a bounded number of times of my choosing, until every result of one Find passes or none is left. The first `complete` speaks only of the references handed in, not of my records. To a tool caller I forward only the answer of the Find whose results all passed, never the first answer. If my bound runs out first, I forward the results that passed with the source reported `partial` and gap `read_interrupted`.
(b) 675-676 "also where its fetch shows either, before it asks again"; 683-687; 706-707 "says nothing of the host's records".
(c) sure. Whether a human reader sees the 2 passing records before the repeats end: no sentence found; I guess yes.

Q8:
(a) The workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference: the revision and the fields go. It keeps them for as long as the store stands.
(b) 1645-1647 "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order ... for as long as the store stands".
(c) sure.

Q9:
(a) I never resend the same line; the denied line took no effect and no `reach` helps. The named causes and my action for each: (1) unknown handle, no Bind yet, or a binding that an `end` ended: bind first, or start a new gateway. (2) Binding not of version 2, or its Bind lacked `write` in `operations` or `host_references` in `sources`: bind a new gateway with them. (3) The build lists no capability or no `write` for `host_references`: no new Bind of that build helps, so I stop; today's default-branch build is this case. (4) Binding made while memory was off or a configuration file could not be read whole: the answer does not say which; I have it repaired, end the gateway and bind a new one. (5) I ended the source by `end`: I send on a new gateway bound for that workspace and principal.
(b) 149-154; 126-129; 537-538; 1091-1095; 1245 "For a `write`: the binding does not allow this write ... or was made while memory was off, or the host has ended the source ... no new Bind of that build changes the answer"; 1931, 1968.
(c) sure.

Q10:
(a) 20 `refer` lines, one on a binding of each principal. A `write` names no principal, and a reference is found only under the principal it was handed in for. That takes 20 bound gateways: up to 20 Binds on 20 gateway processes, fewer new ones where a gateway for that workspace and principal already stands. A gateway may end after `written`, since the reference outlives it. At one time: 4 gateways on the pinned build, 15 on the default branch's build, with one daemon connection kept free for `stop`. Neither serves `host_references`; for a build that does: no sentence found. I guess 15 and work in two rounds.
(b) 34-36 "no member of it names ... a principal"; 195; 441 "A gateway process holds one binding"; 687-689; 672; 1835-1838 "at most four gateways at a time"; 1893-1894 "at most fifteen".
(c) sure on 20 and 20; guess on the bound for a build that serves the source.

Q11:
(a) No for the first sentence of the body: a field holds no content of the record and no text made from it. Title and labels are permitted metadata, also where they repeat words of the content. The key may be a file path only if the path holds no content, no text made from content, and no name I would not leave in the store for as long as it stands, since the key or its digest stays behind a `retire`. File paths usually carry such names, so I would use an opaque id of my own.
(b) 1647-1650 "A host hands in no field that holds content ... A host chooses a key that holds no content of the record ... and no name that it would not leave in the store"; 1023; 1173-1174.
(c) sure on the field; fairly sure on the key, since the documents do not name file paths.

Q12:
(a) The contract requires a count that does not fall back. It gives no request that returns the last order and no recovery. I would send the `refer` with an order sure to be above every earlier one; my guess is a durably stored count or a clock's milliseconds, within 0 to 2^53-1. The answer is `written` if the provider knows no order for the key and principal, the order is above the last, or the line equals the standing one in every member. It is `changed` with the standing pair if the order is not above and a reference stands, and `missing` if the key stands retired. On `changed` or `missing` nothing changed and neither names the last order: I raise the order and send again until `written`.
(b) 1032-1034 "a count that does not fall back while the store stands"; 1081-1084; 1240-1241; 1026. Recovery: no sentence found.
(c) sure on the answers; guess on the recovery.

Q13:
(a) One `refer` for each record that principal can read again, on a binding of that workspace and principal: the key, the record's present revision, the permitted fields, and an `order` above the last one I used for that key and principal before the `retire`. The provider keeps that order behind the `retire`; an order not above it answers `missing`.
(b) 668-670 "at a grant behind a `retire`"; 1081-1084 "or its `order` is above the last one there ... `missing` if the key stands retired"; 1032-1034; 1645-1647.
(c) sure.

Q14:
(a) Now: my own access check refuses that reader, so no result of the source passes my fetch and the reader is shown nothing. I resend each `retire` a bounded number of times, each under a new request id, on a binding of the same store, workspace identity and principal. Before that I resend any `refer` of the key with an unknown outcome and defer the `retire` until it answers `written`, `changed` or `missing`. If the binding must go at once, I end it by `end` or by ending the gateway process, and keep my own list of keys. Later: I bind a new gateway for that workspace and principal and send the `retire`s that are left. Until then the pointers stay in the provider's store.
(b) 673-674; 678-681 "sends the `retire`s that are left on a new gateway ... until then its own fetch keeps each such result from the reader"; 1246; 565-566.
(c) fairly sure.

Q15:
(a) I forward the 3 results that passed my fetch and no other, and for `host_references` a report with outcome `partial` and gap `read_interrupted`. `freshness` is required with `partial`, and no sentence gives its word here; I guess `stale`, which the provider reports wherever a term was searched. Whether the 3 are the last Find's passing results or all that passed across the repeats, and their order: no sentence found. I guess the last Find's passing results, in its rank order, with key and revision as answered.
(b) 686-687 "forwards the results that passed, with the source reported `partial` and the gap `read_interrupted`"; 742-744; 704.
(c) sure on the results, outcome and gap; guess on freshness and on which Find.

STOPS:
- Q1: no command or build serves `host_references` to a host's own lines (README 1337-1339; contract 1931, 1968). I cannot try any rule below against a running program.
- Q12: no rule for a host that lost its `order` count. `changed` and `missing` name no order, and `changed` names the standing pair but not the standing fields, so I cannot check that my fields stand.
- Q15: 686-687 gives the outcome and gap words but no `freshness` word, which 742-744 requires with `partial`.
- Q15/Q7: "the results that passed" does not say which Find's results (last or all repeats) or their order, nor which revision to forward when a passing result's revision is behind the record.
- Q7/Q15: no rule for the reports of other sources (such as `memory`) in the same forwarded Find, or for results of other sources that share the `limit`.
- Q7: no rule for the repeat loop when a `retire` answers `unavailable`; "once the `retire`s are answered" does not say whether `unavailable` counts as answered.
- Q7: no sentence on whether a human reader may see the passing results before the repeated Finds end.
- Q10: the gateway bounds (4 and 15) are stated only for builds that do not serve `host_references`; no bound for a build that does, and no way to hand in for several principals on one binding.
- Q5/Q14: 576-577 says to `end` each gateway of a principal whose workspace is taken, while 678-680 has me bind a new gateway for that same principal to send the leftover `retire`s. They are reconcilable, but no sentence says so.
- Q14: no bound on how long leftover `retire`s may wait, and no rule for a provider that never answers them.
- Q11: a file path as a key is not named; I applied the rule on names I would leave in the store (1648-1650).
- Q13: line 670 attaches "at a higher `order`" to hand-ins after a revision or field change; for a grant behind a `retire` the higher order follows only from 1032-1033 and 1081-1084.
- 1243 says that for a `refer` answered `written` "the caller has nothing to do", while 1219-1220 says a `written` "need not mean that this send changed anything", and 1100-1101 says a resend does not settle whether the first send took effect.
- Disclosure: one `grep` on `lib.rs` printed the first 200 characters of its line 162, outside the allowed 110 lines. I did not use it.
