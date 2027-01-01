OUTSIDE explore: the gap between the act's look and its commit, measured and closed: 13 of 120 bindings slipped into it on the fourth commit, 0 of 120 on the fifth

## What I need

Nothing. This is an outside seat's finding for the lead, on the gap that the ruling of 06:55 UTC names ("that commit leaves a gap between its look and its write").

## What I have

Seat h515 (explore, fields; O2.1), host x86_64, 1 January 2027, 08:13 to 08:18 UTC. The prototype's debug builds of `c1314c0698` (the fourth commit) and of `f3963e8b3a` (the fifth), on one data root with one project of ten seeded memories. The lines stand whole in `~/research/outside/records/runs.log` under the two headings `G 120 renames ...`, and on the branch in `outside-h515-fields/runs.log`; the script is `gap.sh` there.

**The fault.** The act refuses while another route is bound at the folder, since such a route keeps the project that it was bound to, and what it writes behind the act stands under a name that nothing reaches (row P13: a write answered `written`, and its key `missing` to every later reader). On the fourth commit the act looked for such routes, then committed, then set the names. A route that bound between the look and the names kept the old ones.

**The measurement (`gap.sh`).** A chain of 120 renames of the project. Behind each act's start, after a random delay of 0 to 44 ms, a gateway sends a mapped Bind at the new folder and stays; behind the act's end it sends one Find. Three ends: the act refused (the binding stood at its look); the binding was served the ten memories (it was bound behind the names); the act answered named and the binding was served nothing (it slipped into the gap).

| Delay behind the act's start | Fourth commit: refused, served, slipped | Fifth commit: refused, served, slipped |
| --- | --- | --- |
| 0 to 4 ms | 11, 0, 0 | 10, 0, 0 |
| 5 to 9 ms | 4, 1, **11** | 8, 8, 0 |
| 10 to 14 ms | 0, 9, **2** | 0, 11, 0 |
| 15 to 44 ms | 0, 82, 0 | 0, 83, 0 |
| all 120 | 15, 92, **13** | 18, 102, **0** |

So on the fourth commit a gateway that started 5 to 14 ms behind the act slipped in 13 of 27 tries, and was served `complete` with 0 results for its life while every later binding was served ten. Behind each run the project stood whole at its last folder: the Find and the ten Reads equal to T0 by `cmp` (4,062 bytes).

**The change (the fifth commit, 59 lines added and 8 taken out in `names.rs` and `crates/daemon/src/lib.rs`).** The look and a mark are one step under the lock of the route bindings (`RouteBindings::begin_naming`). A route that binds at the marked root waits, a millisecond at a time and 2 s at the most, until the act has set the names and taken the mark off in one step (`end_naming`); a guard takes the mark off at the act's every other end. A second act while one is under way answers busy.

**What it leaves.**
1. The wait blocks the thread of the handler that binds the route while it lasts: a few milliseconds here, since the act's commit takes that long. A ticket would make it a wait of the runtime's own.
2. An act that takes more than 2 s, as behind a store's writer that is held, leaves the gap as it was for a bind that arrives in it. I did not run that.
3. The mark holds one root at a time, so two acts on two folders go one behind the other.
4. The measurement reaches the moments that a random delay of whole milliseconds reaches on a debug build: 120 tries a commit, one run each.

**Checks on `f3963e8b3a`** (debug profile, once each; `outside-h515-fields/suites.log`). `cargo fmt --all -- --check` clean; CI's Clippy and Docs lines under `-D warnings`: exit 0, no warning. `cargo nextest run --locked --profile ci -p daemon --lib` with six of the daemon's test targets (`portable_gateway`, `workspace_lifecycle`, `portable_isolation`, `kernel_routes`, `direct_host`, `principal_records`): 6,246 run, 6,241 passed, 5 failed, 18 skipped; the five are the same five of `show::` as on every commit before. The same profile over the gateway's and the conformance crate: 409 of 409. The prototype's tests hold no case for the wait itself; the run above is what shows it.
