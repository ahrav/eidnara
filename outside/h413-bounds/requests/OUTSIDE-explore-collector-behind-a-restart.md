OUTSIDE explore: the prototype behind a restart of the daemon, by a run: what ticket T1's stated limits are, word for word

## What I need

Nothing. This is an outside seat's finding for the lead. The ruling on `OUTSIDE-explore-collector-prototype` names "the first paged pass behind a restart of the daemon" as a stated limit of ticket T1, and `OUTSIDE-explore-collector-served-routes` named one more limit that I had not run. This request holds the run of both.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` at `da52fc65d1`. The test `bounds_census_behind_a_restart_of_the_daemon` makes the session `ses` by a route that names nobody, then asks a new handler with no memory of its own over the same store, as the daemon is behind a restart: this process then holds the session proven for no route until a pass of it is accepted. Route 7 is the owner's, route 8 a second root's under the same session id, route 9 `bob` at the owner's root. The lines of both builds stand in `outside/h413-bounds/runs/run-behind-a-restart.txt`; one run each, 0.14 s and 0.16 s.

| step | default branch's `lib.rs` | the prototype's last form (`d27995ee2d`) |
| --- | --- | --- |
| a1 the second root's page 0 of 3 | `"staged":true` | the same |
| a2 the owner's first pass behind the restart, unpaged | `authority_transform_page_in_progress: transform is blocked until all transform pages arrive` | `"committed":true` |
| a3 the second root's page 0 of 3, sent again | `"staged":true` | the same |
| a4, a5 the owner's page 0 and page 1 of 2 | `authority_transform_page_attempt_mismatch` for each | `"staged":true`, then the pass |
| b1 the second root's page 0 of 3, a new handler | `"staged":true` | the same |
| b2 the owner's first pass behind the restart, paged: page 0 of 2 | `authority_transform_page_attempt_mismatch: transform page generation or envelope changed during collection` | the same |
| b3, b4 the owner's page 0 sent again, and page 1 | `"staged":true`, then the pass | the same |
| c1 bob's first pass behind the restart, paged: page 0 of 2, a new handler | `"staged":true` | the same |
| c2 the no-name route's unpaged pass meanwhile | `authority_transform_page_in_progress: …` | the pass is served, and the daemon's line `transform_page_collection_discarded session=ses staged_pages=1 trigger=unpaged_pass` |
| c3 bob's page 1 of 2 | `"committed":true` | `authority_transform_page_attempt_mismatch: …` |

**What the three blocks say.**

- a: behind a restart the prototype still frees the owner's unpaged pass from a parked page of a refused route. The owner's lineage is read from the store, and the series' route is one that this process holds proven by nothing.
- b: the stated limit as ruled. The owner's first pass behind a restart, where it is paged, meets a parked series as on the default branch: one `attempt_mismatch`, and the series sent again is staged. The prototype changes nothing here, in either direction.
- c: the limit of the last form, which `OUTSIDE-explore-collector-served-routes` named unrun. Behind a restart, and until a named route's first pass is accepted, that route's series on a session that names nobody is ended by the other served route's unpaged pass, and is sent again; on the default branch the unpaged pass waits. Once the named route has one accepted pass in this process, the two meet as on the default branch (the run of that request).

**Limits.** In process, on a debug build; "behind a restart" is a second handler over the store of the first, as the tree's own lineage tests make it (`restarted`, `crates/daemon/src/lib.rs:42376`), and no daemon process was stopped and started. The block of b reads `"committed":false` for its last page on the head, because block a had committed the same window on the same store ahead of it; the page is served.
