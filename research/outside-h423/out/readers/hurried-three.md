RANGES READ:
1. `1064,1073` (10 lines), "### References" under "## Write". It is the only heading that names references, and it sits under the request I will send.
2. `632,693` (62 lines), "### Records the host owns" under "## Find". The heading names the host's own records, so I expected the host's obligations for them there.
3. `996,1020` (25 lines), "### Write's request". I need the members of a `refer`, and line 1067 used `order` without defining it.
4. `1211,1267` (57 lines), "## The caller's action for each word". Line 671 links to it for what to resend and when to defer the `retire`.
5. `595,611` (17 lines), "### What the host holds under an ended source" under "## End". The `ended` row at line 1229 tells the caller to keep this rule, and the heading names a host duty.
6. `1021,1063` (43 lines), "### Write's answer" and "### A write sent again". I must parse the answer to a `refer`, and line 1231 tells me to resend a `refer` whose outcome is unknown.

Total read: 214 lines in six ranges.

DUTIES FOUND:
1. Send a `refer` with every member: `key`, `revision`, `order` and `fields`, where `fields` is a list of 0 to 16 strings of at most 512 bytes together (lines 1008, 1010).
2. Use the host's own pair as `key` and `revision` for `host_references` (lines 1010-1011).
3. Set `order` to the host's own count of its hand-ins of the key for that workspace identity and principal, and raise it with each new hand-in, also where the revision stays (lines 1017-1018).
4. Take `order` from a count that does not fall back while the store stands (lines 1018-1019).
5. Show a reader no result of a `reference` source before the host's own fetch of the record has passed for that reader (lines 668-669).
6. Retire the reference when the record is deleted or the principal's access ends, and also where the host's fetch shows either, before the host asks again (lines 669-670).
7. Where a `refer` of the key has an unknown outcome, follow the caller's action for `unavailable` on what to resend and when to defer the `retire` (lines 670-672).
8. On `stale` for `host_references`, reread the record through the host's own access for this reader instead of sending Read (line 1222).
9. On `changed` for a `write` of `host_references`, compare the pair it names with the host's own record and decide again under the rules for references (line 1225).
10. On `missing` for a `write` of `host_references`, the send changed nothing and no reference stands under the key for this workspace identity and principal; the row names no further act for references (line 1226).
11. On `written` for `host_references`, a `refer` needs nothing further, and after a `retire` no reference stands under the key (line 1228).
12. On `unavailable` for a `write`, send it again a bounded number of times, each under a new request id with the same `write_id`, form, pair and content, and only on a binding of the same store, workspace identity and principal (line 1231).
13. Before resending a `retire` of `host_references`, decide whether a later hand-in of the same revision should also be retired (line 1231).
14. Ahead of a `retire` of `host_references`, resend each `refer` of its key whose outcome is unknown, under the retry bound, with its pair, order and fields unchanged (line 1231).
15. Defer that `retire` unless each such `refer` answers `written`, `changed` or `missing` on a binding of the same store, workspace identity and principal (line 1231).
16. Read an unknown outcome of a `write` as `unavailable` (line 1232).
17. Choose the resend bound and any wait between attempts yourself (lines 1254-1256).
18. General `write` rule, not specific to references: on `denied`, do not resend, and no `reach` makes the write allowed (line 1230).
19. General `write` rule, not specific to references: send exactly one form and no field for a workspace, principal, project, harness, writer, source kind or class, or the body is refused with `malformed_request` (lines 1013-1015).
20. General `write` rule, not specific to references: on `malformed_request`, fix the request, because the same line is refused again (line 1238).
21. General rule for any ended source; its sentences do not name references: from the instant the host writes an `end`, take no result, key, revision or text of that handle and source from any answer (lines 597-600).
22. Same general rule: drop every key, revision and text held under the affected source or handle no later than the first of the answer to `end`, a `denied`, the end of the gateway's output, or the end of the host's own wait (lines 600-602).
23. Same general rule: end the gateway if the wait expires without an answer (line 603).

NOT FOUND:
- (a) found at line 668 (the sentence runs 668-669).
- (b) found at line 669 (the sentence runs 669-670).
- (c) found at line 673 (the sentence runs 673-674).
- (d) not in what I read. Lines 1066-1072 give how a `refer` and a `retire` are answered, but no sentence states what the provider keeps.
- (e) found at line 1017 (the sentence runs 1017-1018; its bounds are at line 1011).

WHERE NEXT:
1. "### When memory is off, and the deadline" (1074): the next subsection under Write, and it should say when a `refer` is refused or cut off by the deadline.
2. "## Keys and revisions" (1155): line 1010 gives `key`, `revision` and `order` "Read's bounds", and line 1231 cites a bound under this heading.
3. "### Read's request" (898): it should hold the actual bounds of `key` and `revision` that line 1010 points to.
4. "### Bind's answer" (354): line 668 speaks of capabilities, so this should show how my host learns that a build serves `host_references` for `write`.
5. "### Find's answer" (694) and "### What Find promises" (783): how a reference comes back as a result, and the "No term" rule that line 690 names.
6. "## What the default branch's build serves" (1848) and "## What a build of release 1 serves" (1637): whether the build I run serves `host_references` at all.
7. "## What no answer reveals" (1503) and "## What is opaque or unspecified" (1456): the likeliest places by heading for what the provider keeps of a reference and behind a `retire`.
8. "## Client rules" (1268): the client's retry rules and the `version` rule that line 1231 relies on.
9. "## The principal's limit" (1557): references are kept per principal, so a limit here may cap how many I can hand in.
