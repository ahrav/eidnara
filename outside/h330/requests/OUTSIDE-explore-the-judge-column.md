OUTSIDE explore: the table of what ends a row has no column for what admits it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

**The idea, which the system itself suggests.** The memory store already holds, for each of its 24 families of durable writes, what the rows hold and what ends them: `DurableWriteFamily::rows` in `crates/memory-store/src/row_ends.rs` matches every family by name, so a family added later does not compile without an answer. That table is the second half of the source's statement O3.1 (corrections, expiry and deletion reach the data), as a thing the compiler holds. The first half (what a source permits is decided before content is accepted) has no such place. The judge of each door stands where the door is, in seven places of the daemon and the gateway that this seat had to find with strace and markers: `capture_enabled` and the look at the user's file (`crates/daemon/src/memory_capture.rs:2245`, `:3004`), `kernel_request_behind_switch` (`crates/daemon/src/kernel_routes/mod.rs:740`), the facade's `memory_on` (`crates/daemon/src/lib.rs:14407`), the consents of source capture, the folding switch of a pass, the session's lineage, the gateway's marker file, and for five doors nothing. A second column in the same table, "what admits a row of this family", would hold that in one place, and a door with no judge would be a line that a reviewer reads instead of a thing that a seat measures.

**The measurement behind it.** The seat's final run (132 cells on `e35d9790b`, tables 1 to 3 of this seat) gives the column for the families that the doors reach:

| family | the judge in front of its write | from |
| --- | --- | --- |
| `MemoryCapture` | capture's consent (the route's switches and a look at the user's file), at the hand-in and again at the hand-back | run: 100 refused hand-ins, 0 write calls |
| the five Kernel families | the route's memory switch (a `cli` route passes it), and for source capture `source_capture.enabled` with memory on | run for the memory tool, the seeding mode, source capture and, behind the final run, the artifact ingest (12 cells) |
| `Tags`, `HistorySegments` | Eidnara's folding, as the daemon's own file has it | run: 0 write calls with folding off, also where the plugin's file says yes |
| `CacheState` | the session's lineage alone: the stored session-start message, with the project's documents in it, is written in all 20 Pi cells, memory and folding off among them | run |
| `Notes` | the session's lineage alone for a session's own note; **none** for `authority.seed`, which writes into the list of a session that its route does not hold | run |
| `WorkspaceProfileMemory`, `AuthoritySeedRows` | **none**: `state_sync` and `authority.seed`, which no plugin, command or gateway sends | run |
| `AuthorityRoutes`, `AuthorityControl` | **none**: `authority.prepare`, which one helper of the e2e package sends | run for the phase `begin` |
| `RedactionReceipts`, `FacadeMutationLedger` | they follow the row that was written | read, and the receipts' tables grew with the notes in every arm |
| the other eight families | not followed by this seat | |

**The prototype.** On `eid-outside/eid-1/outside-h330-system`, `crates/memory-store/src/row_admits.rs` (84 lines, and two lines in `lib.rs`): an enum `RowJudge` (`Memory`, `Capture`, `SourceCapture`, `Folding`, `Lineage`, `WithRow`, `Unjudged(call, sender)`, `NotFollowed`) and `DurableWriteFamily::admitted_by`, a `const fn` that matches all 24 families by name, 16 filled as above and 8 marked `NotFollowed`. It changes no behavior. `cargo check --locked -p memory-store`, `cargo clippy --locked -p memory-store -- -D warnings` and `cargo fmt -p memory-store -- --check` pass on this host, and the crate's library lane (`cargo nextest run --profile ci -p memory-store --lib --locked`) runs 386 tests, all passed, 1 skipped; no test holds the new table, and I ran no other gate, since it is a prototype on an outside branch.

What it shows as it stands: `Unjudged` occurs five times, under three call names (`authority.seed`, `state_sync`, `authority.prepare`), and each of the three is a door that the product does not send (findings `OUTSIDE-explore-doors-nobody-sends.md` and `OUTSIDE-explore-profile-line-with-no-writer.md`). The existing table agrees from its side: `row_ends.rs` gives `user_memories` one end, `Displaced("apply_authority_state_sync")`, and gives "a message with a frozen plan" neither the user's drop nor a clock (finding `OUTSIDE-explore-frozen-plan-outlives-the-drop.md`). The code knew both; no document and no status said it.

**What a ticket could make of it.** (1) Fill the eight families that I did not follow. (2) Hold the column by a test that needs no strace. The daemon's tests already have the means for one rule: `answer_and_changes` (`crates/daemon/src/lib.rs:41869`) reads what the store holds around one request and names what changed, and the tests of the session's lineage use it to hold that a refused request changes nothing. The same helper over each door of the column under each no (memory off, capture off, an unreadable file) would be this seat's check of the first byte as a test of the repository; where a finer grain is wanted, every durable write of the store already passes `PreparedWrite::new(family)`. (3) Fail the build on a new `Unjudged`, or require a sentence for each.

**What I did not establish.** That every writer of a family passes the judge I name: I followed the doors of table 1, and a family can have a writer that no door of mine reached (the background passes, the memory reviewer, the lineage copies). The entries for three of the five Kernel families, for `RedactionReceipts` and for `FacadeMutationLedger` are from the code and not from a marker. The column says where a judge stands and not whether it judges rightly.
