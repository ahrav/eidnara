READER ANSWERS

Q1:
(a) None. The documents give no command that sends a `refer` line and gets `written`. The pinned release 1 build binds version 1 alone. The default branch's gateway lists no `write` and no `host_references`, so a `refer` there answers `denied`. The nearest thing is `cargo test --locked -p portable-conformance --test references`, which runs the `host_references` cases on a scripted provider with typed Rust requests and prints no report.
(b) README 1337-1338 "No program of this repository takes a `refer` line from a host yet"; README 1331-1335 "lists no `write` yet, nor the source `host_references`"; contract 1932-1933 "No `write` yet"; contract 1962 "This build serves no `reference` source"; lib.rs 44-47.
(c) sure.

Q2:
(a) My host sends a `refer` at these moments: (1) when a principal may first read the record, at creation or at a later grant; (2) when the record's revision changes; (3) when a field I handed in no longer holds; (4) when a field I handed in is no longer permitted; (5) when a Find result names a revision that is not the present one, after showing the record; (6) as an unchanged resend when a `refer` has an unknown outcome, also ahead of a `retire` of its key; (7) after `changed` or `missing` to a `refer`, where I "decide again".
(b) (1) to (4): contract 668-671 "when that principal may first read it ... revision changes ... no longer holds or is no longer permitted". (5): 672-673 "hands it in again". (6): 1241 "send each `refer` of its key whose outcome is unknown again". (7): 1235-1236 "decide again under the rules for references"; a new hand-in at a higher order is my inference.
No sentence found for access regained after a `retire`, for a new gateway or Bind, or for a lost store. I guess: `refer` at a higher order on regained access, and nothing on a new gateway, since 675-676 says neither `end` nor the gateway's end retires a reference.
(c) sure for (1) to (6); guess for the rest.

Q3:
(a) A `write` of `host_references` with `refer`: same key, same revision, the new title in `fields` (all permitted fields again, since they replace the earlier ones), and an `order` above the last one I sent for that key, workspace and principal. I send one on the binding of each principal the record was handed in for, and expect `written`.
(b) Contract 669-671 "hands it in again, at a higher `order`, when ... a field that it handed in no longer holds ... the fields of a later hand-in take the place of the earlier ones"; 1027-1028 "rises with each new hand-in, also where the revision stays".
(c) sure.

Q4:
(a) A `refer` with the same key, the new revision, a higher `order` and the same `fields` sent again, once on each principal's binding.
(b) Contract 668-670 "hands it in again, at a higher `order`, when the record's revision changes"; 670-671 on the fields being replaced; 1171-1172 "Revisions are compared for equality alone".
(c) sure.

Q5:
(a) All on that principal's own binding: a gateway bound for the workspace and that principal, version 2, with `write` and `end` in `operations` and `host_references` in `sources`.
1. Resend, unchanged, each `refer` of the principal's keys whose outcome is unknown, until it answers `written`, `changed` or `missing`.
2. Send one `retire` {key, standing revision} for every key in my own list of hand-ins for that principal, and wait for each answer. `written` or `missing` is done; on `changed`, retire the pair it names.
3. Then send `end` (without `source`, or with `source` `host_references`) to each gateway that reaches the workspace for that principal, or end that gateway.
Reversed: `end` retires nothing, each later `retire` on that binding answers `denied`, and the references stand and still match for that principal. My inferred recovery is a new gateway bound for the same workspace and principal, the retires, then `end`.
(b) Contract 673-677 "sends each such `retire` ahead of an `end` ... behind either the binding takes no `retire`"; 535 "An `end` of `host_references` retires no reference"; 573-575 "sends `end` to each gateway that reaches it for that principal"; 1241 "defer the `retire` unless each such `refer` answers"; 1079-1081.
(c) sure on the order and its reason; fairly sure on the recovery.

