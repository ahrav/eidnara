OUTSIDE explore: three kinds of residue that no pass of the product takes: evidence of ended memories, payloads of ended search rows, empty family directories

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h260 (explore, fields), build of the default branch at `6b2eedd55`, host x86_64. Branch `eid-outside/eid-1/outside-h260-fields`, directory `outside-h260/`. The counts come from my checker (`outside-h260/rootcheck/rootcheck.ts`, rules K13, S08, S11) over roots that the product's own roads made; `outside-h260/evidence/tables.txt` has them by root. None of the three is a break: no reader is given a wrong answer. Each grows with use and is ended by nothing short of an erase or a rebuild.

**1. Evidence that no live row names, and that never expires (K13).** A memory written through the `eidnara_memory` tool gets, from the consumer `claim-sources`, descriptors and one evidence row for each (class `canonical`, `retain_until` NULL), with the text as an object file. A correction or a retirement ends the memory and its descriptors. The evidence rows stay live, and their object files stay.

- `m1000` (1,000 memories, 100 corrected, 20 retired): 240 of 2,200 live never-expiring evidence rows are named by no live memory, event, descriptor, admission, edge, hold or citation; 7,596 bytes of object files stand behind such rows alone.
- `m50000` (50,000 memories, 5,000 corrected, 1,000 retired): 12,000 of 110,000 rows; 398,237 bytes.
- The 445 kill roots behind their next start (a load heavy in corrections): 415,593 of 815,112 rows; 11.8 MB; up to 3,111 rows in one root.
- An erase takes them: `erase-decision` (20 records erased) reads 218, `erase-project` (one workspace) 32 of 982.
- The scripted week (no correction, no retirement): 0.

Where: a retirement ends the decision alone (`crates/kernel/src/slice/write.rs:706-718`); the consumer's retirement ends descriptors (`crates/daemon/src/claim_sources.rs:229-236`), and the same file already computes the evidence ids beside them for the erase (`:215-227`); `crates/kernel/src/schema.rs:136`: "`canonical` rows carry no `retain_until` and never age out", and the two sweeps there cover `curator_capture` and `harness_capture`. The collector never sees these files, since their rows are live. What I would change: let the consumer's retirement end a descriptor's evidence where no live row names it, as the erase does. The text itself also stays in the ended `decisions` row, which is the store's design; the evidence row and its file are a second and third copy with no reader.

**2. Payloads of ended search rows (S08).** The search file keeps a row's text in `payloads`. For an ended row of class `messages` a later pass deletes the payload (`crates/retrieval/src/message_cleanup.rs:14-16`); for the other classes (`canonical_claims`, `promoted_memory`) nothing does until the family is rebuilt ("The occurrence row stays so the invalidation fact keeps its identity", `crates/retrieval/baseline.sql:64-66`).

- The 445 kill roots behind their next start: 3,000 payloads used by ended rows alone in 306 roots, 239,063 bytes: 929 of typed messages, 2,071 of the other classes.
- `search-rebuild-pre` (240 memories, 20 corrected, 20 retired, caught up): 40 payloads, 2,192 bytes, all of the other classes. Behind the launcher's `search rebuild`: 0.
- So the text of a retired or corrected memory stays findable in `search.sqlite` by a reader of the file until the next rebuild; the search itself does not serve it (its row is ended).

**3. Family directories with a lease file and nothing else (S11).** Each replacement of the search family (a rebuild, and in these runs most restarts) leaves the old family's directory with `search/<hex>.lease`, 20 bytes. `delete_sqlite_family` removes the database and its journals and keeps the lease on purpose: "The lease sidecar is not a member: it outlives the database as the floor for the next writer epoch" (`crates/storage/src/lib.rs:2597`). A family's name is the digest of its seed and is not used again, so that floor serves no later writer.

- The 445 kill roots behind their next start: 6,211 such directories in 442 roots, up to 21 in one root after about 50 starts. `search-rebuild`: 2 behind one rebuild. Seat h227's roots of 29 December: up to 14.
- What I would change: remove the retired family's directory in `remove_retiring_family` (`crates/daemon/src/search_replacement/selection/retirement.rs:353`) once the database is verified gone.

**Beside these, by design and counted only:** 36,505 object files of ended evidence (2.9 MB) stand in the 445 roots inside the collector's 14 days (`crates/kernel/src/cas/gc.rs:33`); the checker's K10 flags such a file only behind those 14 days, by the store's own newest commit, and flagged none. Not established: that the collector takes them at 14 days (no run moved a clock).

**Limits.** The kill load corrects and retires far more than a person would (about half of its memories); the shares above are the load's, the mechanism is the product's. The bytes are small at these sizes; the point is that the count has no ceiling and no owner.
