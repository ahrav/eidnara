RANGES READ:
1. 1083-1092, `### References` (under `## Write`). It is the only heading that names references, and it is short.
2. 633-710, `### Records the host owns` (under `## Find`). The heading names records the host owns, which is my case, so I expected the host's duties there.
3. 1007-1039, `## Write` opening and `### Write's request`. `refer` is a form of `write`, so its members should be in the request table, and range 1 used `order` without defining it.
4. 1620-1657, `## Read-only`. Line 1029 points to the paragraph on retention classes there for what a provider keeps of a reference.
5. 1230-1285, `## The caller's action for each word`. Line 683 links to it for a `refer` with an unknown outcome, and the heading promises the caller's action for each answer word.
6. 1093-1105, `### When memory is off, and the deadline` (under `## Write`). It fits whole in the 15 lines I had left and its heading covers when a `write` is refused or left unknown.

Total read: 228 lines in six ranges. No tool call was refused or stopped.

DUTIES FOUND:
1. Send the `write` on a binding of version 2 whose Bind listed `write` among its `operations` (1010-1011).
2. Give a `refer` all four members `key`, `revision`, `order` and `fields`; `fields` is a list of 0 to 16 strings of at most 512 bytes together (1025, 1027).
3. Use the host's own `key` and `revision` pair (1027-1028).
4. Put no content of the record, and no text made from it, in any field of a `refer` (1028-1029, again at 1651). A title and labels are metadata, also where they repeat words of the content (1651-1652).
5. Send no field for a workspace, a principal, a project, a harness, a writer, a source kind or a class in a `write` (1032-1033). Such a body is refused with `malformed_request` (1033-1034).
6. Set `order` to the host's own count of its hand-ins of the key for that workspace identity and principal, and raise it with each new hand-in, also where the revision stays (1036-1037).
7. Take `order` from a count that does not fall back while the store stands (1037-1038).
8. Choose a key that holds no content of the record, no text made from it and no name the host would not leave in the store (1652-1654).
9. Hand a record in for a principal whenever that principal comes to be able to read it: at the record's creation, at a grant, and at a grant behind a `retire` (669-671).
10. Hand it in again, at a higher `order`, when the record's revision changes, or when a field it handed in no longer holds or is no longer one the host permits (671-673).
11. A new Bind calls for no hand-in, because a reference outlives the gateway and the binding (673).
12. Show a reader no result of a `reference` source before the host's own fetch of the record has passed for that reader (674-675).
13. Where a result's revision is not the record's present one, show the record as it stands and hand it in again (675-676).
14. Retire the reference when the record is deleted or the principal's access ends, and also where the fetch shows either, before asking again (676-677).
15. Send each such `retire` ahead of an `end` of the source or of the binding and ahead of the gateway's end (677-679).
16. Where the binding has to be ended before every `retire` is answered, or has been ended, send the remaining `retire`s on a new gateway bound for that workspace and principal. Until then the host's own fetch keeps each such result from the reader (679-681).
17. The rule on what the host holds under an ended source does not reach the host's own list of the keys it handed in (681-682). I read no sentence that tells the host to keep that list.
18. Where a `refer` of a key has an unknown outcome, follow the caller's action for `unavailable` on what to resend and when to defer the `retire` (682-684).
19. Where the fetch took a result out, ask the same Find again once the `retire`s are answered, a bounded number of times of the host's choosing, until a Find's results all pass or none is left (685-686).
20. Where the host forwards a Find's answer to a tool caller, forward the answer of such a Find alone. Where its bound runs out first, forward the results that passed, as the last such Find ranked them, with the source `partial`, the gap `read_interrupted` and the freshness `stale` (686-689).
21. On `stale` for `host_references`, reread the record through the host's own access for this reader instead of sending Read (1241).
22. On `changed` for a `write` of `host_references`, compare the pair it names with the host's own record and decide again under the rules for references (1244).
23. On `written` for a `refer`, the caller has nothing to do (1247).
24. On `denied`, do not resend (1249). No `reach` makes the write allowed, and where Bind's answer lists no capability for `host_references`, no new Bind of that build changes the answer (1249).
25. On `unavailable` for a `write`, send it again a bounded number of times, each under a new request id with the same `write_id`, form, pair and content as applicable, and only on a binding of the same store, workspace identity and principal (1250). An unknown outcome for a `write` reads as `unavailable` (1251).
26. Before resending a `retire`, decide whether a later hand-in of the same revision should also be retired (1250).
27. Ahead of a `retire`, send again each `refer` of its key whose outcome is unknown, under the retry bound, with its pair, order and fields unchanged. Defer the `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal (1250).
28. On `malformed_request`, fix the request; the same line is refused again (1257).

NOT FOUND:
- (a) found at line 674 (sentence runs 674-675).
- (b) found at line 676 (sentence runs 676-677).
- (c) found at line 689 (sentence runs 689-691).
- (d) found at line 1648 for a standing reference (1648-1649, with 1646-1647) and at line 1649 for what stays behind a `retire` (1649-1651).
- (e) found at line 1036 (1036-1038); its bounds are at line 1028.
- (f) found at line 1028 (1028-1029), and again at line 1651.

WHERE NEXT:
1. `### What the host holds under an ended source` (596): lines 681 and 1248 both name this rule, and I have not read what it requires of me.
2. `### Write's answer` (1040): the shape of the answer to a `refer` or `retire`, including "the pair that stands" in `changed`.
3. `### A write sent again` (1058): the resend rules, to check them against `write_id` being correlation alone for this source.
4. `### Bind's answer` (355): how capabilities list `host_references`, `write` and the retention class, so I can tell whether a build serves it.
5. `### Find's request` (618) and `### Find's answer` (711): how a Find names `host_references` and what a result carries for my fetch.
6. `## The principal's limit` (1576): which principal a reference is handed in for and what bounds it.
7. `## Keys and revisions` (1174): "Read's bounds" for `key` and `revision`, which line 1027 relies on.
8. `## End` (521): what an `end` does, since each `retire` must go ahead of it.
9. `## What the default branch's build serves` (1870): whether a build serves `host_references` today.
10. `## Client rules` (1287): the retry bound that the `unavailable` row refers to.
