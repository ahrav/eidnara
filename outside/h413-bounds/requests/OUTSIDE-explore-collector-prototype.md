OUTSIDE explore: prototype, a series of another reader takes no pass from the session's own route (62 lines, the daemon's library suite 5006 of 5006)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`. The prototype is the commit `039e72244e` on `eid-outside/eid-1/outside-h413-system` (no pull request): `crates/daemon/src/lib.rs` +62 −4, and one test of 52 lines in `crates/daemon/src/bounds_census_tests.rs`. The patch alone stands in `~/research/outside/h413/prototype-reader-aware-collector.patch`. It answers the finding `OUTSIDE-explore-parked-page`.

**The idea.** The capture queue counts under the route's reader (`ProjectBinding::reader_key`, the project's digest and behind it the principal's term), and the seed collector asks the lineage rule ahead of its decode. The page collector does neither: it keeps one series a bare session id and stages ahead of the question. The prototype gives the collector the reader in the two places where two routes meet, and adds no refusal:

1. `check_unpaged_transform_pages` (the check of an unpaged pass, which the lineage rule has already let in): a series of a route that another reader is bound through no longer holds the pass back, and the pass ends it once it has its turn, as it ends a series of a route that no longer binds the session. One clause: `bound.session != session_id || bound.reader().reader_key() != reader`.
2. `handle_transform_page_value`, ahead of `stage`, for a first page that meets a series of another reader's route: where this process holds the session proven for the page's own route (`process_serves`), the other series ends and the page is staged at once; where it holds it proven for the standing series' route, the page is answered `authority_transform_page_attempt_mismatch` and the series stands; where it proves neither, the two meet as on the default branch.

**Measured before and after** (same host, same test binary path, `target/debug/deps/daemon-27aad867b4a70b2b bounds_census --nocapture --test-threads 1`; before at `a34beef33f`, after at `039e72244e`; the lines stand in `~/research/outside/h413/run-bounds-tip.txt` and `run-bounds-prototype.txt`). Route 7 is the session's own, route 8 a second root under the same session id; route 9, another person at the same root, gave the same answers.

| step | default branch | prototype |
| --- | --- | --- |
| foreign page 0 of 3, nothing standing | `"staged":true` | `"staged":true` |
| the owner's unpaged pass behind it | `authority_transform_page_in_progress: transform is blocked until all transform pages arrive` | `"committed":true` |
| the foreign route's page 1 of 3 | `"staged":true`, ten more minutes | `authority_transform_page_attempt_mismatch` |
| the owner's page 0 of 2, then a foreign page 0, then the owner's page 1 | page 1: `authority_transform_page_attempt_mismatch` | page 1: `"committed":true` |
| a foreign page 0 parked, then the owner's page 0 of a new series | `authority_transform_page_attempt_mismatch` (and its page 1 as well) | `"staged":true`, page 1 `"committed":true` |
| the daemon's line of an ended series | none | `transform_page_collection_discarded session=ses staged_pages=1 trigger=another_readers_page` |
| the foreign route's whole series of one page | `session_unresolved: this session is not open on this route; start a new session.` | the same |

Of the owner's seven attempts in the two sequences (five unpaged passes and two series), the default branch refused five, and it refuses every unpaged pass for 600 s behind each foreign page; the prototype refused none.

**The tree's own tests under it.** `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: 5006 tests run, 5006 passed, 19 skipped, 105.3 s (with the seat's 7 printing tests among them). No test of the tree turned, the page tests of `crates/daemon/src/transform_unit/tests.rs` and the lineage tests among them. `cargo clippy -p daemon --all-features --locked --all-targets -- -D warnings`: 0 lines. `scripts/forbid-comment-markers.sh`: no line. The new test `a_series_of_another_reader_takes_no_pass_from_the_sessions_own_route` holds three things for a second root and for another person: the owner's unpaged pass behind a parked page commits, the owner's series behind a foreign first page commits, and the foreign route's own series is answered `session_unresolved`. Its first assertion is the step that the default branch answers with `authority_transform_page_in_progress` (the run above); I did not build the default branch a second time to see the test itself fail there.

**Measured and not kept.** (a) One series a reader and session id (a key of two parts in `TransformPageCoordinator.sessions`): the cleanest rule, but 53 lines of the tree's tests address the collector by the bare id (`rg` over `lib.rs` behind line 22000 and `transform_unit/tests.rs`), and the purge by session id would have to walk the keys. (b) The plain lineage rule at a first page, where the seed collector asks it: one line, but it refuses the first paged pass of a session that moved to a second root, which the pass's own rule lets in by what its window shows (`ask_lineage_of_pass`, `lib.rs:8400`); a first page has no window yet.

**What a ticket would still owe.** The wire document's paging paragraph (`docs/host-wire-protocol.md:4265`, "A live collection from another route is left intact" and "A valid page zero of another series retains its replacement behavior") needs the two rules, and the property catalogs that cite it; the prototype changes no document. A one-page series of another reader still stands as applying while its lineage question runs, and holds the owner's pass back for that long (read at `lib.rs:1969` and `5701`, not run). Behind a restart of the daemon this process proves no route until its first accepted pass, so the first paged pass of the owner meets a parked foreign series as on the default branch: one `attempt_mismatch`, then staged. The counts that all sessions share (64 series, 128 MiB) are not touched; they stand in `OUTSIDE-explore-root-wide-counts`.

**Limits.** In process, on a debug build of the handler; no plugin, no wire, no real build's daemon, no timing. The new look takes the collector's lock, the bindings' lock and the locks of `process_serves` one after the other, none inside another; the decision is taken again under the collector's lock, with the staging. The lines `lib.rs:1969` and `5701` above are the default branch's.
