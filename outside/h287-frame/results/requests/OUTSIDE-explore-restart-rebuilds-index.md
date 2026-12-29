OUTSIDE explore: with ranked search on, every restart of the daemon builds B's search rows anew and rewrites 240 of B's Kernel rows, A's delete waited on that shared index for a minute and stayed pending, and B's ranked answers cannot be held still

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h287 (explore, system), host x86_64, build `draft` = head of `eid/eid-1/2269-archive-restore` at e0b02f8f9, release, with the payload of `scripts/build-host-payload.ts --release` (the embedding model in it) and the admission pair of the example `search_admission_records`, installed with `eidnara-host install-search-admission`. Root `r3`: a copy of the walk's snapshot behind A's writes (A and B each hold about 20 memories and 120 indexed occurrences), then order o3: `walk.sh r3 o3 idle archive rebuild restore rebuild erase rebuild delete rebuild`, each step with a stop, a copy, a start, 20 s idle, a stop and a copy.

1. A restart alone moves B's index. Step `o3-01-idle` runs no operation at all; between its two snapshots, one restart apart, the census says:

```
search  occurrences              -121 +121 (A)   -120 +120 (B)
search  embedding_jobs           -102 +102 (A)   -102 +102 (B)
search  payloads                 -19 +19 (A)     -21 +21 (B)   -33 +33 (text both hold)
search  retirement_dispositions  +137 (A)        +140 (B)
kernel  capture_pin_refs         -121 +242 (A)   -120 +240 (B)       (-240 +240 of B at each later restart)
kernel  capture_pins             +1 a restart: 16 rows behind the walk, 15 of them released
files   search-families/<id>/search/search.sqlite and bootstrap.json, eidnara/lifecycle/generations/<id>/{manifest.json,search.sqlite,seed-report.json}:
        6 added, 5 removed, 1 changed at each restart; search-families holds 1, then 8, then 16 directories
below the row: B's Kernel cells 120 changed and 120 new at the first restart, 120 changed, 120 gone and 120 new at each later one (the same rows under new rowids)
```

`eidnara-host search status` behind each start names it: `"attempt_id":"rebuild-search-projection-3","cause":"CatchUpHoldLost","consumer_id":"search-projection-3"`, then `-6`, `-10`, `-14`, `-16`. `docs/search-projection.md` lines 106 to 108 give a restart as a cause of `Rebuild(CatchUpHoldLost)` for a family past its limit; here every restart was one, with no commit of A or B between (the daemon's own three or four commits a start are enough). Every embedding job of every workspace is `pending` again behind each restart (204 jobs, 154 behind A's delete); in the live root none was embedded in twelve idle minutes, and in the askings' copies 21 to 29 of about 250 were embedded by the end of an asking, once 141.

2. So B's ranked answers cannot be held still, with or without A. The fifty searches of B through the Pi extension, asked of one unchanged snapshot: results that carry the dense lane were 17, 20, 37, 151, 15 and 11 in six askings of `o3-07-rebuild.r`, and 291, 289, 29, 17, 21 and 11 in six askings of `o3-08-delete`; the first two askings behind A's delete (291 and 289 against 17 to 37 before it) looked like an effect of the delete and were not: the count follows how many jobs the embedding lane finished inside the asking (141 embedded gave 151 results; 22 to 29 gave 11 to 21). The other nine answer files of B were equal to idle at every step of o3 (9 of 10; at `o3-03-rebuild` 10 of 10). What I could not establish: the operator's `search rebuild` was refused in this fixture (`{"kind":"terminal","reason":"the projection gate denied the transition: the evidence was gathered under another identity","terminal":"refused"}`), so "a rebuild between" was a restart's rebuild each time.

3. A's operator waits on the index that all workspaces share. `workspace erase-record` of one record of A answered `{"cause":"search_projection","joined":[],"state":"pending"}` twice before `done` (10 s); `workspace delete-memory` of A's mapped workspace twice (10 s); and for A's unmapped workspace `tenant-acme` twelve times in 56 s, where my loop gave up, so that delete was still pending when the step's snapshot was taken. Without ranked search the same commands were `pending` once (cause `claim_artifacts`) and `done` at the second send. The projection that the delete waits for is the one that every restart sets back for every workspace.

Where it stands: `crates/daemon/src/search_lifecycle_owner.rs:1427` at the tip (`SliceOutcome::Rebuild(Cause::CatchUpHoldLost)`), the source hold as `capture_pins` and `capture_pin_refs` in the Kernel store. What I would change: let a clean stop hand the family's hold to the next start (a hold bound to the data root, or renewed at stop), so that a restart with nothing new catches up in place; then B's search rows, B's pin rows and the embedding queue of every workspace stay as they were across a restart, and an operator's erase or delete of A waits for A's rows alone. An earlier seat found that the search files are one set for every project of a data root; this adds what a restart does to that set, and that an operator's delete waits on it. Limits: one root, one walk, a fixture whose embedding lane worked only while a session was connected; the admission records are the example program's, not a campaign's.
