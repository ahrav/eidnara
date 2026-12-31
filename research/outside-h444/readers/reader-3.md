# Reader 3

Paths are relative to `$S/texts`. PC is `docs/portable-contract.md`. LIB and PROV are the documentation comments of `lib.rs` and `provider.rs` of `crates/portable-conformance/src`. Case files are those of `fixtures-version-2`.

## 1
No. No sentence says that the cases check what the store keeps of a reference. The sentences on what the run checks of this source speak of answers alone.
- PROV:144-145: "The run keeps each hand-in and each `retire` of it that is `written`, by the workspace identity, the principal and the key, and fails a later Find whose result is no pair that stands."
- LIB:36-37: "The run holds each result of that source to a pair that stands for its binding's workspace and principal, with no label and no provenance."

Searched `keeps`, `store`, `retire`, `no case`, `does not see` in LIB and PROV. The keeping rule (PC:1628-1632) names no case.
Fairly sure.

## 2
Not decided for a reference that stands. Behind a `retire`, no.
- PC:1628-1632: "Of a `reference` source a provider keeps, for each reference, the key, the revision, the order and the fields as the host handed them in, and the workspace and the principal they were handed in for. Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and nothing else of the reference, for as long as the store stands."
- PC:1628: such a source keeps "identifiers and the metadata the host permits".

"Nothing else" stands only in the sentence on a `retire`. No sentence names a time, a sequence number or the host session for this source, and none says what "the metadata the host permits" is. Of `write_id`, PC:1071-1072 says only: "For this source a `write_id` is correlation alone". Searched `metadata`, `permits`, `sequence`, `host_session`, `write_id`, `keeps`.
Unsure.

## 3
The contract: the provider's choice. The crate's page says that version 2's bounded cases require the latest write first. The bounded case of this source names no pair, so the file itself requires no order.
- PC:878-879: "Which records a provider reads before it reaches its bound is its own choice, and no answer says which it read".
- PROV:86-87: "The contract leaves scan order to the provider. The release's bounded-scan cases require the latest write first, as version 2's bounded cases do, and a correction to count as a write".
- LIB:62-64: "`coverage-of-each-source` and `shared-case-2-in-a-repository-under-a-scan-bound` expect the latest write of a source that the scan bound cuts, where the contract leaves the order of a scan to the provider."
- README:1338-1339 says the same of "the cases with a scan bound".

`reference-under-a-scan-bound.json:13` (bound 2, three standing references of one principal) expects `"count": 2` with `partial`, `scan_bound` and `stale`, and holds no `references` list. The two cases that LIB names pin records by `includes` and `excludes`. So PROV:87 and the README say more than this file asks, and LIB does not list it. How the runner reads `count` is outside the texts.
Fairly sure.

## 4
The texts do not say. No sentence found.
Nearest: PC:2096-2097 "A delete is an erase of every record of the workspace, the records that one principal alone reads among them"; PROV:255-256 says the same of "each of its memories". Neither names a reference.
Searched `reference`, `host_references`, `retire`, `pointer`, `delete`, `delete-memory`, `erase`; read PC Deployment, References, Read-only, and README:1778-1820. The one case with a `delete` (`deleted-beside-a-workspace.json`) binds version 1 and `memory` alone.
Sure that no sentence says it.

## 5
`denied`. The host does not resend; it binds a new gateway where the binding should allow the write. The texts name no other way to retire the reference meanwhile.
- PC:1077-1079: "A `write` under it answers `denied`, whatever key or `write_id` it names, that of a write that took effect among them, unless a check, the deadline rules or a lost daemon answers first." "It" is "A binding made while memory is turned off" (PC:1076).
- PC:1230 (row `denied`): "Do not resend; the binding does not allow the request." And: "bind a new gateway if the binding should allow the request". And: "For a `write`: the binding does not allow this write of this source, or was made while memory was off; no `reach` makes the write allowed."

The section names no source, and no sentence excepts `host_references`. No case file makes such a binding.
Fairly sure.

## 6
The texts do not say. No sentence found on a Find of `host_references` under such a binding.
Nearest: PC:266-267, of `memory`: "a Find of `memory` reports `complete` with no result"; PC:652-653, of `host_records`: "The setting that turns memory off does not reach `host_records`"; PC:689: "A `reference` source reports `stale` wherever a term was searched". None says whether a term is searched there.
Searched `turned off`, `memory is off`, `memory was off`, `reaches no memory`, `reaches none`; read PC Bind, Records the host owns, What Find promises. The store states in the case files are `restarted` and `unavailable` alone.
Sure that no sentence says it.

## 7
`malformed_request`, beside the form and inside it. No case file sends such a `write`, so a provider that takes the line fails no case on that account.
- PC:1013-1015: "A `write` holds no field for a workspace, a principal, a project, a harness, a writer, a source kind or a class. A body that holds one, two forms, no form, or any other field these sentences do not list, is refused with `malformed_request`."
- PC:102-103 (shape): "Every required field is present once, an optional field at most once, no other field appears".

How I checked: PROV:390-391 says a case adds undefined members to the request object; in the files that member is `extra`. `grep '"extra"'` over the 83 files gives 12 hits in 4 files, each on a `bind`, a `find` or a `read`. All 240 `write` steps stand one to a line; those lines hold no member `extra` or `text`, and each of the 50 `refer` forms holds `key`, `revision`, `order`, `fields` alone. Two `write`s expect `malformed_request`, both in `reference-fields-bound.json` (one byte over; a seventeenth field).
Sure of the files; fairly sure of a member inside the form, which rests on the shape step.

## 8
No Find and no Read. A `write` of its key tells the host what stands under the key. No answer tells that it lies past the bound.
- PC:1217: "A record that lies past the bound is returned by no such resend, as the section on what a build of release 1 serves states; a Read of its key is under no scan bound."
- PC:668: "No capability lists `read` for `host_references`, so a Read of it answers `denied`."
- PC:879: "no answer says which it read".
- PC:1068-1070: "Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired. A `retire` of a standing pair takes out the reference and answers `written`; at another revision of that key it answers `changed` with the standing pair."

The bound is of "one Find" (PC:874); no sentence says in so many words that a `write` is outside it. In `reference-under-a-scan-bound.json:14-15` the same Find reports `complete` once one of the three is retired.
Fairly sure.
