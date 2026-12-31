RANGES READ:
1. 1064–1073 (10 lines), `### References` under `## Write`. It is the only heading that names references, and it sits under the request I will send.
2. 632–693 (62 lines), `### Records the host owns` under `## Find`. The heading is about records owned by the host, which is my case, so I expected the host's duties at search time there.
3. 990–1020 (31 lines), `## Write` and `### Write's request`. Range 1 used `order` and "pair" without defining them, and the request section is where the `refer` form would be defined.
4. 1211–1267 (57 lines), `## The caller's action for each word`. Lines 670–672 link to this section for what to resend and when to defer the `retire`.
5. 595–611 (17 lines), `### What the host holds under an ended source` under `## End`. The `ended` row at line 1229 tells the host to keep this rule. No sentence in it names references.
6. 1039–1087 (49 lines, 10 of them a second reading of 1064–1073), `### A write sent again`, `### References`, `### When memory is off, and the deadline`. With one range left, this was the only way to cover the two unread Write subsections on either side of References.

Total: 226 lines in six ranges. No tool call was refused.

DUTIES FOUND:
1. The host sends the `write` on a binding of version 2 whose Bind listed `write` among its `operations` (lines 992–994).
2. The host names the source `host_references` and sends exactly one form. For a hand-in that is `refer`, with all four members `key`, `revision`, `order` and `fields`; `fields` is 0 to 16 strings of at most 512 bytes together (lines 1002, 1008, 1010).
3. `key` and `revision` are the host's own pair (lines 1010–1011).
4. The `write` holds no field for a workspace, principal, project, harness, writer, source kind or class. A body with one, or with any unlisted field, is refused with `malformed_request` (lines 1013–1015).
5. `order` is the host's own count of its hand-ins of the key for that workspace identity and principal. It rises with each new hand-in, also where the revision stays (lines 1017–1018).
6. The host takes `order` from a count that does not fall back while the store stands (lines 1018–1019).
7. The host shows a reader no result of a `reference` source before its own fetch of the record has passed for that reader (lines 668–669).
8. The host retires the reference when the record is deleted or the principal's access ends, and also where its fetch shows either, before it asks again (lines 669–670).
9. On `stale` for `host_references`, the host rereads the record through its own access for this reader instead of sending Read (line 1222). A Read of `host_references` answers `denied` (line 668).
10. On `written` to a `refer`, the caller has nothing to do (line 1228).
11. On `changed` to a `write` of `host_references`, the host compares the pair it names with its own record and decides again under the rules for references (line 1225).
12. On `missing`, the row's general action is to drop the key stored for that source. For `host_references` it adds only that the send changed nothing and no reference stands under the key for this workspace identity and principal (line 1226).
13. On `denied` to a `write`, the host does not resend, and no `reach` makes the write allowed (line 1230).
14. On `unavailable` to a `write`, the host sends it again a bounded number of times. Each resend has a new request id and the same `write_id`, form, pair and content, and goes only on a binding of the same store, workspace identity and principal (line 1231). The bound and any wait are the caller's own (lines 1254–1256). An unknown outcome for a `write` is read as `unavailable` (line 1232).
15. Before resending a `retire` of `host_references`, the host decides whether a later hand-in of the same revision should also be retired (line 1231).
16. Ahead of a `retire` of `host_references`, the host sends again each `refer` of its key whose outcome is unknown, under the retry bound, with pair, order and fields unchanged. It defers the `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal (line 1231; lines 670–672 point here).
17. On `malformed_request`, the host fixes the request; the same line is refused again (line 1238).

NOT FOUND:
- (a) found at line 668 (the sentence runs to 669).
- (b) found at line 669 (runs to 670). The document says "the principal's access ends", not "a reader's".
- (c) found at line 673 (runs to 674).
- (d) not in what I read. The lines say only that a `retire` "takes out the reference" (1069), that a key can "stand retired" (1068–1071) and that the provider "knows" an order per key and principal (1066–1067).
- (e) found at line 1017 (runs to 1019). Line 1011 gives its bounds as those of a revision.

WHERE NEXT:
1. `### Write's answer` (1021): the one Write subsection I did not read; it should give the shape of the answer to a `refer` or `retire`, including the pair that `changed` names.
2. `## Keys and revisions` (1155): the rules for pairs and retired keys, and the likeliest place for what stays behind a `retire`.
3. `### Find's request` and `### Find's answer` (617, 694): how a Find names `host_references` and what a result carries, so I know what to fetch and compare.
4. `## The principal's limit` (1557): references are found per principal, so I need to know how the principal is fixed.
5. `## What no answer reveals` and `## What is opaque or unspecified` (1503, 1456): what the provider stores or discloses of the `fields` I hand in.
6. `### Bind's answer` (354): how Bind's capabilities tell me that a build serves `write` and `host_references`.
7. `## What the default branch's build serves` (1848): whether the build I run serves `host_references` at all.
8. `## Client rules` (1268): the bounds on resends and follows that the action table refers to.
