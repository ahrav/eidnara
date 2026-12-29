OUTSIDE explore: the first read: what a reference-only record has to be by the contract, the gateway and the store, and the nine sentences of the contract that already speak of it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the reading that the two tables rest on. Seat h291 (explore, fields), statement O3.2 ("a reference-only source leaves identifiers and permitted metadata alone in the store, and the host rechecks access and fetches the current revision when needed"). Read at the default branch's tip `64398ec5b`: `docs/portable-contract.md` (line numbers below are that file's), `crates/portable-gateway/src/lib.rs` and `find.rs`, `crates/portable-contract/src/answer.rs`, and the kernel store as table 1's scan shows it (`OUTSIDE-explore-table-roads.md`, road d).

**The sentences of the contract that already speak of it (nine).**

1. Line 365, Bind's capability: "`retention` | string | the source's retention class: `durable`, `reference` or `transient`; under version 2 alone, and left out by a build that names none".
2. Lines 215 to 217: "What a provider keeps of a source is the source's retention class. Under version 2 a capability can name it: `durable` for `memory`, whose records the daemon keeps, and `transient` for `host_records`, of which the provider keeps nothing."
3. Lines 384 to 386: "A retention class is the build's statement of what it keeps of a source. A host reads it in Bind's answer before it sends anything under the source; no request carries a class, and a request with a member that states one is refused with `malformed_request`."
4. Lines 1496 to 1500: "Of a `reference` source a provider keeps identifiers and the metadata the host permits, and no content, no length of content and no digest of content. [...] A retention class says what a provider keeps, and nothing of what a host or a harness keeps itself."
5. Lines 634 to 636, of `host_records`: "A candidate's key and revision are the host's own, and a result returns both as they were sent: the host rereads a selected record through its own access and compares that record's revision with the result's."
6. Lines 644 to 647: "A later build that keeps an index of a host's records treats the index as a disposable copy: after a restart it reconciles the copy for records that changed or were deleted, and it reports `stale` for a source while the copy is behind the source's records that are visible to the binding".
7. Lines 1262 to 1263, open answers: "In version 2 a client reads an absent `retention` member or an unknown retention word in a capability as `durable`".
8. Lines 1479 to 1480: "A host sends no `write` of content that the store may not keep."
9. Lines 1806 to 1807: "This build serves no `reference` source. For a candidate returned from `host_records`, Find returns the key and revision as sent, and the host rereads a selected record through its own access."

In code the word stands once: `Retention::Reference` in `crates/portable-contract/src/answer.rs`, "Identifiers and the metadata the host permits: no content, no length of content and no digest of content", which no build sends. So the class is defined (1 to 4), the host's part is said for the transient source (5, 9) and hinted for a kept index (6), and nothing says how a reference is handed in, whose it is, what its Find reports or how it ends.

**What a reference-only record has to be.**

| Question | Answer from what stands | Where |
| --- | --- | --- |
| Which identifier | the host's own key, 1 to 512 bytes, opaque to the provider, returned as sent; not a key of the store | a candidate's `key` (line 613), a result's `key` |
| Which revision | the host's own integer, 0 to 2^53-1, as the host last stated it | a candidate's `revision` |
| Which metadata are "permitted" | what the host hands in as fields: a candidate's `fields`, 0 to 16 strings of at most 4,096 bytes together, matched against the query and returned in no answer | lines 608 to 616; nothing defines "permitted" beyond "the host permits" |
| Whose it is | no sentence; by the candidates' rule ("of this request alone") the nearest is the binding's principal | h224's choice, kept |
| Who rechecks | the host, at each use: it "rereads a selected record through its own access and compares that record's revision with the result's"; the provider has no request to the host | lines 634 to 636 |
| What a Find answers | source, key and revision as held, no `provenance` ("the provider keeps nothing of a candidate and states nothing of it"); for a kept copy the report is `stale` "while the copy is behind", which the provider cannot know | lines 671 to 672, 644 to 647 |
| What a Read answers | nothing new: Read "answers the content of one record", a reference has none, and a Read of `host_records` answers `denied` | lines 843, 634 |
| How it is handed in and ends | no sentence: Find changes no record ("Read-only", line 1474), and `write` takes `memory` alone | lines 948, 1474 |

**What the store's schema makes of it.** Two homes. A row of the kernel store (table 1, road d) is a memory by construction: its text stands in `decisions.decision_payload` and whole in an artifact file named by the text's SHA-256, with that digest in `evidence_meta.artifact_digest` and `observations.observation_payload`; its key and revision are the store's (`mem_...`, 1); its lineage, the one free member that can carry the host's identifier, stands in `object_registry.source_id` and four other cells and is not searched (a Find for the identifier: 0 results); and every reader of `memory` is served it as content with the label `inferred`. A reference there would need the daemon to know a class for a row and to keep it out of every memory surface. The other home is a file of the gateway's own (the outside seat h224's index, which the prototype reuses): no schema of the daemon, 420 lines in all, and the daemon's backup, erase and memory switch do not reach it.

**Limits.** A reading, with line numbers of one commit; the owner's source text is not on this host, so O3.2 is read as the lead's bounds word it.
