OUTSIDE explore: fourteen wire methods name their project in the body and ask no route, and one of them writes a note that another project's session is then given

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h361 (explore, system; statement O2.3), host x86_64, default branch at `6bfd10abc`, debug build of the daemon's library tests on this host. Branch `eid-outside/eid-1/outside-h361-system` at `1c1a755e3` holds the probes (`crates/daemon/src/door_census_tests.rs`) and what they printed (`outside/h361-door-census/sequences.tsv`, `census.tsv`); the same lines stand under `~/research/outside/h361/` (`final-run2.log`).

**What I saw.** The dispatch of the Context route (`dispatch_value_with_inbound_bytes`, `crates/daemon/src/lib.rs:16875`) names 72 methods. For 56 of them the route decides whose rows the call reads or writes: the lineage rule (16 names, and the facade's four tools beside them), a pass's window (`transform`), the route's own session id alone (`transform.boundary`), the route's reader (31 names) or the route's notes authority (7 names); `echo` and the retired `note.evaluate` read no rows. For 14 the request's body decides, and no route is asked: `authority.status`, `authority.prepare`, `authority.seed` and the eleven `authority.drain*` names (`lib.rs:16901` to `16914`). Their key is `context_store_uuid`, `project` and `domain` of the body (`authority_request_key`, `lib.rs:19082`). `handle_authority_status_value` (`lib.rs:10001`), `handle_authority_seed_value` (`lib.rs:10119`) and `handle_authority_drain_value` (`lib.rs:10172`) take no route at all; `handle_authority_prepare_value` (`lib.rs:10022`) takes the route only to bind its root to the project that the body named, once the row reads `MODULE` (`bind_authority_route`, `lib.rs:6124`). From then on the facade resolves that root's notes project to the named one (`resolve_facade_scope`, `lib.rs:14347`, `authority_project_state_for_route`).

Three runs, each on a fresh site of the tree's own test harness: a session `ses` made at a first root (route 7), and a route of a second root. Words as printed.

1. One `authority.seed` on the second root's route 8, naming the first root's project:
   - request: `{"context_store_uuid":"ctx-census","domain":"notes","method":"authority.seed","project":"<first root>","rows":[{"snapshot":{"content":"planted by the census","id":1,"project_path":"<first root>","session_id":"ses"},"source_row_id":1}]}`
   - answer on route 8: `{"module_row_ids":[2],"ok":true,"seeded":1}`
   - rows of `notes` (project|session|content): `<first root>|ses|falcon note`, `<first root>|ses|planted by the census`
   - `eidnara_note` read on the first root's own route 7 afterwards: `## Session Notes\n\n- **#1**: falcon note\n\n## Conditional Notes\n\n- **#2**: planted by the census`
   So one call on a route of another project wrote a note that the first project's session is given. Tables changed by the call: `authority_seed_rows`, `changefeed`, `field_scans`, `notes`, `scan_batches`, `scan_domain_owners`, `scan_owner_copies`, `sqlite_sequence`.

2. Three `authority.prepare` calls (`begin`, `complete`, `ack`) on a route 12 of the second root, bound under a session id of its own (`its-own-session`), naming the first root's project. The first root holds a conditional note of its own (`falcon conditioned note of the first root`, condition `when the release is cut`).
   - read on route 12 before: `## Notes\n\nNo session notes or conditional notes.`
   - state behind the three calls: `"MODULE"`
   - read on route 12 after: `## Conditional Notes\n\n- **#2** (pending): falcon conditioned note of the first root\n  Condition: when the release is cut`
   So a second project's own session is given the first project's conditional note.

3. The same three calls, then a write on route 12: answer `Saved session note #2.`; rows of `notes`: `<first root>|ses|falcon note`, `<first root>|its-own-session|heron note of the second root`. The second project's note is stored under the first project's path.

The census's four routes answer `authority.status`, `authority.prepare` and `authority.seed` alike (`served`), whatever root and whatever person the route names: route 7 (own), 8 (another root), 9 (`bob` at the first root), 10 (no name at the first root), for a session made with no name and for one made by `alice`. A person's name on the route changes nothing here: the authority rows hold no person.

**The commands.** On the branch, from `crates/daemon`:
`cargo test -p daemon --all-features --locked --lib --no-run`, then
`../../target/debug/deps/daemon-<hash> door_census_authority --nocapture --test-threads 1`
prints the `SEQ` lines above (`seed`, `prepare`, `conditional`). 3 tests, 0 failed, under one second.

**What the documents say.** `docs/host-wire-protocol.md` is named the normative host wire contract (`AGENTS.md`). `grep -c -F 'authority.status' docs/host-wire-protocol.md` prints 0, and so does the same count for `authority.prepare`, `authority.seed` and `authority.drain`. `docs/memory-reviewer-operations.md:103` names `authority.prepare` as the way a root gets `MODULE` memories authority. In `packages/` one file sends one of the fourteen: `packages/e2e-tests/src/bedrock-peer/classify.ts:18,26,33` (`authority.prepare`, with the project `bedrock-only-<harness>`, a name that is no path). No plugin sends any: `rg '"authority\.' packages --glob '!*.test.ts'` finds that file alone.

**Against the statement.** O2.3 asks that two organizations use identical resource names and project paths without interference. Here a project is whatever string the body holds, so two hosts that name one `project` under one `context_store_uuid` share its notes authority, and a route of one root can be pointed at another root's notes. The wire document's Section 2 says that the connection key permits any `BindIdentity`, so a holder of the key could also open a route at the first root; what the run adds is that the fourteen methods are the one place where the route's identity does not decide, and that no sentence of the contract names them.

**Limits.** In-process handler over a real memory store in a temporary directory, debug build, one run a sequence; no real plugin and no second process. The first root's conditional note of run 2 was inserted through the store (`insert_project_note`), since no plugin registers a note evaluator at the tip and the facade refuses a conditioned write without one. I did not run the drain's steps beyond `begin`, which answers `authority_drain_failed: store: storage backend: Query returned no rows` on every route.

**What I would change.** The smallest change is one check in the four handlers: the project that the body names is the one that the authority holds for the route's root (`authority_project_state_for_route`), or, where it holds none, the route's root itself; anything else is refused before a row is read or written. `authority.status`, `authority.seed` and the drain names need a route for that, as `authority.prepare` has one. Where nothing sends the drain and the seed any more, the other way is to take the thirteen names out of the dispatch and keep `authority.prepare` under that check; the e2e helper then names its route's root. Either way the wire document gets its sentences on the names that stay.
