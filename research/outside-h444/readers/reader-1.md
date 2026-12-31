# Reader 1

Files: C = `docs/portable-contract.md`, R = `README.md`, L = `crates/portable-conformance/src/lib.rs`, P = `crates/portable-conformance/src/provider.rs`, F = `crates/portable-conformance/fixtures-version-2/`. Read: C whole, all doc comments of L and P, the README hits, the ten `reference-*.json` files.

## 1
No. The texts say the run checks answers (Find results, `write` outcomes). No sentence says a case checks what the store keeps.
- L:36-37: "The run holds each result of that source to a pair that stands for its binding's workspace and principal, with no label and no provenance."
- P:144-145: "The run keeps each hand-in and each `retire` of it that is `written`, by the workspace identity, the principal and the key, and fails a later Find whose result is no pair that stands."
Searched `keep`, `retention`, `digest`, `retire`, `nothing else` in L and P; read R:1272-1391.
fairly sure

## 2
Not decided for a reference that stands. The text lists what is kept and forbids content, its length and its digest. It says "nothing else" only behind a `retire`.
- C:1627-1632: "Of a `reference` source a provider keeps identifiers and the metadata the host permits, and no content, no length of content and no digest of content. Of a `reference` source a provider keeps, for each reference, the key, the revision, the order and the fields as the host handed them in, and the workspace and the principal they were handed in for. Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands."
- C:1071-1072: "For this source a `write_id` is correlation alone".
No sentence names a hand-in time, a sequence number, the host session or the `write_id` as kept or barred beside a standing reference. Anything kept there must go at the `retire`.
Searched `keeps`, `metadata`, `host_session`, `write_id`, `retention`.
unsure

## 3
The provider's choice by the contract. The crate's page and the README say the bounded cases require the latest write first. The bounded case of this source states a count and no pair, so the file requires no order.
- C:878-879: "Which records a provider reads before it reaches its bound is its own choice, and no answer says which it read".
- P:86-87: "The contract leaves scan order to the provider. The release's bounded-scan cases require the latest write first, as version 2's bounded cases do".
- L:62-64: "`coverage-of-each-source` and `shared-case-2-in-a-repository-under-a-scan-bound` expect the latest write of a source that the scan bound cuts". It does not name the reference case.
- R:1338: "the cases with a scan bound hold a provider to the latest write first".
- F/reference-under-a-scan-bound.json:13, bound 2 with three standing references: `"expect": {"count": 2, "sources": [{"source": "host_references", "outcome": "partial", "gap": "scan_bound", "freshness": "stale"}]}`. The two other bounded files state `includes` and `excludes`; this one does not.
P:87 reads wider than this file. No comment I may read defines `count`.
fairly sure

## 4
No sentence found. Each text states the delete of memories or records and names no reference.
- C:2096-2097: "A delete is an erase of every record of the workspace, the records that one principal alone reads among them".
- P:255-256: "An operator's delete of the memory of a workspace that is no existing project: an erase of each of its memories, those that a principal keeps for itself among them, and of no other workspace's."
The one case with a `delete` statement, F/deleted-beside-a-workspace.json, binds version 1 and `memory` alone.
Searched `delete`, `erase`, `reference`, `retire` in C, R, L, P, and `"delete"` in F. Read C Deployment and R:1778-1820.
sure that no sentence says it; unsure what happens

## 5
`denied`. The host does not resend; it binds a new gateway where the binding should allow the write.
- C:1076-1078: "A binding made while memory is turned off, [...] writes nothing. A `write` under it answers `denied`, whatever key or `write_id` it names".
- C:1230: "Do not resend; the binding does not allow the request. [...] bind a new gateway if the binding should allow the request." and "For a `write`: the binding does not allow this write of this source, or was made while memory was off; no `reach` makes the write allowed."
- C:282-283: "a binding made while memory was off reaches none until it ends, also after memory is turned on".
Limits: the sentence at 1076 names no source. C:1372-1373 says a `write` of `host_references` "answers `denied` where step 4 fails and else as the section on references gives", with no word on memory off. No sentence says how the host retires the reference while memory stays off. No case file turns memory off.
fairly sure

## 6
No sentence found for `host_references`.
- C:266-269 speaks of `memory`: "a Find of `memory` reports `complete` with no result and a Read answers `missing`", and "the provider reads no record for such a binding".
- C:652-654 names `host_records` alone: "The setting that turns memory off does not reach `host_records`".
- C:689: "A `reference` source reports `stale` wherever a term was searched".
None says whether the references are searched on such a binding, or which report follows.
Searched `turned off`, `memory is off`, `reaches no memory`, `enabled` in C and F. Read Bind, Records the host owns, What Find promises.
unsure

## 7
`malformed_request`. No published case sends a `write` with such a member.
- C:1014-1015: "A body that holds one, two forms, no form, or any other field these sentences do not list, is refused with `malformed_request`."
- C:102-103: "Every required field is present once, an optional field at most once, no other field appears".
- C:1364-1365: "A provider refuses a request field or word that the build does not define with `malformed_request`".
For a member inside the form, C:1008 lists `refer` as "`key`, `revision`, `order` and `fields`"; the sentence at 1014 speaks of the body.
Check: `grep '"extra"'` over the 83 files gives 12 hits in 4 files, each on a `find`, `read` or `bind` step. Of 240 `write` steps none holds `extra` or `"text"`. All 50 `refer` forms hold exactly `key`, `revision`, `order`, `fields`. Two `write` steps expect `malformed_request` (F/reference-fields-bound.json:7-8), both for the bound on `fields`.
sure of the contract's answer; fairly sure of the count

## 8
None returns it or says that it lies past the bound. A `write` that names its key answers from what stands under it.
- C:668: "No capability lists `read` for `host_references`, so a Read of it answers `denied`."
- C:1217: "A record that lies past the bound is returned by no such resend".
- C:1067-1070: "Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired. A `retire` of a standing pair takes out the reference and answers `written`; at another revision of that key it answers `changed` with the standing pair."
- C:880-881: "The bound holds for a `reference` source as for `memory`, and counts the references that stand for the binding's principal in its workspace."
So a host that holds the key learns the standing pair by a `write`, and retiring other references brings it under the bound.
fairly sure
