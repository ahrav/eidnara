OUTSIDE explore: a store put back from a copy and written again stands at the same incarnation id and the same commit position, and a kept key and revision then answer `content` with another text; a digest chained over the commit log's transaction ids tells it apart

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h458 (explore, fields; statement O2.1). Build: `cargo build --locked -p daemon --bin eidnara-host` (debug profile, stripped) at the default branch's `d515c65a30`; program file sha256 `3bc0a138502bd7b8be7098d1a9690712d37bdbe6c3889d7d2326c2ca13971c7f`; host x86_64. One daemon on a data root of its own (`$S/k`), `XDG_CONFIG_HOME` and `HOME` of its own. Records written with the README's seeding statement into the unmapped workspace `ws-h`; read through `eidnara-host gateway` with one Bind (`versions [1,2]`, workspace `ws-h`, principal `alice`, host session `s-1`). The whole run, every line sent and answered, stands in `~/research/outside/runs.log` and on the branch `eid-outside/eid-1/outside-h458-fields`.

**The idea, from databases.** A replica never trusts a position alone. PostgreSQL names a position by system identifier, timeline and log position, and a restore starts a new timeline. MySQL compares sets of transaction ids (GTIDs) and calls a transaction that the other side lacks an errant one. Kafka keeps a leader epoch beside each offset since offsets alone let a truncated log pass for the same one. A version control system asks whether the commit I hold is an ancestor of yours. Seat h454 (finding `OUTSIDE-use-store-unnamed`) showed that nothing a host can read names the store and proposed that the bound line carry the store's incarnation id and the Kernel's commit sequence, "another id, or a lower position under the same id" being another store. I measured whether id and position suffice. They do not, and the Kernel store already holds what does.

**What the store holds.** `kernel_format_marker.database_incarnation_id` (one per store, immutable, copied with the file); `commit_log.commit_seq`; and `commit_log.transaction_id`, which `operation_identity` (`crates/kernel/src/envelope.rs:3450`) makes as the SHA-256 of producer, operation key and request digest. So a commit sent again as it was has the same id and a commit with other content has another. The daemon's own check of a store against its side record `acknowledged-commits` compares a position alone too (`crates/kernel/src/commit_record.rs:1-20`: "It compares a position, not pages").

**The prototype.** `crates/kernel/examples/store_position.rs` on my branch (read-only, no change to any schema; 183 lines when this was written, further commands since): `position <kernel.sqlite>` prints `store` (32 hex characters of a tagged SHA-256 of the incarnation id), `seq`, `tx` (the transaction id at the tip) and `chain`, where `chain_0` is a tagged SHA-256 of the incarnation id and `chain_i` is SHA-256 of `chain_(i-1)`, the commit's sequence number and its transaction id. `check <kernel.sqlite> <store> <seq> <tx> <chain>` holds a kept position against a store and prints three verdicts: `id_position` (h454's proposal), `id_position_tx` (the same and the transaction id at the kept position), `chain` (the chained digest at the kept position).

**State.** A: six memories `b1` to `b6` ("berth N takes ships of forty metres"); copy A is the README's copy (`host stop`, `cp -a $S/k/eidnara/context`, `host start`). B: behind copy A, `b1` and `b2` corrected to "ninety metres" (revision 2) and a seventh memory `b7`. The host then keeps seven pairs and the position:

```
host keeps: {"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","seq":13,"tx":"5173094eff3fdf3348ebeefb84559407df454956dc3e7668d591f35831becd4e","chain":"d30c2666c0511d7874fc2a794381e66cdc57ac98a4e5cc858c401af7ea4f5e3f"}
```

