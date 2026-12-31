READER ANSWERS

Q1:
(a) None. The documents name no gateway build that answers a `refer` with `written`. The pinned build binds version 1 alone. The default branch's gateway binds version 2 but lists no `write` and no `host_references`, so a `refer` there answers `denied`.
The only thing said to serve it is the conformance crate's in-memory `ScriptedProvider::optional_operations().with_write()`, inside "the suite's own test". No command for that test is printed. My guess is `cargo test -p portable-conformance` on a default-branch checkout, which runs case files and not a line I type.
(b) Contract 1913-1914 "No `write` yet ... answers `denied`"; 1950 "This build serves no `reference` source"; README 1329-1334 "scripted provider ... `with_write()`", "lists no `write` yet, nor the source `host_references`", "binds version 1 alone"; lib.rs 44-47. A command: no sentence found.
(c) Fairly sure.

Q2:
(a) 1. First hand-in of a record for a principal who may read it (my guess: at creation). 2. A further principal gains access: one `refer` on that principal's binding. 3. A field I handed in changes. 4. The revision rises. 5. A `refer` answered `unavailable`: send it again unchanged, and always before a `retire` of that key. 6. A `refer` answered `changed`: decide again, possibly with a higher `order`. 7. Access returns after a `retire`: a `refer` with an `order` above the last.
(b) 1: 218-219 "hands in by a `write` of the form `refer`"; the moment: no sentence found. 2: 673-674 "found under the principal it was handed in for ... and under no other"; the moment: no sentence found. 3: only implied by 1017-1018 "rises with each new hand-in, also where the revision stays" and 820 "by the fields that its `refer` handed in". 4: no sentence found.
5: 1231 "send it again a bounded number of times ... same `write_id`" and "send each `refer` of its key whose outcome is unknown again". 6: 1225 "decide again under the rules for references". 7: 1231 "a `retire` alone does not bar a `refer` ... whose order is above the last one it knows".
(c) Fairly sure for 5 to 7; guess for 1 to 4.

Q3:
(a) A `write` of `host_references` with `refer`: the same key, the same revision, the new `fields`, and an `order` above the last one I sent for this key, workspace and principal (last + 1). I send one such line on the binding of each principal the reference was handed in for, and expect `written`. The same `order` with other fields answers `changed` and changes nothing.
(b) 1017-1018 "rises with each new hand-in, also where the revision stays"; 1066-1068 "its `order` is above the last one there ... Any other `refer` answers `changed`"; 820 "by the fields that its `refer` handed in". A sentence that orders a new `refer` when a field changes: no sentence found; inferred.
(c) Fairly sure.

Q4:
(a) No sentence tells me. My guess: send a `refer` with the key, the new revision, the same fields and the next `order`, on each principal's binding, so that results and a later `retire` name the current revision.
If I send nothing, the reference still matches by its fields, results carry the old revision, and my own fetch decides what the reader sees. A later `retire` must then name the old revision, or it answers `changed`.
(b) The duty: no sentence found. Related: 716-717 "the key and the revision as handed in"; 1069-1070 "at another revision of that key it answers `changed` with the standing pair"; 1017-1018 "also where the revision stays".
(c) Guess.

Q5:
(a) All on that principal's own binding, in each workspace (version 2, Bind listed `write` and `host_references`). First, resend unchanged every `refer` of that principal whose outcome is unknown, until it answers `written`, `changed` or `missing`. Second, one `retire` (key and standing revision) per key handed in for that principal, each until `written`; on `changed`, retire the pair it names. Third, `end` without `source` on each gateway bound for that principal, or end the gateway, and drop what I hold under the handle.
The other way round: the `end` retires nothing and every later `write` on that handle answers `denied`. The references stay in the store and can still match and take places at `limit` on any other or later binding of that principal. To retire them I must start a new gateway and bind for that principal again.
(b) 669-670 "retires the reference when ... the principal's access ends"; 535 "An `end` of `host_references` retires no reference"; 576-577 "sends `end` to each gateway that reaches it for that principal"; 537-538 "answers `denied`"; 1231 "defer the `retire` unless each such `refer` answers"; 672-673 "a dead reference can still match".
`retire` before `end`: no sentence found; inferred from 535 and 537-538.
(c) Fairly sure.

