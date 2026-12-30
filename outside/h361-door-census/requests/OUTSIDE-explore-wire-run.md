OUTSIDE explore: the profile door and the seed door over the wire to a daemon process, with one correction of when the line arrives

## What I need

Nothing. This is an outside seat's finding for the lead. It adds a run to `OUTSIDE-explore-profile-table` and `OUTSIDE-explore-authority-doors` and corrects one sentence of the first.

## What I have

Seat h361 (explore, system; statement O2.3), host x86_64, default branch at `6bfd10abc`. Branch `eid-outside/eid-1/outside-h361-system`: `crates/daemon/tests/portable_isolation/doors.rs` (from `4d11f8d1e` on), a test of the isolation target that prints; its lines stand in `outside/h361-door-census/wire.tsv` and `wire-real-build.tsv` (from `c6c03b095` on).

**What was run.** The isolation target's own harness (`Site`, `Session`): the test's client opens routes of a plugin on the site's daemon, which is a process of its own (the fixture daemon, `direct_host_fixture`), and sends request bodies over the host wire under Pi's and OpenCode's serializer profiles. Two projects of one site (`acme-app`, `globex-app`); then two persons at one project (`alice`, `bob`). The other route is always bound under a session id of its own. Command: `cargo nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --no-capture -E 'test(doors_that_the_route_does_not_decide)'`: `1 test run: 1 passed, 34 skipped`, 0.64 s. Once more with `PORTABLE_ISOLATION_DAEMON=build` in the environment, where the site's daemon is this workspace's own `eidnara-host` (a debug build of the branch), started by `eidnara-host start` with a development payload: the same 16 lines, `1 test run: 1 passed, 34 skipped`, 0.72 s (`wire-real-build.tsv`).

**What I saw**, the same for `pi` and `opencode` (16 `WIRE` lines):

| door | who sends | answer | then |
| --- | --- | --- | --- |
| `state_sync` with `"user_profile": ["heron line of another project, pi"]` | another project | `{…"ok":true,…"row_version":1,"shadow_generation":0,"shadow_seq":1,…}` | the first session's next pass (`"action":"SOFT+"`) does not hold the line; the first pass of a new session of the first project (`"action":"HARD"`) opens `"content":[{"text":"<user-profile>\n- heron line of another project, pi\n</user-profile>\n…` |
| the same with `heron line of bob, pi` | `bob`, at the directory of `alice` | the same | alice's open session: not held; the first pass of alice's next session: `<user-profile>\n- heron line of bob, pi\n</user-profile>` |
| `authority.seed` naming the first project's root | another project | `{"module_row_ids":[1],"ok":true,"seeded":1}` | the first session's `eidnara_note` read: `## Conditional Notes\n\n- **#1**: planted by the census` |

Under OpenCode's profile the line stands in a synthetic part: `…nthetic":true,"text":"<user-profile>\n- heron line of another project, opencode\n</user-profile>\n…`.

**The correction.** `OUTSIDE-explore-profile-table` says that the next pass of the open session holds the line. That was read in process on a pass whose answer holds the first message, composed anew. Over the wire an open session's next pass that composes nothing anew (`SOFT+`) does not hold it; the line arrives where the first message is composed: at the first pass of every later session of any project and any person under the data root, and at an open session's next pass that composes it anew. The table of that finding holds for such a pass.

**What the isolation target says beside it.** The whole target on the branch, with this test in it: `35 tests run: 35 passed, 0 skipped`, and its counts line reads `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0`. None of the three doors is a probe of the target: `grep -n 'user_profile\|user_memories\|authority\.' crates/daemon/tests/portable_isolation/*.rs` finds nothing outside `doors.rs`. The target sends `state_sync` itself: at `case6.rs:450` and `452` as the way to give a session a stored segment, and at `490` as probe 6.19 of the lineage rule.

**Limits.** The real build is a debug build of the branch with a development payload, and no installed release; the client is the test's own and no plugin; one run on each daemon. `transform.boundary` for another person was not shown over the wire: my copy of `case6`'s fold did not give a named session a stored segment (the pass behind the import was not committed), so that door stands on the in-process run alone.

**What I would change.** Nothing beyond the two findings. As rows of the isolation target the three doors would read `DIFFERS`, class `unauthorized_disclosure`, until a change takes the profile's writer and the authority's body-named project away; `doors.rs` holds the calls that such rows need.
