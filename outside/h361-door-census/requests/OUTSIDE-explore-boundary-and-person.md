OUTSIDE explore: transform.boundary answers another person's route with the session's anchors, and a person's mark keeps a session at its own root alone

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h361 (explore, system; statement O2.3), host x86_64, default branch at `6bfd10abc`, debug build of the daemon's library tests. Branch `eid-outside/eid-1/outside-h361-system`: the census at `1c1a755e3` (the default branch's code, probes alone), the prototype at `2d1006196`. What the probes printed stands in `outside/h361-door-census/sequences.tsv` and `census.tsv` of each commit.

**Two things I saw**, both in the case that the documents name for keeping two people apart on one data root: each sets a `principal`.

1. **`transform.boundary` answers a route of another person.** A session `ses` that a route of `alice` made at a root, with two stored segments. Route 9 is bound at the same root under the same session id as `bob`. At `1c1a755e3`:
   - `transform.boundary` on alice's route 7: `{"anchors":[{"mid":"m4","sequence":2},{"mid":"m2","sequence":1}]}`
   - on bob's route 9: `{"anchors":[{"mid":"m4","sequence":2},{"mid":"m2","sequence":1}]}`
   - every other call of the session on bob's route 9 (23 probes: `session.status`, `session.delete`, `todo_state.set`, `guidance.get`, a `transform` with and without the session's window, the facade's four tools and the rest): `session_unresolved: this session is not open on this route; start a new session.`, with no table changed.
   So another user with the same directory and session name receives 65 bytes: the message ids at which alice's two folds end, and their numbers. The handler asks `management_binding` alone (`handle_transform_boundary_value`, `crates/daemon/src/lib.rs:8333`), and its comment gives the reason for a root: "the plugins discover through it ahead of a root's first transform, and a refusal there would keep the root from ever gaining lineage" (`lib.rs:8248`). A person whom the rule refuses "whatever its window shows" (`docs/host-wire-protocol.md:394`) has no pass to discover for. The wire document says the same as the code: "`transform.boundary` is not refused by this rule."

2. **A person's mark holds at its root alone.** The same session of `alice`. Route 13 is bound at a second root under the same session id as `bob`, and sends a pass whose window shows the session's messages (`m1` to `m5`, the bytes that the store holds):
   - `CENSUS	Alice	transform(window) as bob at the second root	13	served	marks=["the first segment", "the second segment", "\"m4\""]	changed=["block_identities", "cache_state", "field_scans", "pass_trace", "scan_batches", "scan_domain_owners", "scan_owner_copies", "transform_session_roots", "user_hints", "snapshots"]	{"action":"HARD","base_revision":"test-base","boundary":{"mid":"m4","sequence":2},"boundary_id":"m4#0","committed":true,…`
   - `session.status` as bob at the second root, behind that pass: served (`{"boundary_present":true,"capture":"off","coverage_ordinal":4,…`).
   The same pass on bob's route at alice's own root (route 9) is refused. So the pass of another person is committed with alice's two summaries in its answer once it comes from another directory and shows one message of the session with equal id and bytes. The code reads the marks "on the root" (`stored_lineage`, `lib.rs:5944`: "Beside the answer stand the persons whose marks the session holds on the root, where a row is the root, and none in every other case"), and the wire document says "for the session on that root" (line 394). This run is of `2d1006196`; that commit changes nothing of a `transform`.

**A sentence that the second run contradicts.** README, lines 1695 and 1696: "A session that Eidnara served under one name is refused under another, and so is its deletion: set the earlier name, or none, to go on with it." At a second root it is served under another name. The wire document's sentence agrees with the run; the README's does not carry "on that root".

**The commands.** From `crates/daemon` on the branch: `cargo test -p daemon --all-features --locked --lib --no-run`, then `../../target/debug/deps/daemon-<hash> door_census_transform_boundary door_census_window_at_another_root --nocapture --test-threads 1`. The `SEQ	boundary` lines print the eight answers (two makers by four routes); the `CENSUS` line and the two `SEQ	person-root` lines print the second run.

**The prototype for the first** (`2d1006196`: `crates/daemon/src/lib.rs` +35 −4, `docs/host-wire-protocol.md` +2 −2, the test file +75 −2). `transform.boundary` asks the person's part of the rule on a route that names a person (`ask_lineage_of_person`: `session_lineage`, of which it takes the refusal and `store_unavailable` and leaves what the root says). Measured on this host, same site, before and after:

| route of `transform.boundary` | `1c1a755e3` | `2d1006196` |
| --- | --- | --- |
| alice's own (7) | anchors | anchors |
| a second route of alice at her root (11) | not run | anchors |
| another root, no name (8) | anchors | anchors |
| another root as `carol` (13) | not run | anchors |
| alice's root, no name (10) | anchors | anchors |
| alice's root as `bob` (9) | anchors | `session_unresolved: this session is not open on this route; start a new session.` |
| a session made with no name, its root as `bob` (9) | anchors | anchors |

`transform_boundary_is_refused_to_another_person_and_by_no_root` holds the right column; its expected anchors are written out from Section 7.10.2 for the site's two segments. The daemon's library suite under the prototype, as CI runs it (`cargo nextest run --profile ci -p daemon --all-features --locked --lib`): `4777 tests run: 4777 passed (5 slow), 19 skipped`, 108.8 s. `cargo fmt --all -- --check`, `cargo clippy -p daemon --all-features --locked --lib --tests -- -D warnings` and the three `scripts/forbid-*.sh` pass; `bun scripts/check-doc-anchors.ts HEAD^1` prints "no citation fails (699 notices)": the lines that the change adds move that many citations of `docs/properties`, which a ticket moves with them.

**Limits.** In-process handler, real memory store in a temporary directory, each answer read once. No plugin ran. The OpenCode plugin wraps an error of the discovery as `discovery_declined` (`packages/opencode-plugin/src/hooks/context/transform-session-client.ts:2406` on), so the words of the refusal that a refused pass hands on (`sessionUnresolved`, line 3336) do not come with it: a ticket takes that line of the plugin along, and I did not change or run it. Under the plain test binary with 64 threads in one process, seven other tests of the suite failed once and passed alone (`~/research/outside/h361/suite-failed.txt`); I ran no such run of the default branch's own build to hold beside it, so I cite the nextest run alone.

**What I would change for the second.** Either the README's sentence gains "at the same project", or the person's part of the rule reads the marks of every root that holds lineage of the session, so that a session that one person made is refused another person wherever the route stands. The second is a change of who may move a session, and wants its own ruling: a person who moved their own checkout keeps their own name and is still served.
