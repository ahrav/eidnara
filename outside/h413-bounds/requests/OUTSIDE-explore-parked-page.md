OUTSIDE explore: a first page of another root, or of another person, parks a session's passes for ten minutes a page

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, default branch at `408858314f`, branch `eid-outside/eid-1/outside-h413-system` at `856b3d6ce6` (no product line changes; the runs are tests that print).

**What I saw.** The daemon's page collector (`TransformPageCoordinator`, `crates/daemon/src/lib.rs:1583`) keeps one series a session id, in a map keyed by the bare session id (`sessions: HashMap<String, TransformPageSession>`, line 1585). A page is staged in `handle_transform_page_value` (line 13532) behind `state_sync_binding` alone, which holds the request's session id against the route's own binding and asks no lineage question; the lineage rule is asked only when the last page starts the pass. So a route that is bound under the session's id at a second root, or at the same root for another person, is refused its own pass and still stages a first page under the session's id. While that page stands, `check_unpaged_transform_pages` (line 5674) answers the session's own unpaged pass with `authority_transform_page_in_progress`, because "another bound route has a live collection". The collection stands for ten minutes behind its newest page (`TRANSFORM_PAGE_COLLECTOR_TTL`, line 1184), and each further page of the foreign route sets the ten minutes anew. The foreign route receives nothing of the session; the session's owner loses every pass.

The seed collector beside it (`handle_state_sync_value`, line 12797) asks the lineage rule ahead of its decode, with the comment "Ahead of the decode, since a seed batch that does not decode discards the session's pending seed". The page collector has no such line: the same question is built at one of the two collectors.

**The run** (in process, the handler of the tip; `cargo test -p daemon --all-features --locked --lib --no-run`, then `target/debug/deps/daemon-27aad867b4a70b2b bounds_census --nocapture --test-threads 1`; 3 tests, 0.30 s; the lines stand in `~/research/outside/h413/run-pages-856b3d6ce6.txt`). Route 7 is the session's own at the first root (it made the session `ses` by one accepted pass); route 8 stands at a second root under `ses` with no names; route 9 stands at the first root under `ses` as `bob`, where the owner is `alice`; route 12 is a third root's session `quiet`. Word for word, for route 8 (route 9 gave the same lines):

```
0 the foreign route's own unpaged pass        session_unresolved: this session is not open on this route; start a new session.
1 the owner's unpaged pass, nothing parked    {"action":"SOFT+", ... "committed":true ...
2 the foreign route's page 0 of 3             {"next_expected_index":1,"ok":true,"staged":true}
2a the coordinator                            pending_transform_count=1 total_staged_bytes=421
3 the owner's unpaged pass behind it          authority_transform_page_in_progress: transform is blocked until all transform pages arrive
3a the control's unpaged pass (another id)    {"action":"HARD", ... "committed":true ...
4 the owner's unpaged pass 9 min 59 s later   authority_transform_page_in_progress: transform is blocked until all transform pages arrive
5 the foreign route's page 1 of 3, at 9:59    {"next_expected_index":2,"ok":true,"staged":true}
6 the owner's pass 19 min 58 s after page 0   authority_transform_page_in_progress: transform is blocked until all transform pages arrive
7 the owner's pass 20 min after page 0        {"action":"SOFT+", ... "committed":true ...
8 the foreign route's whole series of 1 page  session_unresolved: this session is not open on this route; start a new session.
```

The clock of steps 4 to 7 is the handler's test clock of the collector (`collector_now`), set forward; nothing slept. A second test shows the other half: with the owner's own series of two pages under way, one first page of the second root (answered `authority_transform_page_attempt_mismatch`) ends it, and the owner's last page is answered `authority_transform_page_attempt_mismatch: transform page generation or envelope changed during collection`; the owner's first page sent again is staged, and a second foreign first page ends that one too (steps 1 to 8 of `page-collector/owner's series`).

**Counts.** 421 bytes of one foreign page keep a session without a pass for 600 s; one page each 599 s keeps it so without end; a series of n pages holds it for n times ten minutes with no page repeated. 0 bytes of the session reach the foreign route. The control (another session id, another root) is not touched: 1 of 1 pass committed.

**What the owner's plugin does with the answer.** `packages/opencode-plugin/src/hooks/context/module-transport.ts:627` (`isOutOfPlace`) reads `authority_transform_page_in_progress` as "a place that comes free by itself", so the pass is tried again inside its wait and then declined (`transform-session-client.test.ts:3665`, "goes on with the wait where a try finds a place taken that comes free by itself"). A declined pass publishes nothing: the turn goes out without that pass's fold and block.

**Against the statement.** O2.3 asks that two organizations use identical session identifiers without interference. On one data root, two tenants that are apart by project root, or by `principal` at one root, and that bind the same session id: the second is refused (it receives nothing, which the first clause asks), and its refused attempts take the first one's passes away for as long as a page of the second stands. An honest second tenant does this for the milliseconds between its first and its last page at each turn of a long session; one whose harness ends between two pages does it for ten minutes.

**A sentence of the documents that the run contradicts.** `docs/host-wire-protocol.md:4305` gives `authority_transform_page_in_progress` for "an unpaged pass while a page series of its session is applying, another bound route has a live collection, or a different collection is present when the waiting pass activates". The run shows it for a collection that is not of the session: a route that the daemon refuses the session (`session_unresolved`) counts as "another bound route" of it.

**What I would change** (a prototype follows on the branch, with the tree's page tests under it): the page collector counts a series under the route's reader and the session id, as the capture queue counts under the reader, so that a route of another root or person has a collector of its own, which its refusal at the last page empties; or the first page of a series asks the plain lineage rule where the seed collector asks it. The first keeps a session that moved roots able to page; the second is one line and refuses such a session's first paged pass.

**Limits.** In process: no plugin, no wire, no real build's daemon. The route of the second tenant is bound as the tree's own lineage tests bind it (`bind_ses`, `session_routed_at_a_second_root`). Whether a released plugin of a second tenant pages (its request must pass the unpaged bound) depends on the size of its session.