Q6:
(a) I show nothing from the result until my own fetch and access check pass for this reader. Then I show the record as it is now, at revision 6. I send no Read (the source has none) and no `retire` (the record lives and access stands).
For the revision gap no sentence says what to send. My guess: a `refer` with revision 6, the current fields and an `order` above the last, on this principal's binding.
(b) 668-669 "shows a reader no result ... before its own fetch of the record has passed"; 1222 "reread it through the host's own access ... instead of sending Read"; 716-717 "the key and the revision as handed in". The revision compare at 665-666 speaks of `host_records` and names no action. The mismatch: no sentence found.
(c) Sure about the fetch; guess about the `refer`.

Q7:
(a) I show the reader the 2 records that passed. I send a `retire` for each of the 30 dead references, after resending any of their `refer`s with unknown outcome. Then I send the Find again, because the dead ones took 30 places at `limit` and live matches may lie below the cut. I repeat a bounded number of times; the bound is my own.
To a tool caller I forward only results whose fetch passed for that reader. On coverage: no sentence found. My guess: I forward the repeated Find's surviving results and do not pass `complete` on as "nothing else matches"; I state coverage over my records as partial or unknown.
(b) 669-671 "and also where its fetch shows either, before it asks again"; 672-673 "can still match and take a place at `limit`"; 691-692 "`complete` ... says nothing of the host's records"; 689 "reports `stale` wherever a term was searched"; 832 "no member of a request continues an earlier Find"; 1215 "fewer results ... than the limit means no other record of the source matched".
(c) Fairly sure for the reader; guess for the tool caller's coverage.

Q8:
(a) The workspace, the principal, the key or a digest of it, and the order. Nothing else of the reference is kept: no revision and no fields. It is kept for as long as the store stands, and no request removes it. A later `retire` of that key answers `written` and changes nothing; a later `refer` needs an `order` above the kept one.
(b) 1630-1632 "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands"; 1070-1071; 1228 "for a `retire` no reference stands under the key".
(c) Sure.

Q9:
(a) Causes: 1. unknown handle: never issued, issued by another gateway process, or its binding ended by an `end`. 2. a `write` before Bind. 3. step 4 fails: the binding is version 1; Bind's `operations` lacks `write`; Bind's `sources` lacks `host_references` or an `end` ended that source; the build's capability for the source lists no `write` (today's default-branch build); the form is not `refer` or `retire`; the source is neither `memory` nor `host_references`. 4. the binding was made while memory was off or a configuration file could not be read whole. The answer does not say which.
Actions: I never resend the same line. For 2, bind this gateway first. For 1 and 3, start a new gateway and bind with 2 in `versions`, `write` in `operations` and `host_references` in `sources`; I send only where Bind's answer is version 2 and its capabilities list `write` for the source, and else I stop, since no binding on that build helps. For 4, have memory turned on or the file repaired, end the gateway and bind a new one.
(b) 149-154 "unknown handle ... before Bind ... step 4 fails"; 124-129; 537-538; 443 "valid in the gateway process that issued it"; 1002; 1076-1080 "A `write` under it answers `denied`"; 1230 "Do not resend ... bind a new gateway if the binding should allow the request"; 1295-1297; 1913-1914; 304-306.
(c) Fairly sure; that cause 4 holds for `host_references` is a guess.

Q10:
(a) 20 `refer` lines, one on a binding of each of the 20 principals, each with that principal's own `order`. That needs 20 bindings, so 20 Bind requests and 20 gateway processes, less any version 2 binding I already hold for a principal that lists `write` and `host_references`.
At the same time: at most 15 gateways on the default branch's build, with one connection kept free for `stop`, and fewer where integrations or tool-mode servers hold connections. The pinned build allows 4 and binds version 1 only. So I bind in batches and end gateways between them; a Bind over the bound answers `daemon_busy`, which is retryable.
(b) 441 "A gateway process holds one binding"; 195 "Bind names the workspace, the principal"; 673-674 "under the principal it was handed in for ... and under no other"; 35 "what it may do is the binding's"; 1017 "for that workspace identity and principal"; 1875-1876 "binds at most fifteen gateways at a time"; 1817-1820 "at most four".
(c) Fairly sure. The 15 is stated of a build that does not serve `host_references` yet.

