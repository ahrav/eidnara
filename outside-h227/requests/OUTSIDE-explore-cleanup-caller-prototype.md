OUTSIDE explore: the message-index cleanup given its caller takes the deleted capture's row in 10 s; the file's bytes and the seed wait for a rebuild (tip against prototype)

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype and the measured comparison behind `OUTSIDE-explore-family-keeps-payload`.

## What I have

Seat h227 (explore, system), host x86_64. The finding: behind a session's delete the selected search family keeps the deleted capture's whole text in a live row of `payloads`, and the slice that takes it, `MessageCleanup::run_slice`, has no caller outside `crates/daemon/tests/`.

**The prototype** is commit `930a2f514` on `eid-outside/eid-1/outside-h227-system`: 36 lines in `crates/daemon/src/search_lifecycle_owner.rs`. `SearchLifecycleOwner::clean_messages` runs one bounded slice of the existing cleanup (4 pages of 64 rows) in the slice in which `catch_up` finds the selected family at the Kernel's tip and acknowledged, with the family's checkpoint as `acknowledged_through` and a cursor kept across slices. The hook's own gate (`search_projection.message_cleanup`) decides as for every hook.

**Tip against prototype**, the release fixture with the production search route, projection `current`, data root r10; one session of a cited rule and a plain message; the captures taken up by the family (`payloads:1, lexical:1, lexical_content:1` for the plain word); the wire's `session.delete` (`{"deleted_rows":15,"ok":true}`); copies of the running root (`lab/steps/cleanup-check.ts`):

| Behind the delete | Without the caller (state cc1; the same as the tip in this path) | With the caller (state cc2) |
| --- | --- | --- |
| 10 s | `payloads:1` | no live row of the family holds the word |
| 30 s | `payloads:1` | no live row |
| 60 s | `payloads:1` | no live row; no tombstoned `messages` occurrence is left in the family |
| Files that hold the word as bytes, 60 s | family `search.sqlite` and `-wal`, the seed, the object | the same four |
| Behind one `search rebuild` and 45 s, with the seat's first prototype in the build | | no file of the root holds the word, for all four sessions deleted on this root (`h227cc1plain`, `h227cc2plain`, `h227m2plain`, `h227pn1plain`) |

At the tip itself the longest reading without a rebuild is 44 minutes (`payloads:1`, state w1 on r2), and the same protocol as the last line (delete, rebuild, 45 s; state pn1 on r5) leaves the object.

**What the comparison says.** The caller is the smaller half. It ends the live row, so no query of the family can reach the text and no table holds it. It does not clear the file: the deleted row's bytes stay in the family's database and its log until the pages are used again (the retrieval crate's own words: "Deleting a row is not secure erasure of its bytes"), and the seed of the generation, which is sealed, keeps the text with its `lexical` rows. Only a rebuild clears both, and with them the family's hold on the object. The product already has the word for that state: an erase beside a projection answers `pending` with the cause `search_projection` until `eidnara-host search rebuild` has run. A session's delete beside a projection is in the same state and answers `ok`. So the other half is one of: the delete's answer names the cause as an erase's does; or the owner records a rebuild as owed when a delete ends a capture that the selected family took up (it already rebuilds by itself at a start behind a lost hold, `cause: CatchUpHoldLost`).

**What was not measured.** The seat's in-process test `evidence::a_family_that_applied_a_session_delete_holds_nothing_of_its_text` waits up to 30 s for the slice with this prototype and is still red; why the test's daemon keeps the row was not found (the occurrence may keep an embedding job row there, which protects it from the cleanup; in the lab's family the finished job rows are swept). The slice's cost on a family with many tombstones; a cancelled slice; a quarantined family. `cargo clippy` was not run; `cargo fmt` was.

The runs stand in `outside-h227/evidence/` on the branch: the copies' reports `r10-cc1-*`, `r10-cc2-*`, and the tables read by `lab/tablescan.ts`.
