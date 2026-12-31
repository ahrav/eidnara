RANGES READ:
1. `1083,1092` (10 lines), "### References" under "## Write". The only heading that names references, and it sits under the request I will send.
2. `633,710` (78 lines), "### Records the host owns" under "## Find". The only heading that names the host's own records, so I expected the host's duties there.
3. `1007,1039` (33 lines), "## Write" and "### Write's request". I needed the form of `refer` and its members before sending one.
4. `1230,1286` (57 lines), "## The caller's action for each word". Line 683 links here for a `refer` with an unknown outcome, and the heading promises what to do on each answer.
5. `1620,1658` (39 lines), "## Read-only". Lines 1029-1030 link here for what a provider keeps of a reference.
6. `1093,1105` (13 lines), "### When memory is off, and the deadline" under "## Write". It fit the last 13 lines and covers a `write` that gets no clear answer.

Total: 230 lines in six ranges. No tool call was refused.

DUTIES FOUND:
1. Send the `write` on a binding of version 2 whose Bind listed `write` among its `operations` (lines 1010-1011).
2. Give every member of the `refer` form: `key`, `revision`, `order` and `fields`, where `fields` is 0 to 16 strings of at most 512 bytes together (lines 1025, 1027).
3. Use the host's own pair as `key` and `revision` (lines 1027-1028).
4. Put no content of the record, and no text made from it, in any field of a `refer` (lines 1028-1029, again at 1651). A title and labels count as metadata (lines 1651-1652).
5. Put no field for a workspace, a principal, a project, a harness, a writer, a source kind or a class in the `write` (lines 1032-1033).
6. Set `order` to the host's own count of its hand-ins of the key for that workspace identity and principal, and raise it with each new hand-in, also where the revision stays (lines 1036-1037).
7. Take `order` from a count that does not fall back while the store stands (lines 1037-1038).
8. Hand a record in for a principal whenever that principal comes to be able to read it: at the record's creation, at a grant, and at a grant behind a `retire` (lines 669-671).
9. Hand it in again at a higher `order` when the record's revision changes, or when a field handed in no longer holds or is no longer one the host permits (lines 671-673).
10. Make no hand-in on account of a new Bind (line 673).
11. Show a reader no result of a `reference` source before the host's own fetch of the record has passed for that reader (lines 674-675).
12. Where a result's revision is not the record's present one, show the record as it stands and hand it in again (lines 675-676).
13. Retire the reference when the record is deleted or the principal's access ends, and also where the fetch shows either, before asking again (lines 676-677).
14. Send each such `retire` ahead of an `end` of the source or of the binding, and ahead of the gateway's end (lines 677-679).
15. Where the binding has to end, or has ended, before every `retire` is answered, send the remaining `retire`s on a new gateway bound for that workspace and principal; until then the host's own fetch keeps each such result from the reader (lines 679-681).
16. The rule on what the host holds under an ended source does not reach the host's own list of the keys it handed in (lines 681-682). The sentence states only this about the list.
17. Where a `refer` of the key has an unknown outcome, follow the caller's action for `unavailable` on what to resend and when to defer the `retire` (lines 682-684).
18. Where the fetch took a result out, ask the same Find again once the `retire`s are answered, a bounded number of times of the host's choosing, until a Find's results all pass or none is left (lines 685-686).
19. Where the host forwards a Find's answer to a tool caller, forward the answer of such a Find alone. Where the bound runs out first, forward the results that passed, as the last such Find ranked them, with the source `partial`, the gap `read_interrupted` and the freshness `stale` (lines 686-689).
20. On `stale` for `host_references`, reread the record through the host's own access for this reader instead of sending Read (line 1241).
21. On `changed` for a `write` of `host_references`, compare the pair it names with the host's own record and decide again under the rules for references (line 1244).
22. On `written` for a `refer`, do nothing more (line 1247).
23. On `denied` for a `write`, do not resend. No `reach` makes it allowed, and no new Bind of that build helps where Bind listed no capability for `host_references` (line 1249).
24. On `unavailable` for a `write`, send it again a bounded number of times, each under a new request id with the same `write_id`, form, pair and content, and only on a binding of the same store, workspace identity and principal (line 1250).
25. Before resending a `retire`, decide whether a later hand-in of the same revision should also be retired (line 1250).
26. Ahead of a `retire`, resend each `refer` of its key whose outcome is unknown, with pair, order and fields unchanged. Defer the `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal (line 1250).
27. Read an unknown outcome of a `write` as `unavailable` (line 1251).
28. Choose the bound and the wait for resends itself (lines 1273-1275).
29. Choose a key that holds no content of the record, no text made from it and no name the host would not leave in the store (lines 1652-1654).

NOT FOUND:
- (a) found at line 674 (sentence runs to 675).
- (b) found at line 676 (sentence runs to 677).
- (c) found at line 689 (sentence runs to 691).
- (d) found at line 1648 for what is kept of a reference (runs to 1649, with 1646-1647 before it), and at line 1649 for what stays behind a `retire` (runs to 1651).
- (e) found at line 1036 (runs to 1038); its bounds are at line 1028.
- (f) found at line 1028 (runs to 1029), and again at line 1651.

WHERE NEXT:
1. "### What the host holds under an ended source" (596): lines 681-682 and the `ended` row at 1248 cite this rule, and I have not read what it requires.
2. "### Write's answer" (1040): I need the shape of `written`, `changed` and `missing`, and of "the pair that stands", to act on them.
3. "### A write sent again" (1058): line 1090 says `write_id` is correlation alone for this source, so I would check what the general resend rule says.
4. "### Bind's answer" (355): how a build lists the capability for `host_references`, `write` among `operations`, and the retention class.
5. "## What the default branch's build serves" (1870): whether the build I will run serves `host_references` at all.
6. "### What Find promises" (800): the coverage rule and the rule "No term" that the `reference` source's reports cite at lines 706-709.
7. "### Find's answer" (711): the shape of a result whose key and revision my fetch compares.
8. "## Keys and revisions" (1174): the bounds on `key`, `revision` and `order` that line 1027 refers to as "Read's bounds".
9. "## The principal's limit" (1576): how the principal is set, since a reference is found under its principal alone.
10. "## End" (521): what `end` does, since each `retire` must go ahead of it.