Q6:
(a) After my own fetch passes for this reader, I show the record as it stands at revision 6. I send the provider a `refer` with the key, revision 6, a higher `order` and the current permitted fields. I send no Read, which answers `denied` for this source. If my fetch shows the record deleted or the reader's access ended, I show nothing and send a `retire` instead.
(b) Contract 671-674 "shows a reader no result ... before its own fetch ... has passed"; 672-673 "shows the record as it stands and hands it in again"; 668 "a Read of it answers `denied`"; 1232 "reread it through the host's own access ... instead of sending Read".
(c) sure.

Q7:
(a) I take the 30 out and show the 2 that passed as partial. I send a `retire` for each of the 30 (key and revision as the result named them) and wait for the answers. Then I send the same Find again, a bounded number of times, retiring again as needed, until one Find's results all pass or none is left. To a tool caller I forward only results that passed my fetch for that reader. I never forward `complete` for `host_references` beside taken-out results; I forward `complete` (with `stale`) only from a Find whose results all passed. For the report in between, no sentence found; I guess `partial` with gap `read_interrupted` and freshness `stale`.
(b) Contract 679-682 "asks the same Find again once the `retire`s are answered, a bounded number of times ... passes no `complete` of the source on beside results that it took out: what it shows is partial"; 679-680 "a dead reference can still match and take a place at `limit`"; 699-702; 733 (`gap` required with `partial`).
(c) sure on the steps; guess on the forwarded gap word.

Q8:
(a) The provider keeps the workspace, the principal, the key or a digest of it, and the order. It keeps nothing else of the reference: no revision and no fields. It keeps these for as long as the store stands.
(b) Contract 1640-1642 "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands".
(c) sure.

