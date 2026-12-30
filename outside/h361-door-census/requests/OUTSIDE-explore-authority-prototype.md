OUTSIDE explore: a prototype for the authority doors: each method names the project of its own route, with what it changes and what it costs

## What I need

Nothing. This is an outside seat's finding for the lead. It adds a prototype and its measurement to `OUTSIDE-explore-authority-doors`.

## What I have

Seat h361 (explore, system; statement O2.3), host x86_64, default branch at `6bfd10abc`. Branch `eid-outside/eid-1/outside-h361-system`, commit `332b2ee3b`, on top of the census (`1c1a755e3`), the `transform.boundary` prototype (`2d1006196`) and the wire probes (`4d11f8d1e`).

**The change.** `authority_project_of_route` (`crates/daemon/src/lib.rs`, 23 lines and 3 of comment): the project that an authority request's body names is the one that the authority holds for the route's root (`authority_project_state_for_route`), or the route's root itself where it holds none; anything else answers `authority_project_mismatch`, a code the daemon has already, ahead of every read and write. The four handlers ask it, and `authority.status`, `authority.seed` and the drain take the route for that. Product lines of `lib.rs`: +59 −6. Tests of `lib.rs`: +24 −18 (three tests of the tree named a project that was not their route's; `authority_seed_bad_middle_row_fails_loudly_without_partial_frame` and `underscored_authority_drain_routes_derive_their_step_from_the_method` name the route's own now, and the status read of another project in `authority_status_and_facade_writes_cannot_repoint_a_bound_route` is the refusal). `packages/e2e-tests/src/bedrock-peer/classify.ts`: one line, `raiseMemoriesAuthority` names its route's root, as the reviewer's worker does (`docs/memory-reviewer-operations.md:103`).

**Measured, same sequences, before (`1c1a755e3`) and after (`332b2ee3b`)**:

| sequence | before | after |
| --- | --- | --- |
| `authority.seed` on a second root's route, naming the first root | `{"module_row_ids":[2],"ok":true,"seeded":1}`; the first root's notes read `- **#2**: planted by the census` | `authority_project_mismatch: the authority project is not the one of this route`; the first root's notes read `- **#1**: falcon note` alone |
| the same over the wire, fixture daemon and this workspace's `eidnara-host`, Pi and OpenCode | `{"module_row_ids":[1],"ok":true,"seeded":1}`; `## Conditional Notes\n\n- **#1**: planted by the census` | `host.authority_project_mismatch`; `## Notes\n\nNo session notes or conditional notes.` |
| three `authority.prepare` on a second root's route, naming the first root | `PREPARING`, `checksum_ok":true`, `MODULE` | three times `authority_project_mismatch` |
| that route's own read of its notes afterwards | `- **#2** (pending): falcon conditioned note of the first root` | `No session notes or conditional notes.` |
| that route's own write afterwards | row `<first root>\|its-own-session\|heron note of the second root` | row `<second root>\|its-own-session\|heron note of the second root` |
| the four methods on the first root's own route, naming it | served | served (`an_authority_method_names_the_project_of_its_own_route` holds both columns of this table for `status`, `prepare`, `seed` and the drain's `begin`) |

**What the tree says under it.** `cargo nextest run --profile ci -p daemon --all-features --locked --lib`: `4779 tests run: 4779 passed (3 slow), 19 skipped`, 111.4 s (before the three tests were turned: 3 of the tree's failed, by name those above). The isolation target: `35 tests run: 35 passed`, counts line zero four times. The seven integration targets of the daemon that name an authority function or `transform.boundary` (`memory_reviewer_worker`, `_wire`, `_settlement`, `_selection`, `_disclosure`, `_coordinator`, `fold_faults`): `179 tests run: 179 passed (1 slow), 17 skipped`, 110.5 s. `cargo fmt --all -- --check`, `cargo clippy -p daemon --all-features --locked --lib --tests -- -D warnings`, the three `scripts/forbid-*.sh`: pass. `bun scripts/check-doc-anchors.ts HEAD^1`: no citation fails, 809 notices of moved lines. `packages/e2e-tests`: `tsc --noEmit` exits 0 and `biome check` exits 0 with the 28 warnings it had; the e2e tests themselves were not run.

**Limits.** In-process handler and the isolation target's wire harness, debug build, one run each. No plugin. The e2e tests that raise the memories authority (`review-cli.test.ts`, the two `bedrock-only` files) were not run, so that their helper still reaches `MODULE` under the root's name is read from the code. The wire document gains no sentence here: it names none of the fourteen methods before or after. The rule lets a root that holds no authority prepare one under its own path alone; a store whose authority rows name a project by another vocabulary (`git:` and a root commit) keeps what its rows bind and can bind no further root to it by these four methods. The facade's own way to bind a root (`bind_facade_route_for_write`, by `memory_project`) is untouched.
