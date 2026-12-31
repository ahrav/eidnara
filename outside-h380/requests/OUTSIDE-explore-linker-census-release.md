OUTSIDE explore: the census again on the release binary, by a second instrument

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h380 (explore, system), statement O3.1, host x86_64, default branch at `7230f25668`. `OUTSIDE-explore-linker-census.md` names as a limit "The release build inlines and was not read". This closes it for the parts that the findings rest on.

**The instrument.** A string that only unreachable code names is dropped from a binary with that code, also where the optimizer has inlined and merged functions and the symbol table no longer tells. So for each part one or two literals that its functions alone hold, and beside them literals of the ends that the table calls linked, each counted in `strings -a` of the binary. The script is `~/research/outside/linker-census/literals.sh` (37 lines, on the branch under `outside-h380/linker-census/`).

**The run.** The payload's own command, `cargo build --release --locked -p daemon --bin eidnara-host` (`scripts/build-host-payload.ts:570`), 1 min 49 s on this host; binary of 79,666,832 bytes, sha256 `2d082adf9ff979aba9dbc4dd9f701465fe0711d41779d39f792a98a011f71f55`. Then `sh literals.sh target/debug/eidnara-host target/release/eidnara-host`, word for word:

```
expected | literal | target/debug/eidnara-host | target/release/eidnara-host
absent | INSERT INTO artifact_purge_tombstones | 0 | 0
absent | INSERT INTO deletion_backfill_barriers | 0 | 0
absent | deletion_barrier_abandon | 0 | 0
absent | INSERT INTO outbox_publication | 0 | 0
absent | applicability.stale | 0 | 0
absent | applicability.historical | 0 | 0
absent | eidnara-daemon/git-reconcile | 0 | 0
absent | git inventory reconciliation | 0 | 0
absent | kernel-backup- | 0 | 0
absent | pin_kind='backup' | 0 | 0
present | INSERT INTO anchors | 1 | 1
present | source-session-retire | 2 | 1
present | source-document-retire | 1 | 1
present | repository document left the list | 1 | 1
present | tool re-run retirement | 1 | 1
present | source-citation-end | 1 | 1
present | INSERT INTO alignment_projection_state | 1 | 1
present | eidnara-kernel-restore-marker-v1 | 1 | 1
```

**What it shows.** The release binary holds none of the ten literals of `delete_artifact` and its barriers, of the applicability engine's states, of the git reconciler, of the outbox's publication mark and of a backup's start, and all eight of the shipped ends, the marker that the resume of a restore reads among them. The two instruments agree on the debug binary, and the second says the same of the binary that ships.

**Why the symbol table was the wrong tool there, seen.** `nm` of the release binary lists 55,083 functions where the debug binary has 330,519, and among them three whose names hold `GitReconciler`, two that hold `KernelStore::delete_artifact` and one `backup_inner`. Each of the first five is an instance of a generic function named after a closure of those parts, as `commit_prepared_with_writer` over a closure of `GitReconciler::retire`, whose address 41 names share, those of the verifier's and of source capture's own commits among them. The sixth is a closure of `backup_inner` of 54 bytes that drops an I/O error for the Kernel's own, the shape of many closures of the Kernel. The optimizer keeps one body for functions whose code is equal and, where the others are private, one name with it. The literals of those parts' own code are absent, so each name is of a shared body and no road into the part. The prototype's test reads the debug binary that cargo builds for tests, where no function is merged, and is not touched by this.

**One more thing the literals show.** The release binary does hold the statements that read the table `artifact_purge_tombstones` (`SELECT 1 FROM artifact_purge_tombstones WHERE artifact_digest=?1` and four more): every read of an artifact (`crates/kernel/src/cas/read.rs:42`, `:82`, `:169`), every ingest (`cas/ingest.rs:1873`), the collector (`cas/gc.rs:214`), a source hold (`source_hold.rs:1250`) and a review hold (`memory_reviewer_hold.rs:948`, `:1013`) asks whether the bytes were purged, of a table that no shipped code can write (`OUTSIDE-explore-kernel-tables.md`). It is the third place where the consumer's half of the deletion is shipped and the producer's is not.

**Limits.** Eighteen literals, chosen by hand from the source of each part; a part whose functions hold no literal of their own cannot be read this way, and the engine's 197 functions are vouched for by two of its seven state names. One release build, one host.