Q11:
(a) The body's first sentence: no. A field holds no content of the record and no text made from it. The provider will not catch it, because it keeps a field as sent and cannot tell a name from content; the duty is mine. Fields are 0 to 16 strings of at most 512 bytes together.
The file path as key: allowed as far as the documents say. The key is my own opaque string of 1 to 512 bytes. I would still use an opaque id where the path itself tells content, because the key or its digest stays in the store after a `retire`.
(b) 1632 "A host hands in no field that holds content of the record or text made from it"; 1627-1628 "no content, no length of content and no digest of content"; 1632-1633 "cannot tell a name from content"; 1008; 1157-1158 "the keys ... of `host_references` are the host's own. A key is an opaque string of 1 to 512 bytes". Paths as keys: no sentence found.
(c) Sure for the field; fairly sure for the key.

Q12:
(a) The contract expects this not to happen: the count must not fall back while the store stands, so I keep it in durable storage. For a lost count no sentence gives a recovery. My guess: send an `order` certain to exceed every earlier one, such as the current time in milliseconds (inside 0 to 2^53-1), and persist it. I never jump to 2^53-1, since nothing is above it.
Answers: `written` where the `order` is above the provider's last, where it knows none, or where the line equals the standing one in every member. `changed` with the standing pair where the `order` is not above and a reference stands. `missing` where it is not above and the key stands retired. Also `unavailable` or `denied`.
`changed` and `missing` change nothing and name no order, so I raise the `order` and send again a bounded number of times.
(b) 1017-1019 "a count that does not fall back while the store stands"; 1066-1069 "its `order` is above the last one there ... Any other `refer` answers `changed` ... or `missing` if the key stands retired"; 1011 "`order` has the bounds of a revision"; 1225 and 1226 "this send changed nothing". Recovery: no sentence found.
(c) Sure on the answers; guess on the recovery.

STOPS:
- No gateway build serves `write` or `host_references` today (contract 1913-1914, 1950; README 1331-1332), and no command is printed for the scripted provider's test that does.
- No sentence names the moment of the first `refer` (creation, access granted); the contract only says the host "hands in" (218-219).
- No sentence orders a new `refer` when a handed-in field changes; it is implied by 820 and 1017-1018 only.
- No sentence says what the host sends when the revision rises with unchanged fields, or what it does when a result's revision differs from the record's. The compare at 665-666 is for `host_records` and names no action.
- No sentence gives the order between `retire` and `end` when a principal's access ends. 669-670 says retire, 576-577 says `end`, 535 says `end` retires nothing.
- 597-603 has the host drop every key and revision it holds under an ended source or handle, while a `retire` on a later binding needs the key and the standing revision. These pull in different directions for `host_references`, whose keys are the host's own.
- After an `end` sent first, retiring needs a new Bind for a principal whose access has ended. No sentence says whether that is intended.
- No request retires all references of a principal at once, and none lists the references that stand; Find is no listing (832). The host must keep its own list of keys and handed-in revisions for each principal.
- No sentence says what a host forwards to a tool caller about `complete` or `stale` after it dropped results that failed its fetch, or how often it "asks again" (669-671).
- No sentence says whether a host may forward a tool caller's Find that names `host_references`. 47-49 allows forwarding a Find; the tool mode serves `memory` alone.
- `order`: no recovery for a lost count, `changed` and `missing` name no order, and nothing covers an `order` that has reached 2^53-1.
- 1071-1072 calls a `write_id` "correlation alone" for this source, while 1231 has a resend keep the same `write_id`. It is unclear whether the same `write_id` matters for `host_references`.
- Memory off: 1076-1080 denies every `write` on such a binding and 652-654 exempts `host_records` from the setting. No sentence says whether the setting reaches a `write` or a Find of `host_references`.
- The limit of 15 gateways (1875-1876) is stated of a build that does not serve `host_references`. No sentence gives a limit for a build that does, or a way to hand one reference in for several principals on one line.
- The Deployment section says nothing of what an operator's erase, a workspace delete or an archive does to references or to what is kept behind a `retire`.
- No sentence says whether a key may be a path or other readable name. The key or its digest is kept after a `retire` for as long as the store stands (1630-1632), and no request removes it.
- Disclosure: two of my `grep -n` calls ran over the whole README and the whole lib.rs, so one matching line outside the permitted ranges was printed from each (README 2281, lib.rs 162). I used neither.
