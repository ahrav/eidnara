READER ANSWERS

Q1:
(a) The documents give none. No build answers a `refer` with `written`: the pinned release 1 build serves `memory` with Find and Read only, and the default branch gateway answers a `write` `denied` and serves no `reference` source. Only the suite's in-memory `ScriptedProvider::optional_operations().with_write()` serves it, inside the suite's own test, and no command for that test is printed. My guess is `cargo test -p portable-conformance` in a default-branch checkout, which runs case files and takes no line of mine.
(b) contract 1913-1914 "No `write` yet ... a `write` that passes shape and ranges answers `denied`"; contract 1950 "This build serves no `reference` source"; README 1329-1332 "lists no `write` yet, nor the source `host_references`"; lib.rs 44-47.
(c) fairly sure.

Q2:
(a) 1. At creation, and each time a further principal gains access, one `refer` on that principal's binding. 2. When a handed-in field changes at the same revision. 3. When the revision rises (my guess). 4. Again while an outcome is unknown, and ahead of a `retire`. 5. When access is granted again after a `retire`, with a higher `order`.
(b) 1: no sentence found; inferred from contract 218-219 "hands in by a `write` of the form `refer`" and 673-674 "found under the principal it was handed in for". 2: implied only, 1017-1018 "rises with each new hand-in, also where the revision stays". 3: no sentence found. 4: 1231 "send each `refer` of its key whose outcome is unknown again". 5: 1066-1067 "its `order` is above the last one there" and 1231 "a `retire` alone does not bar a `refer`".
(c) sure for 4 and 5; guess for 1, 2 and 3.

Q3:
(a) A `write` on source `host_references` with `refer`: the same `key`, the same `revision`, the new `fields`, and `order` one above my last order for this key, workspace and principal (any higher value works). I send one such line on each principal's binding and expect `written`. The same `order` with changed fields would answer `changed`.
(b) contract 1017-1018 "rises with each new hand-in, also where the revision stays"; 1066-1068 "its `order` is above the last one there ... Any other `refer` answers `changed`". No sentence says that a changed field calls for a new `refer`, or that the new fields replace the old ones; I inferred both.
(c) fairly sure.

Q4:
(a) Guess: a `refer` with the same key, the new revision, the unchanged fields and `order` plus 1, so the pair standing at the provider equals my record and a later `retire` names the standing revision. Sending nothing also seems allowed, since my host rereads every result through its own access.
(b) no sentence found. Nearest: contract 717 "carries the key and the revision as handed in"; 1069-1070 a `retire` "at another revision of that key ... answers `changed`"; 1222 "reread it through the host's own access".
(c) guess.

Q5:
(a) All on that principal's own binding (same store, workspace identity and principal; Bind listed `write`, `end` and `host_references`). 1. Resend each `refer` of that principal whose outcome is unknown until it answers `written`, `changed` or `missing`. 2. Send one `retire` (key, standing revision) for each key handed in for that principal, until `written`; on `changed`, retire the pair it names. 3. Then send `end` without `source` on each gateway bound for that principal, or end those gateways. Reversed: the `end` retires nothing, each later `retire` answers `denied`, and the pointers with their fields stay in the store. I must then start a new gateway, bind the same workspace and principal, and retire there.
(b) contract 669-670 "retires the reference when ... the principal's access ends"; 535 "An `end` of `host_references` retires no reference"; 537-538 "each later request ... answers `denied`"; 576-577 "sends `end` to each gateway"; 1231 "defer the `retire` unless each such `refer` answers". No single sentence gives the order retire, then end.
(c) fairly sure.

Q6:
(a) I fetch the record through my own access check for this reader. If it passes, I show the current record at revision 6; if the record is gone or access has ended, I show nothing and send `retire`. I send no Read, which would answer `denied`. Guess: I also send a `refer` at revision 6 with `order` plus 1 and the current permitted fields.
(b) contract 668-670 "shows a reader no result ... before its own fetch of the record has passed for that reader"; 1222 "reread it through the host's own access for this reader instead of sending Read". For a revision that differs: no sentence found for `host_references`; 665-666 "compares that record's revision with the result's" speaks of `host_records`.
(c) sure about the fetch and no Read; guess about showing revision 6 and the new `refer`.

Q7:
(a) I show the 2 that passed the fetch. I send a `retire` for each of the 30 dead pairs on this reader's binding, wait for `written` (or `missing`), then send the same Find again and fetch-check its results, repeating a bounded number of times. 32 results at limit 32 under `complete` do not say that nothing else matched. For a tool caller I forward only results that passed my fetch, from the Find sent after the retires. I would not forward `complete` beside 2 results, which reads as "no other record matched"; guess: I report coverage as partial.
(b) contract 669-673 "also where its fetch shows either, before it asks again ... a dead reference can still match and take a place at `limit`"; 691-692 "says nothing of the host's records"; 1215 "fewer results in the whole answer than the limit means no other record of the source matched". What to forward about coverage: no sentence found.
(c) sure for the reader; guess for the tool caller.

Q8:
(a) The workspace, the principal, the key or a digest of it, and the order. It keeps nothing else of the pointer: no revision and no fields. It keeps these for as long as the store stands.
(b) contract 1630-1632 "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands".
(c) sure.

