OUTSIDE use: a `refer` whose `order` is not above the one that stands is answered `changed` with the host's own pair, or `missing`; neither row says to raise the order, and no answer names the order, which the gateway holds

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5 (a restart leaves an explicit gap). Build and rig as in `OUTSIDE-use-late-retire`: the default branch at `309d646ecdf9702a415cdeee5d98edc3dca507e3`, a release build, `eidnara-host gateway`, source `host_references`, host x86_64, no model.

**What I saw (cell R6, `records/R6-host-restarts-and-its-count-falls-back.jsonl`).** A host hands in `docs/plan-7@7` at order 5 with the fields `["harbor plan","team north"]`: `written`. It restarts, and its count of hand-ins begins again at 1 (a count kept in memory, a second replica with a count of its own, a host's own data put back from a copy). Then:

1. A field no longer holds, so it hands the record in again at order 1 with `["harbor plan"]`. Answer: `{"request_id":"w-19","outcome":"changed","key":"docs/plan-7","revision":7}`. The pair named is the very pair that the host sent. The row `changed` (line 1316) says for `host_references`: "this send changed nothing; compare the pair it names with the host's own record and decide again under the rules for references". The comparison finds them equal. A Find for the withdrawn word `north` still names the record: `[{"source":"host_references","key":"docs/plan-7","revision":7}]`.
2. The record is deleted and retired (`written`), and made anew at revision 8. The host hands it in at order 2: `{"request_id":"w-22","outcome":"missing"}`. The row `missing` (line 1317) says: "this send changed nothing; no reference stands under the key for this workspace identity and principal", which is what the host knew when it sent the hand-in.
3. It tries order 3, 4 and 5: `missing` three times. Order 6: `written`. Four sends told it nothing of how far it was from the order that stands.

The cause can be read from the section "References" ("Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired") together with the first sentence of that section, by an engineer who sets the two beside each other. Neither row of "The caller's action for each word" says that the `order` is what to change, and the gateway's log line is `{"event":"answered","request_id":"w-22","outcome":"missing","form":"refer",…}`.

**Cell R7.** A hand-in at order 9007199254740991 (2^53-1) is `written`; the `retire` is `written`; the record made anew and handed in at that order is `{"outcome":"missing"}`, and at 2^53 it is `{"refusal":"malformed_request"}` with the log's `"fault":{"what":"out_of_range","member":"refer"}`. No `refer` of that key can be written again for that principal in that workspace. The contract gives the bound ("`order` has the bounds of a revision") and not this consequence.

**Where it stands.** The daemon answers the order that it holds in each of these cases: `crates/daemon/src/kernel_routes/reference.rs` line 218 (`Answer::Retired { order }`) and line 224 (`Answer::Stands { revision, order }`). The gateway reads it, `crates/portable-gateway/src/write.rs` line 247 (`let order = told["order"]…`), uses it to check the daemon's answer, and leaves it out of the contract's answer at lines 261 to 269.

**What I would change, smallest first.**

1. In the rows `changed` and `missing`, for a `refer`: "the `order` sent is not above the one that the provider knows for the key, of a hand-in that stands or, for `missing`, of one that was retired; the fields that stand are the earlier hand-in's; hand the record in at a higher `order`." And one sentence at `order`'s bound: a key handed in at 2^53-1 takes no later hand-in.
2. The answer `changed` or `missing` to a `refer` names `order`, the one that the provider knows. The contract's own rule makes it compatible ("Open answers. A client ignores answer fields and capabilities it does not know"); the gateway holds the number at that line. A host whose count fell back is then level in one send in place of R6's four. It touches the contract crate's answer, the scripted provider and the case files of `reference-order.json`, so it is the lead's to weigh; I built none of it.

**What these runs do not show.** One run each. The host's count falling back is the host's fault by the contract's sentence "A host takes it from a count that does not fall back while the store stands"; the finding is about what the answers then say, not about a fault of the build.
