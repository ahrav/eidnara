# Reader 2

Files: C = `docs/portable-contract.md`, R = `README.md`, L = `crates/portable-conformance/src/lib.rs`, P = `crates/portable-conformance/src/provider.rs`, F = `crates/portable-conformance/fixtures-version-2/`.

## 1. Do the cases check what the store keeps of a reference?

No sentence says they do. The page says what the run holds of this source, and it is answers alone.

- L:36-37: "The run holds each result of that source to a pair that stands for its binding's workspace and principal, with no label and no provenance."
- P:144-145: "The run keeps each hand-in and each `retire` of it that is `written`, by the workspace identity, the principal and the key, and fails a later Find whose result is no pair that stands."
- No sentence found on a store that drops the revision and fields behind a `retire` or keeps no earlier hand-in. Searched the doc comments of L and P for `keeps`, `kept`, `retention`, `digest`, `drops`; each expectation in the ten `reference-*.json` is an answer.

Fairly sure.

## 2. May the store keep things of its own beside a standing reference?

The texts do not decide it. The list for a standing reference has no "nothing else"; only the list behind a `retire` is closed.

- C:1627-1632: "Of a `reference` source a provider keeps identifiers and the metadata the host permits, and no content, no length of content and no digest of content. Of a `reference` source a provider keeps, for each reference, the key, the revision, the order and the fields as the host handed them in, and the workspace and the principal they were handed in for. Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands."
- "the metadata the host permits" is defined nowhere (searched `metadata`, `permits`: one hit). No sentence names a hand-in's time, a sequence number or the host session for this source. Of `write_id`, C:1071-1072 says only: "For this source a `write_id` is correlation alone".

Unsure.

## 3. Which references does a bounded Find read first?

Contract: the provider's choice. Crate page: version 2's bounded cases require the latest write first. The file of this source's bounded case names no pair, so it requires no order.

- C:878-881: "Which records a provider reads before it reaches its bound is its own choice, and no answer says which it read; [...] The bound holds for a `reference` source as for `memory`, and counts the references that stand for the binding's principal in its workspace."
- P:86-87: "The contract leaves scan order to the provider. The release's bounded-scan cases require the latest write first, as version 2's bounded cases do, and a correction to count as a write"
- L:62-64 names two cases as expecting the latest write, and not this one.
- F/`reference-under-a-scan-bound.json`:13: bound 2, three standing references of one principal, each `order` 1; the Find expects `"count": 2` beside `partial`, `scan_bound` and `stale`. The two other bounded cases name records (`includes`, `excludes`); this one names none. P:87 does not except it, so the page and the file differ.

Fairly sure.

## 4. What happens to references under `delete-memory`?

No sentence found. The texts on a delete speak of memories and records; none names references.

- C:2096-2097: "A delete is an erase of every record of the workspace, the records that one principal alone reads among them"
- P:255-256: "An operator's delete of the memory of a workspace that is no existing project: an erase of each of its memories, those that a principal keeps for itself among them, and of no other workspace's."
- Searched C and R for `delete`, `delete-memory`, `Deleting one project`, `host_references`, `reference`, `refer`, `retire`, `handed in`; read C:2093-2133 and R:1778-1820. The one case with a `delete` step, `deleted-beside-a-workspace.json`, binds version 1 with `memory` alone.

Fairly sure that the texts do not say.

## 5. A `retire` of `host_references` on a binding made while memory is off

`denied`. The host does not resend; the text names a new gateway as the way to a binding that allows the write.

- C:1076-1079: "A binding made while memory is turned off, [...] writes nothing. A `write` under it answers `denied`, whatever key or `write_id` it names, that of a write that took effect among them, unless a check, the deadline rules or a lost daemon answers first."
- C:1230: "Do not resend; the binding does not allow the request. [...] For a `write`: the binding does not allow this write of this source, or was made while memory was off; no `reach` makes the write allowed." The same row: "bind a new gateway if the binding should allow the request".
- C:672-673: "Until the host retires it, a dead reference can still match and take a place at `limit`."
- No sentence says how the host retires the reference while memory stays off.

Sure of `denied`; fairly sure of the next step.

## 6. A Find of `host_references` with a term on that binding

No sentence found. For such a binding the texts name `memory` and `host_records`, and not `host_references`.

- C:266-269: "a Find of `memory` reports `complete` with no result and a Read answers `missing`, [...] the provider reads no record for such a binding"
- C:652-654: "The setting that turns memory off does not reach `host_records`"
- C:689, a general rule that names no such binding: "A `reference` source reports `stale` wherever a term was searched"
- Searched C for `turned off`, `memory is off`, `memory was off`, `reaches no memory`, `memory.enabled`; read Bind, Reach, Records the host owns, Write. No case file turns memory off.

Unsure.

## 7. A `refer` with one member more

`malformed_request`, beside the form and inside it. No published case sends such a `write`.

- C:1014-1015: "A body that holds one, two forms, no form, or any other field these sentences do not list, is refused with `malformed_request`."
- C:1364-1365: "A provider refuses a request field or word that the build does not define with `malformed_request`"
- Check, by `grep` over the 83 files: the 240 `write` steps stand one on a line. None holds `"extra"`, the member by which a case adds an undefined member (12 steps hold it: 1 bind, 6 find, 5 read), and none holds `"text"`. The 50 `refer` forms hold `key`, `revision`, `order` and `fields` alone. Two `write` steps expect `malformed_request`, both in `reference-fields-bound.json`, for the bounds of `fields`. So a provider that takes the line fails no case file.

Sure beside the form; fairly sure inside it, since no sentence names the inside of a form.

## 8. A reference past the scan bound

No request returns it, and none says that it lies there. A Read is denied; a `write` under its key answers what stands under that key.

- C:668: "No capability lists `read` for `host_references`, so a Read of it answers `denied`."
- C:1217: "A record that lies past the bound is returned by no such resend, as the section on what a build of release 1 serves states; a Read of its key is under no scan bound."
- C:879: "no answer says which it read"
- C:1067-1070, of a `refer`: "The one that stands, sent again equal in every member, answers `written`." Of a `retire`: "at another revision of that key it answers `changed` with the standing pair."
- No sentence says whether a `write` is under the scan bound, or that retiring other references brings one inside it.

Fairly sure.