Q9:
(a) I resend in no case. 1. Unknown handle (never issued, from another gateway process, or behind an `end` of the binding), or 2. a `write` before Bind: I bind first, or use the handle this gateway issued. 3. Step 4 fails (binding of version 1; Bind's `operations` lacks `write`; Bind's `sources` lacks `host_references` or an `end` ended it; the build's capability for the source lists no `write`, as in today's default branch build; the form is not `refer` or `retire`; another source name): I read Bind's answer, then bind a new gateway with version 2, `write` and `host_references`. Where the capability is absent I stop, since no Bind helps (my inference). 4. The binding was made while memory was off or a configuration file could not be read whole: I turn memory on or repair the file, then bind a new gateway.
(b) contract 124-129; 149-154 "unknown handle, for a `write` before Bind and where step 4 fails"; 537-538; 1076-1080 "A `write` under it answers `denied`"; 1230 "Do not resend ... bind a new gateway if the binding should allow the request"; 1295-1297; 1913-1914.
(c) fairly sure.

Q10:
(a) 20 Binds in 20 gateway processes (one binding and one principal each) and 20 `refer` lines, each with that principal's own `order`. It costs fewer Binds where gateways for those principals already stand. At most 15 gateways are bound at a time on the default branch build (16 connections, one kept free for `stop`, shared with the integrations), and 4 on the pinned release 1 build, which serves version 1 alone. So I bind in batches and end gateways between them. The suite refuses a case with a fifth gateway bound at once.
(b) contract 673-674 "under the principal it was handed in for ... and under no other"; 441 "A gateway process holds one binding"; 34-36 "no member of it names a workspace, a principal"; 1875-1876 "binds at most fifteen gateways at a time, in place of four"; 1817-1820; lib.rs 5-6.
(c) fairly sure.

Q11:
(a) The first sentence of the body: no. The provider keeps each field as sent and cannot check it, so my host must enforce this. A file path as key: nothing forbids it if it is 1 to 512 bytes. I would use an opaque id instead, for two reasons of my own: the key or a digest of it stays in the store after a `retire` for as long as the store stands, and the key must stay the same when a file is renamed.
(b) contract 1632-1633 "A host hands in no field that holds content of the record or text made from it. The provider keeps a field as it was sent and cannot tell a name from content"; 1158-1159 "A key is an opaque string of 1 to 512 bytes"; 1630-1632. On a path as key: no sentence found.
(c) sure for the field; fairly sure for the key.

Q12:
(a) The contract expects the count never to fall back, so I keep it in durable storage. No request reads the last order back: a Read is `denied`, and `changed` names the pair only. Guess at recovery: I send an `order` that is certainly above every earlier one, for example the current time in milliseconds, which is below 2^53, and expect `written`. On `changed` (a pair stands and my order was not above it) or `missing` (the key stands retired) nothing changed, so I raise the order and send again a bounded number of times. An equal order with every member equal to what stands also answers `written`.
(b) contract 1018-1019 "takes it from a count that does not fall back while the store stands"; 1066-1069 "Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired"; 1011 "`order` has the bounds of a revision"; 1225-1226 "this send changed nothing". Recovery: no sentence found.
(c) fairly sure about the possible answers; guess about the recovery.

STOPS:
- A runnable build for `refer`: contract 1913-1914 and 1950 and README 1329-1332 say the default branch gateway lists no `write` and no `host_references`; no command is given for the scripted provider that serves them (README 1328-1330, lib.rs 44).
- When the first `refer` is due (at creation, or when a principal gains access): no sentence.
- Whether a changed field needs a new `refer`, and whether a later `refer` replaces the earlier fields: only implied by contract 1017-1018 and 1066-1068.
- Whether a revision rise with unchanged fields needs a new `refer`: no sentence.
- A result whose revision differs from my record's: the compare sentence (contract 665-666) is written for `host_records`; for `host_references` I found only "reread" (1222).
- The sequence for ending a principal's access: contract 576-577 says "sends `end`" and names no `retire`; 669-670 says retire; 535 says `end` retires none. No sentence orders them, and there is no bulk retire for one principal.
- Contract 597-603 "drops every key, revision and text it holds under the affected source" at an `end` pulls against keeping my own list of handed-in keys, revisions and orders, which I need for later `retire`s and for `order`.
- What a host forwards to a tool caller about coverage after its own fetch dropped results: no sentence. `complete` beside fewer results than the limit reads as "no other matched" (contract 1215), and no `gap` word names a host's drop.
- Whether a tool caller's forwarded Find may name `host_references`: contract 47-50 bars only its `write`, and 668-669 speaks of "a reader".
- "before it asks again" (contract 670): no sentence says whether the host must ask again, or how often.
- Recovery of a lost `order`: no request returns the last order; contract 1018-1019 only says the count does not fall back. No sentence covers a jump that comes close to 2^53-1.
- Which record data is "metadata the host permits" (contract 1627-1628) and which is "content of the record or text made from it" (1632): a title is placed on neither side.
- A file path as key: no sentence.
- Gateways bound at once: 15 (contract 1875-1876, default branch), 4 (1817-1820, release 1) and the suite's limit of four in a case (lib.rs 5-6) are three numbers for different things; the README sections I read give none.
- `denied` to a `refer`: the answer does not say which cause. That a new Bind changes nothing where the build lists no capability is stated only for `host_records` (contract 1230).
- Contract 1228 "for a `refer` the caller has nothing to do" stands beside 1085-1086 "does not settle whether the first send took effect" and 1205-1206 "need not mean that this send changed anything". I read them as consistent, but it took three places.
- `fields` of a `refer` hold 512 bytes together (contract 1008) against 4,096 for a candidate (641); no sentence says what to do when the permitted metadata is longer.
- Whether an operator's erase, a workspace delete or an archive reaches references: no sentence in the passages I read.
