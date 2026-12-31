RANGES READ:
1. 1064-1073, `### References` (under `## Write`), 10 lines. The only heading that names references, so I read it first.
2. 632-693, `### Records the host owns` (under `## Find`), 62 lines. The only other heading that says "host owns"; I expected the host's duties when a pointer comes back from a search.
3. 990-1020, `## Write` opening and `### Write's request`, 31 lines. `refer` is a form of `write`, so the request heading should give its members.
4. 1211-1267, `## The caller's action for each word`, 57 lines. Line 671 links here for what to resend and when to defer the `retire`.
5. 595-611, `### What the host holds under an ended source` (under `## End`), 17 lines. The heading names the host, and the `ended` row at line 1229 says to keep this rule.
6. 1074-1087, `### When memory is off, and the deadline` (under `## Write`), 14 lines. It sits next to References and should say when a `refer` is refused or left open.

Total: 191 of 230 lines, six ranges.

DUTIES FOUND:
1. Send the `write` on a binding of version 2 whose Bind listed `write` among its `operations` (993-994).
2. Send `request_id`, `handle`, `source`, `write_id` and `deadline_ms` (1 to 5,000), with exactly one form (1000-1008).
3. In `refer`, send `key`, `revision`, `order` and `fields`; `fields` is a list of 0 to 16 strings of at most 512 bytes together (1008). Each member is required (1010).
4. `key` and `revision` are the host's own pair, and `order` has the bounds of a revision (1010-1011).
5. Put no field for a workspace, principal, project, harness, writer, source kind or class in the `write`. A body with one, with two forms, with no form, or with an unlisted field is refused with `malformed_request` (1013-1015).
6. Make `order` the host's own count of its hand-ins of the key for that workspace identity and principal. It rises with each new hand-in, also where the revision stays (1017-1018).
7. Take `order` from a count that does not fall back while the store stands (1018-1019).
8. Show a reader no result of a `reference` source before the host's own fetch of the record has passed for that reader (668-669).
9. Retire the reference when the record is deleted or the principal's access ends, and also where the host's fetch shows either, before it asks again (669-670).
10. Where a `refer` of the key has an unknown outcome, follow the caller's action for `unavailable` on what to resend and when to defer the `retire` (670-672).
11. On `stale` for `host_references`: reread the record through the host's own access for this reader instead of sending Read (1222).
12. On `changed` for a `write` of `host_references`: the send changed nothing; compare the pair it names with the host's own record and decide again under the rules for references (1225).
13. On `missing` for a `write` of `host_references`: the send changed nothing; no reference stands under the key for this workspace identity and principal (1226). The row's general sentence says to drop the key stored for that source (1226).
14. On `written` for `host_references`: for a `refer` the caller has nothing to do; for a `retire` no reference stands under the key (1228).
15. On `unavailable` for a `write`: the outcome is unknown. Send it again a bounded number of times, each under a new request id with the same `write_id`, form, pair and content, and only on a binding of the same store, workspace identity and principal (1231).
16. Before resending a `retire` of `host_references`, decide whether a later hand-in of the same revision should also be retired (1231).
17. Ahead of a `retire` of `host_references`, send each `refer` of its key whose outcome is unknown again under the retry bound, with its pair, order and fields unchanged. Defer the `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal (1231).
18. On an unknown outcome for a `write`: read it as `unavailable` (1232).
19. On `denied` for a `write`: do not resend; no `reach` makes the write allowed (1230).
20. The bound on resends and any wait between attempts are the caller's own (1254-1256).
21. Said of every `write`, not of references by name: on `malformed_request`, fix the request (1238); `write_id_reused` and `record_protected` are not retryable (1244, 1245).
22. Said of every ended source, not of references by name: from the instant the host writes an `end`, it takes no result, key, revision or text of that handle and source from any answer (597-599).
23. Same scope: the host drops every key, revision and text it holds under the affected source or handle no later than the first of the answer to `end`, a `denied` for it, the end of the gateway's output, or the end of its own wait (600-602). If the wait expires without an answer, it ends the gateway (603).
24. Same scope: on `ended`, keep that rule and send no `reach` that names the source (1229).

Facts I read that bear on timing but are not worded as duties:
- A dead reference can still match and take a place at `limit` until the host retires it (672-673).
- A `refer` answers `written` where the provider knows no order for the key and principal, or its `order` is above the last one there (1066-1067).
- A `retire` sent again behind a later `refer` of the same revision takes effect again (1071-1072).
- A resend for `host_references` does not settle whether the first send took effect (1085-1086).
- A binding made while memory is off writes nothing, and a `write` under it answers `denied` (1076-1077).

NOT FOUND:
- (a) found at line 668 (the sentence runs 668-669).
- (b) found at line 669 (the sentence runs 669-670).
- (c) found at line 673 (the sentence runs 673-674).
- (d) not in what I read. Lines 1066-1071 speak of an order the provider "knows" and of a key that "stands retired", but no sentence I read says what the provider keeps.
- (e) found at line 1017 (the sentence runs 1017-1018; its bounds are at 1011, and how the provider judges it is at 1066-1067).

WHERE NEXT:
1. `### Write's answer` (1021): what a `refer` or `retire` answer carries, such as the "pair that stands" that line 1225 tells me to compare.
2. `## What the default branch's build serves` (1848): whether a build serves `host_references` at all, and my best guess for what the provider keeps of a reference and behind a `retire`.
3. `### Bind's answer` (354): how capabilities list a `reference` source and `write`, so the host knows when it may send `refer`.
4. `### Find's answer` (694): what a result of a reference source returns, so the host can do its own fetch.
5. `## The principal's limit` (1557): what the principal is, since references are found per principal and retired when its access ends.
6. `### What Find promises` (783): the rule "No term" and the coverage rule that lines 689-691 rely on.
7. `## What no answer reveals` (1503) and `## What is opaque or unspecified` (1456): a second guess for what the provider keeps.
8. `## Keys and revisions` (1155) and `### Read's request` (898): the bounds of a revision, which `order`, `key` and `revision` take.
9. `### A write sent again` (1039): to confirm that its `write_id` rules do not apply to references, as line 1071 suggests.
10. `## Client rules` (1268): any bound on resends that the `unavailable` row leaves to the caller.
