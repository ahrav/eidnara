OUTSIDE use: the wire names no confirmation of an applied history edit: six turns with no answer applied, five advances, each answer `committed: true`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h365 (use, ergonomics; O5.3). Build: `origin/main` at `f3f162da0e5cff24c507b4abe6bf6440f40de00e`, the daemon as the example `direct_host_fixture` (the daemon's own handler with the repository's scripted summarizer), x86_64 Linux, Bun 1.3.14, Node.js 24.24.0. The seat sat in the seat of an engineer who must write or change a consumer of `transform` and has `docs/host-wire-protocol.md` alone. The consumer (`packages/e2e-tests/outside-h365/consumer.ts` on `eid-outside/eid-1/outside-h365-ergonomics`, commit `21d832ed0`) was written from Sections 7.10.3 to 7.10.5; the transport is the repository's host client.

**The statement.** O5.3: an applied edit is confirmed before history advances.

**What the document gives a consumer for it.** I looked for the request by which a consumer says "I applied this output". The document holds three candidates, and a run shows that none is one.

1. Section 7.8 is the one place of the document that says "confirm" of an edit: `retrieval.prepare`, `retrieval.apply`, `retrieval.confirm`, with the sentence "A daemon receipt alone never yields a complete state: only a confirm carrying the applied identity does." On a route of a session that had folded, with bodies of the section's shape:

```
retrieval.prepare (context members, action replace, edit_bytes 100)  -> {"kind":"terminal","terminal":"disabled"}
retrieval.prepare (action append)                                    -> {"kind":"terminal","terminal":"disabled"}
retrieval.apply                                                      -> {"kind":"terminal","terminal":"disabled"}
retrieval.confirm (applied_identity = forwarded_identity)            -> {"kind":"terminal","terminal":"disabled"}
```

The section says "Until the daemon installs an approved receipt limit set ... every `retrieval.*` method answers `disabled`". Nothing installs one: `set_edit_receipt_limits` (`crates/daemon/src/edit_receipts.rs:901`) is called from `crates/daemon/tests/edit_receipts.rs`, `crates/daemon/tests/context_capabilities.rs` and `crates/daemon/src/memory_off_tests.rs` alone (`rg -n set_edit_receipt_limits crates packages`), and no package sends a `retrieval.prepare` (the three literals stand in the type of `packages/opencode-plugin/src/hooks/context/module-wire.ts:893` and nowhere else). So the 1,528 lines of `edit_receipts.rs` and the section's receipts serve no session of any build, and the document does not say so. `docs/DECISIONS.md`, `docs/ROADMAP.md` and the README do not name the receipts.

2. `transform.ack` and `transform.nack` are named once in the document's 5,350 lines (line 2849: "neither plugin sends `transform.ack` or `transform.nack` for its `note_deliveries`"), in no table and with no body. Section 7.10 opens "This section specifies the `transform` method family" and lists neither. Asked as a developer would guess it:

```
{"method":"transform.ack","session_id":S,"output_revision":"41f4-...-2"}   -> bad_request: transform delivery acknowledgement requires transform_pass_id
{"method":"transform.ack","session_id":S,"transform_pass_id":"41f4-...-2"} -> {"ok":true,"updated":0}
{"method":"transform.nack","session_id":S,"transform_pass_id":"41f4-...-2"} -> {"ok":true,"updated":0}
```

`grep -c transform_pass_id docs/host-wire-protocol.md` prints 0: the one member the daemon asks for stands in its refusal alone. The method acknowledges note deliveries (`handle_note_delivery_value`, `crates/daemon/src/lib.rs:15267`), and for a history edit it answers `ok` and changes nothing (`updated: 0`), also for an id that is no pass id.

3. `previous_output_revision`, "the revision of the consumer's retained, applied output, when it offers one" (7.10.3). In the 104 `ok` passes of the seat's records (profile `pi`) no recipe kept from `previous` and no answer echoed the member, a revision that the daemon never issued (`h365-never-issued-0001`) drew `status: ok` and the same recipe as the true one, and so did an older revision of the consumer's own and no revision at all (cases c05, c06, c07, s01). It is a hint for the recipe's keep source (`crates/daemon/src/lib.rs:12292`: "The retained output stays a keep source only for the revision the caller says it applied") and confirms nothing.

**The run that shows the advance (case c02).** One session of 201 messages that grows by two a turn; the consumer tells a count of 60,200 of 70,000 tokens; it sends `boundary: null` and the whole array each turn, publishes no answer, declares no boundary and names no applied output. Six turns:

| turn | sent `boundary` | sent `previous_output_revision` | answer `action` | `committed` | answer `boundary` | `row_version` | recipe |
|---|---|---|---|---|---|---|---|
| 1 | null | none | HARD | true | null | 1 | insert(2), keep(input,0,201) |
| 2 | null | none | HARD | true | {"mid":"m32","sequence":1} | 7 | insert(2), keep(input,32,171) |
| 3 | null | none | SOFT | true | {"mid":"m64","sequence":2} | 13 | insert(2), keep(input,64,141) |
| 4 | null | none | SOFT | true | {"mid":"m96","sequence":3} | 19 | insert(2), keep(input,96,111) |
| 5 | null | none | SOFT | true | {"mid":"m128","sequence":4} | 25 | insert(2), keep(input,128,81) |
| 6 | null | none | SOFT | true | {"mid":"m160","sequence":5} | 31 | insert(2), keep(input,160,51) |

Behind each turn, and ahead of the next request, `transform.boundary` (the rendered boundary and those below it) and the stored segments of `session.status`:

| behind turn | stored segments | newest stored | anchors of `transform.boundary` |
|---|---|---|---|
| 1 | 1 | m1#0..m32#0 | (none) |
| 2 | 2 | m33#0..m64#0 | m32/1 |
| 3 | 3 | m65#0..m96#0 | m64/2 m32/1 |
| 4 | 4 | m97#0..m128#0 | m96/3 m64/2 m32/1 |
| 5 | 5 | m129#0..m160#0 | m128/4 m96/3 m64/2 m32/1 |
| 6 | 6 | m161#0..m192#0 | m160/5 m128/4 m96/3 m64/2 m32/1 |

Count: 6 answers, 0 applied, 0 confirmations sent (the wire has none to send), 5 advances of the rendered boundary, 6 answers with `committed: true`. The second answer word for word, without its recipe's values and its summarizer diagnostics:

```
{"action":"HARD","base_revision":"h365-h365-c02-2-4c349c6b764a025a","boundary":{"mid":"m32","sequence":1},"boundary_id":"m32#0","committed":true,"decision":"HARD","materialize_reason":"coverage_fold","output_revision":"3f92-18f620cf82d78635-2","reconcile_pending":false,"row_version":7,"served_from":"transform","status":"ok","surface_state":"inactive","version":2}
```

The answer that carries the edit says `committed: true` of itself, before the consumer has read a byte of it. The same body sent twice (case c11: one `base_revision`, one window, `boundary: null`) drew two different outputs, the second with a boundary one segment on (`m64/2` behind `m32/1`): `base_revision`, "naming this attempt's input snapshot", makes no pass the same pass.

**Cases in which the statement was not met:** c02 turns 2 to 6 (five advances, none applied); c03 turn 2 (the answer lost, the rendered boundary at m32/1 all the same); c04 turns 2 to 5 (the consumer declared each boundary and its harness sent the raw array: the daemon's answers hold the actions, boundaries and recipes of c01); c11 (a second send of one body advanced the boundary again). In none of them did the next output lose a message: each recipe is built from the request's own window (`keep(input, ...)`), so the consumer that applies the next answer gets a whole request (in each of the 93 applied outputs of the records every host message of the window stood in the output or under a heading of the history block: `missing: 0`, and none stood in it twice). What the design gives up is the statement itself, and the record says so in two places that an engineer finds only by reading for it: Section 7.10.4, "Under a rendered segment no change is seen ... That begins with the response that rendered it, also where the response was lost on its way and no request held the segment", and `docs/DECISIONS.md` D78, "It is in use from the first answer of the daemon that holds it, also where that answer was lost on its way and no request had it."

**The member that says it.** `committed` stands in one row of the response table (7.10.5: "`boundary_id`, `reconcile_pending`, `version`, `row_version`, `surface_state`, `committed` | the session's state after the pass") and is defined nowhere in the document (`grep -n committed docs/host-wire-protocol.md`: of the transform's member the lines 4194, 4267, 4311 and 4312 speak, none a definition). Neither plugin reads it (`rg -n 'response\.committed|\.committed\b' packages/pi-plugin/src packages/opencode-plugin/src` finds no read of a transform response). A `boundary_unknown` and a `session_busy` answer carry `row_version: 0` and `version: 0` under the same names, which is not "the session's state" (the session stood at 13).

**To run it again.**

```
git fetch origin eid-outside/eid-1/outside-h365-ergonomics && git checkout FETCH_HEAD
export PATH=/opt/node/line-24/bin:$PATH
bun install --frozen-lockfile
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run build
cd packages/e2e-tests && H365_SCRATCH=$(mktemp -d "$TMPDIR/h365.XXXXXX") bun outside-h365/run.ts c02 c11 confirm
jq -c '.exchanges[] | {n, b: .sent.boundary, act: .answer.action, com: .answer.committed, bnd: .answer.boundary}' "$H365_SCRATCH"/out/cases/c02.json
```

The records of the seat's own runs stand on the branch under `outside/h365/out/cases/` (`c02.json`, `c03.json`, `c04.json`, `c11.json`, `confirm.json`).

**Limits.** The daemon is the fixture example and not the shipped `eidnara-host` with a payload; the summarizer is the fixture's scripted one; the profile is `pi` alone; each case ran three times with the same actions, boundaries, recipes and stored segments; the consumer's count of tokens was told the same at every turn, so the summarizer fired at every pass. What the shipped plugins do behind an unapplied answer is the matter of the seats h266 and h332 and was not run here.

**What I would change.** (a) One paragraph at the head of Section 7.10 that says in so many words how an edit is confirmed: that it is not, that a segment is in use from the daemon's first answer that holds it (D78), that every recipe is built from the request's window so an unapplied answer loses no message, and what `committed` means. Today an engineer has to assemble that from a sentence in 7.10.4, a decision record and a member with no definition. (b) Either say in Section 7.8 that no build installs a receipt limit set and that no client sends `retrieval.*`, or take the receipts out of the document and the tree; as it stands the document's only "confirm" is a protocol that answers `disabled` everywhere. (c) Specify `transform.ack`, `transform.nack`, `note_deliveries` and `transform_pass_id` in Section 7.10, or strike the one mention; and refuse a `transform_pass_id` that names no delivery of the session in place of `{"ok":true,"updated":0}`. (d) If the statement is to be met and not only described: let a pass name the revision it applied in a member the daemon checks (the retained `output_revision` is already compared at `lib.rs:12292`), hold a segment as "rendered" from the first pass that names the output which rendered it, and report on `session.status` the last revision issued beside the last one named as applied, so that an operator can see an unapplied edit.