**R3: copy A put back (the README's way back: stop, move `context` away, put the copy in its place, start), then two other corrections and another seventh memory.** The seeding answers are the same three pairs as in state B (`mem_1c3c…` revision 2, `mem_d5ed…` revision 2, `mem_26f1…` revision 1). Then the host reads its seven pairs under the same Bind:

```
  e51881@2 kept "berth 1 takes ships of ninety metres" | content | "berth 1 takes ships of sixty metres" | CONTENT, ANOTHER TEXT
  d0a6b8@2 kept "berth 2 takes ships of ninety metres" | content | "berth 2 takes ships of sixty metres" | CONTENT, ANOTHER TEXT
  932b05@1 kept "berth 3 takes ships of forty metres" | content | "berth 3 takes ships of forty metres" | same
  1e5761@1 … 6ff1c7@1 … 39c87e@1 … | content | … | same
  26f120@1 kept "berth 7 takes ships of forty metres" | content | "berth 7 takes ships of thirty metres" | CONTENT, ANOTHER TEXT
  pairs: 4 as kept, 0 told (changed or missing), 3 answered content with another text
$ store_position check <kernel.sqlite> fdaac6ec79c5a4ee38f7b0d15ac660da 13 5173094e… d30c2666…
{"id_position":"continues","id_position_tx":"diverged","chain":"diverged"}
$ store_position position <kernel.sqlite>
{"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","seq":13,"tx":"f3de58e259328466457cfa5d9a05db8aa96c506eda33cee2a25d73bff0457b7f","chain":"d0c7d18fc6ec853a32a4fd243c479044af5a34c1be9366bb7a455b75e1dddaba"}
```

Same store id, same position 13, and 3 of 7 kept pairs answer `content`, the contract's word for "as you used it", with another text. Run twice, the same lines both times. Bind's answer (the handle aside), the gateway's line of the bound Bind (the two times aside) and `host status` are byte-equal between state B and R3: `cmp` exits 0 on 969 bytes, sha256 `bef4506ceb47c873…` both.

**R4: copy A put back, one other correction (`b1` to "sixty"), and the two later statements of state B sent again as they were.** The tip's transaction id is then the kept one:

```
  e51881@2 kept "berth 1 takes ships of ninety metres" | content | "berth 1 takes ships of sixty metres" | CONTENT, ANOTHER TEXT
  pairs: 6 as kept, 0 told (changed or missing), 1 answered content with another text
{"id_position":"continues","id_position_tx":"continues","chain":"diverged"}
{"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","seq":13,"tx":"5173094eff3fdf3348ebeefb84559407df454956dc3e7668d591f35831becd4e","chain":"f10a2fbe3ea5407b9ec6ef38afc07620e32b6d60fc0219a6aefbe53d46b9a92d"}
```

So the transaction id at the kept position does not suffice either: only the chain says `diverged`.

**R5: a second machine by the README's steps** ("To take the memory to another machine": a second data root with its own daemon, its `context` replaced by copy A), written there as in R3, then bound by the first machine's host: 3 of 7 pairs `content` with another text; `{"id_position":"continues","id_position_tx":"diverged","chain":"diverged"}`. The position that a host kept at copy A says `continues` under all three checks on both machines, before and behind the writes: taking the memory along is a continuation and raises no alarm.

**M-R3: a project that exists, and no statement sent again.** The workspace `alpha` mapped to a Git checkout (`"directory":"$S/p/alpha","existing_project":true`) on the same data root: two memories, the README's copy, a correction of the first ("twenty seconds"), and the host keeps `{"store":"fdaac6ec…","seq":23,"tx":"b5d8a72f…","chain":"3fbd1a20…"}`. Then the copy put back and one other correction ("thirty seconds"). Read at once (17:16:18): the kept pair answers `content` with "thirty seconds", and all three checks say `behind`, since the store stands at 22. Read again 32 seconds later (17:16:50), nothing sent in between:

```
  d69b8c@2 kept "the lighthouse lamp turns every twenty seconds" | content | "the lighthouse lamp turns every thirty seconds" | CONTENT, ANOTHER TEXT
  pairs: 1 as kept, 0 told (changed or missing), 1 answered content with another text
{"id_position":"continues","id_position_tx":"continues","chain":"diverged"}
{"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","seq":23,"tx":"b5d8a72f05928535978c388db0b9413461ade7a215a880d0c040e1bbbf5784e9","chain":"9258d9137320ae529dd5467e3f6c836ef46f2b250e3c2d710b03d04e7dc78205"}
22|72ab3c9fc671|plugin|4cbca8da04dd93c1659856e64369299bd2|portable_seed
23|b5d8a72f0592|eidnara-daemon/claim-sources|claim-retire:mem_d69b8cbc9f2e1c3cc|claim descriptor retirement
```

The daemon's own commit behind a correction (`claim-retire:<object id>`, an operation key that holds the object id and not the text) brought the put-back store to the kept position with the kept transaction id at its tip. Store id, position and tip transaction id are those the host kept; the text is another; only the chain differs. So R4's pattern needs no contrived resend: it is what one correction behind a put-back copy leaves.

**The other rows.** C1 a new gateway, C2 `host restart`, C3 an eighth memory, C4 a correction of a kept record in the same store (Read answers `changed`, the contract's own case), M-C1 a new gateway for the mapped Bind: all three checks `continues`, 0 pairs with another text under `content`. R2 copy A put back alone: 2 pairs `changed` to the earlier text, 1 `missing`, all three checks `behind`. R1 the root removed and made anew with the same names and other texts: 5 pairs `content` with another text, 2 `changed`, all three checks `other_store`.

**Counts.** Of 6 scenarios in which the store under the same Bind was not a continuation of the one the host knew (R1 to R5, M-R3), h454's check (id and position) caught 2 (R1, R2) and passed 4 (R3, R4, R5, M-R3) with 3, 1, 3 and 1 kept pairs answering `content` with another text; id, position and tip transaction id caught 4 and passed R4 and M-R3; the chain caught 6. Of 5 controls and 2 continuations by copy, no check raised an alarm.

**Why the pair repeats.** A revision is the place in the correction chain, and a corrected record keeps its key, so the next correction behind a put-back copy is revision 2 again whatever it says. Every writer of corrections counts so: the seeding function (`predecessor.revision + 1`, `crates/portable-gateway/src/seed.rs:331`), memory capture (`revision.checked_add(1)`, `crates/daemon/src/memory_capture.rs:7013` and `:8735`) and the memory tool (`nextSourceRevision`, the predecessors' highest revision plus 1, `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts:664`); Read serves that stored number (`row.object.source_revision`, `crates/portable-gateway/src/read.rs:181`). I ran the seeding function alone. The seeding mode adds that a `put` of a name gives the same key (R1, and `b7` in R3).

**For O2.1.** Against: in R1, R3, R4, R5 and M-R3 the same workspace, principal and session read other memory, 13 kept pairs in all answered `content` with another text, and nothing a host can read differs; M-R3 is the statement's second half, a project that exists and a Bind that maps it. The sentence "Within one store, a key and a revision of one source name one content" (`docs/portable-contract.md`, "Keys and revisions") is not contradicted, since "one store" is not defined; if the incarnation id is taken as the store, as h454's proposal does, R3 to R5 contradict it. For: with the chain kept beside its pairs a host can check at Bind that the project it binds has kept its identity and its memories, and the two documented acts that break it (the way back, a second machine) are told apart from the acts that do not.

**What I would change.** Where the bound line or Bind's answer comes to name the store (h454's finding), name it by three members, not two: the store's id, the commit position and the chained digest at that position; and let a host hand its kept position in, to be answered `continues`, `behind`, `diverged` or `other_store`. No table, column or index is needed: the chain is a function of `kernel_format_marker` and `commit_log` as they stand. Its cost is in the request `OUTSIDE-explore-position-cost`, the table of all rows in `OUTSIDE-explore-table-1`, and the idea built into the gateway's bound line and `workspace show`, with what a Bind pays, in `OUTSIDE-explore-position-prototype`.

**Limits.** One host, one build, seeding statements, no Pi or OpenCode session; R3, R4 and M-R3 twice with equal lines, the others once; in M-R3 the verdict of the two weaker checks depends on the moment of the Bind (before the daemon's own commit they say `behind`). The chain covers the Kernel store alone: what the Memory Store holds (captured messages, a session's rows) has no position here. A commit's transaction id covers producer, operation key and request digest, not the time or the writer epoch, so two histories that differ in those alone have one chain. A copy put back with no later write that differs is `behind` or `continues`, rightly: nothing a pair names differs then.