Q9:
(a) In every case I do not resend the same line, and the line took no effect. The named causes and my action for each:
1. No Bind yet on this gateway: Bind first.
2. Unknown handle (another gateway's, or the binding was ended by `end`): use the right gateway, or start a new one and bind.
3. The binding is version 1, or Bind's `operations` lacks `write`, or its `sources` lacks `host_references`, or the form is not `refer` or `retire`, or the `source` name is wrong: bind a new gateway with those listed, or fix the line.
4. The build lists no capability or no `write` for `host_references`, which is today's builds: stop, because no new Bind of that build helps.
5. I ended the source with `end`: start a new gateway if the access should stand.
6. The binding was made while memory was off or a configuration file was unreadable: fix that, end the gateway and bind a new one.
(b) Contract 149-154 "unknown handle, for a `write` before Bind and where step 4 fails ... takes no effect"; 125-129; 1012; 1086-1088 "A `write` under it answers `denied`"; 304-306; 1240 "or was made while memory was off, or the host has ended the source ... no new Bind of that build changes the answer"; 1932-1933; 1962.
(c) sure on the list; fairly sure that the memory-off cause applies to `host_references`.

Q10:
(a) It costs 20 Binds on 20 gateway processes and 20 `refer` lines, one per principal, each with its own `order` count. A gateway holds one binding, a binding names one principal, a `write` names no principal, and a reference is found only under the principal it was handed in for. At most 15 gateways can be bound at once on the default branch's build (16 connections, one kept free for `stop`), and 4 on the release 1 build; the integrations share those connections. So I work in batches, such as 15 then 5, and end each gateway after its `refer` answers `written`; ending retires nothing.
(b) Contract 441 "A gateway process holds one binding"; 1023-1024 "holds no field for a workspace, a principal"; 682-684 "under no other"; 1027; 1887-1888 "binds at most fifteen gateways at a time"; 1829-1832; 1984-1987.
(c) sure on 20 and 20; fairly sure on 15, because that number is stated for a build that does not serve `host_references`.

Q11:
(a) A field may not hold the first sentence of the body. A field holds no content of the record and no text made from it; a title and labels are allowed. The fields are 0 to 16 strings of at most 512 bytes together. A file path may be the key only if it holds no content of the record, no text made from it, and no name I would not leave in the store for as long as the store stands, since the key or its digest stays after a `retire`. A path with a user, customer or project name fails that, so I would use an opaque id.
(b) Contract 1642-1645 "A host hands in no field that holds content of the record or text made from it. A title and labels are metadata. A host chooses a key that holds no content ... and no name that it would not leave in the store"; 1018; 1168-1169.
(c) sure on the field; fairly sure on the path, since it depends on what the path holds.

Q12:
(a) The contract requires a count that does not fall back while the store stands, so losing it breaks a host rule. No sentence found for recovery. My guess: send the `refer` with an `order` certain to be above any earlier one, such as milliseconds since 1970, which fits the bound of 2^53-1, and keep the count durably from then on.
The possible answers: `written` if the order is above the last one known, if none is known, or if the line equals the standing one in every member. `changed` with the standing pair if the order is not above the last one. `missing` if the order is not above the last one and the key stands retired. Also `denied`, `unavailable` or `malformed_request`.
`changed` and `missing` change nothing and name no order, so I raise the order and send again, a bounded number of times.
(b) Contract 1027-1029 "A host takes it from a count that does not fall back while the store stands"; 1021 "`order` has the bounds of a revision"; 1076-1079 "Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired"; 1235-1236 "this send changed nothing".
(c) sure on the answers; guess on the recovery.

STOPS:
- Q1: No command or program is given that sends a `refer` line. README 1337 says no program takes one, while lib.rs 49 and README 1356-1357 say `ThroughProgram` carries every case of version 2 through a program that reads request lines. The documents do not say whether a `refer` line reaches my program that way, and give no command for it.
- Q1/Q9: The contract defines `host_references` in full (218-220, 1074-1082), and its only build statements say no build serves it (1932, 1962). I found no date, flag or build that will.
- Q2: No sentence on handing in again when a principal regains access after a `retire`. I inferred it from 1076-1077 and 1241 ("a `retire` alone does not bar a `refer` ... whose order is above the last one").
- Q2: No sentence that says outright that references need no new hand-in on a new gateway, Bind or host session. I inferred it from 675-676.
- Q2/Q12: No sentence on what to do about references if the store is lost or restored; 1178-1179 says only that a store restored from a backup is outside version 1.
- Q3/Q4: No sentence says whether a `refer` needs a fresh `write_id`; 1081 says only that it is "correlation alone" for this source.
- Q5: No sentence gives the recovery when `end` was sent before the retires. A new binding for the departed principal is my inference from 676-677 and 1240.
- Q5: No sentence says how the host learns the standing revision for a `retire` beyond its own list. I relied on `changed` naming the standing pair (1079-1080).
- Q7: 681-682 says to pass no `complete` and that what is shown "is partial". A `partial` report needs a `gap` word (733), and none of the three gap words is defined for results the host took out.
- Q7: No sentence says whether a tool caller's Find may name `host_references`, or whether the host must turn its results into its own records before forwarding. 47-50 bars only forwarding a tool caller's `write` of it.
- Q7: No bound is given for "a bounded number of times", and no rule for what to forward when that bound is reached with results still failing.
- Q9: 652-654 says the memory-off setting does not reach `host_records`. 1086-1088 and 1240 say every `write` under a memory-off binding is `denied`. No sentence says outright whether a Find or a `write` of `host_references` follows the first or the second; I took the second.
- Q10: No sentence on one `refer` serving several principals or a group principal, and no batch form. The 15-gateway figure (1887-1888) is for a build that serves no reference source.
- Q10: lib.rs 5-6 "a fifth gateway bound at once" is a limit of the suite's case files. I did not take it as a host limit.
- Q11: No sentence says whether a title that quotes the body counts as metadata or content; 1644-1645 says the provider "cannot tell a name from content".
- Q12: No sentence on recovering a lost `order` count. No answer names the last order the provider knows (`changed` names key and revision only, 1078), and no rule covers an `order` that reaches 2^53-1.
- Reading note: one `grep` over `lib.rs` printed a hit at line 162, outside the allowed 110 lines. I did not use it.
