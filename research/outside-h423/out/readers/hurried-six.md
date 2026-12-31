RANGES READ:
1. 1083-1092, under `### References` (in `## Write`). It is the only heading that names references, and it sits under the request I will send.
2. 633-710, under `### Records the host owns` (in `## Find`). It is the heading closest to "what the host does for its own records".
3. 1007-1039, under `## Write` and `### Write's request`. `refer` is a form of `write`, so I needed its fields.
4. 1230-1286, under `## The caller's action for each word`. Line 683 links here for what to resend and when to defer the `retire`.
5. 1620-1658, under `## Read-only`. Line 1029 links here for what a provider keeps of a reference.
6. 1093-1105, under `### When memory is off, and the deadline`. It follows References under Write, and its text fit the 13 lines I had left.

That is 230 lines in six ranges. No tool call was refused.

DUTIES FOUND:
1. Send the `write` on a binding of version 2 whose Bind listed `write` among its `operations` (line 1010).
2. Hand a record in for a principal whenever that principal comes to be able to read it: at the record's creation, at a grant, and at a grant behind a `retire` (line 669).
3. Hand it in again, at a higher `order`, when the record's revision changes, or when a field it handed in no longer holds or is no longer one the host permits. The later hand-in's fields replace the earlier ones (line 671).
4. A new Bind calls for no hand-in, because a reference outlives the gateway and the binding it was handed in on (line 673).
5. Show a reader no result of a `reference` source before the host's own fetch of the record has passed for that reader (line 674).
6. Where a result's revision is not the record's present one, show the record as it stands and hand it in again (line 675).
7. Retire the reference when the record is deleted or the principal's access ends, and also where the host's fetch shows either, before it asks again (line 676).
8. Send each such `retire` ahead of an `end` of the source or of the binding, and ahead of the gateway's end (line 677).
9. Where the host has to end the binding before every `retire` is answered, or has ended it, send the remaining `retire`s on a new gateway bound for that workspace and principal. Until then its own fetch keeps each such result from the reader (line 679).
10. The rule on what the host holds under an ended source does not reach the host's own list of the keys it handed in (line 681).
11. Where a `refer` of its key has an unknown outcome, follow the caller's action for `unavailable` on what to resend and when to defer the `retire` (line 682).
12. Where its fetch took a result out, ask the same Find again once the `retire`s are answered, a bounded number of times of its own choosing, until a Find's results all pass or none is left (line 685).
13. Where it forwards a Find's answer to a tool caller, forward the answer of such a Find alone. Where its bound runs out first, forward the results that passed, as the last such Find ranked them, with the source `partial`, the gap `read_interrupted` and the freshness `stale` (line 686).
14. Send a `refer` with all of `key`, `revision`, `order` and `fields`; `fields` is a list of 0 to 16 strings of at most 512 bytes together (lines 1025, 1027).
15. Use the host's own pair as `key` and `revision` (line 1027).
16. Put no content of the record, and no text made from it, in a field of a `refer` (line 1028; again at line 1651). A title and labels are metadata, also where they repeat words of the content (line 1651).
17. Put no field for a workspace, principal, project, harness, writer, source kind or class in a `write`; such a body is refused with `malformed_request` (line 1032).
18. Take `order` from a count that does not fall back while the store stands (line 1037).
19. Choose a key that holds no content of the record, no text made from it, and no name the host would not leave in the store (line 1652).
20. On `stale` for `host_references`, reread the record through the host's own access for this reader instead of sending Read (line 1241).
21. On `changed` for a `write` of `host_references`, the send changed nothing: compare the pair it names with the host's own record and decide again under the rules for references (line 1244).
22. On `missing` for a `write` of `host_references`, the send changed nothing: no reference stands under the key for this workspace identity and principal (line 1245).
23. On `written` for `host_references`, the caller has nothing to do for a `refer`; for a `retire`, no reference stands under the key (line 1247).
24. On `denied` for a `write`, do not resend. No `reach` makes the write allowed, and where Bind's answer lists no capability for `host_references`, no new Bind of that build changes the answer (line 1249).
25. On `unavailable` for a `write`, the outcome is unknown. Send it again a bounded number of times, each under a new request id with the same `write_id`, form and pair, and only on a binding of the same store, workspace identity and principal (line 1250).
26. Before resending a `retire`, decide whether a later hand-in of the same revision should also be retired (line 1250).
27. Ahead of a `retire`, send again each `refer` of its key whose outcome is unknown, with its pair, order and fields unchanged. Defer the `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal (line 1250).
28. Read an unknown outcome of a `write` as `unavailable` (line 1251).

NOT FOUND:
- (a) found at line 674 (the sentence runs to 675).
- (b) found at line 676 (runs to 677; the text says "the principal's access ends").
- (c) found at line 689 (runs to 691; it adds "in that workspace").
- (d) found at line 1648 for a standing reference: the key, revision, order and fields as handed in, plus the workspace and principal. Found at line 1649 behind a `retire`: the workspace, the principal, the key or a digest of it, and the order, for as long as the store stands. Line 1646 adds: no content, no length of content, no digest of content.
- (e) found at line 1036: the host's own count of its hand-ins of the key for that workspace identity and principal, rising with each new hand-in, also where the revision stays. Its bounds are those of a revision (line 1028).
- (f) found at line 1028: no field of a `refer` holds content of the record or text made from it. Repeated at line 1651.

WHERE NEXT:
1. `### What the host holds under an ended source` (596): lines 681 and 1248 name this rule, and I must send `retire`s ahead of an `end`.
2. `### Bind's answer` (355): how the capability for `host_references`, the `write` operation and the retention class appear, so I know when I may send `refer`.
3. `### Write's answer` (1040): the shape of the answer to a `refer` or `retire`, including the pair that `changed` returns.
4. `### A write sent again` (1058): how a resend is judged, since `write_id` is correlation alone for this source.
5. `### Find's request` (618) and `### Find's answer` (711): how a Find names `host_references` and what a reference result carries for my fetch.
6. `### What Find promises` (800): the "No term" rule and the coverage rule that lines 706-709 cite for a `reference` source.
7. `## End` (521): what an `end` does to the binding, since it takes no `retire` afterwards.
8. `## The principal's limit` (1576): what a principal is and what bounds a hand-in per principal.
9. `## What the default branch's build serves` (1870), then `## What a build of release 1 serves` (1659): whether a build serves `host_references` at all.
10. `## Client rules` (1287) and `## Keys and revisions` (1174): the resend bounds and the bounds of key and revision.
