OUTSIDE explore: the result table, part 1 of 2: each run, its command and its counts

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h406 (explore, system; O5.3), 31 December 2026 from 04:52 UTC. Host x86_64 (`uname -m`), 96 cores, 278 GiB free at the start and 266 GiB at 05:57. Default branch at `abd710e55c590ff6dfe68aa80c9acd2e256b50ca`; my branch `eid-outside/eid-1/outside-h406-system`. Bun 1.3.14, Node.js 24.24.0 first on the PATH, Pi 1.10.0, OpenCode 1.19.6. The daemon is the example `direct_host_fixture` in a debug build with the repository's scripted summarizer; "the tip's daemon" is that example built from the default branch's `crates/daemon/src/lib.rs` and `transform.rs`. Commands run in `packages/e2e-tests` with `H406_SCRATCH=$S` (and `TMPDIR=$S/t` for the real sessions). Each run was made twice with the same counts unless a row says otherwise; the records of both stand on the branch under `outside/h406/out/` and `outside/h406/out/second/`.

**A. What the next request names (`OUTSIDE-explore-confirmation-already-sent`).** "Followed" are the transformed answers that a later served request of the session followed; "named" means that this request's `previous_output_revision` held the answer's revision.

| run | command | answers | followed | applied by the plugin's own pass lines | named | moved the boundary and followed | of them named |
|---|---|---|---|---|---|---|---|
| Pi, plain, the tip's client (one run) | `H406_NAME=real-pi-tipclient bun outside-h406/real-pi.ts` at `f98358eaa7` with the client's file of the tip | 32 | 31 | 32 of 32 | 31 | 27 | 27 |
| Pi, plain | `H406_NAME=real-pi bun outside-h406/real-pi.ts` | 32 | 31 | 32 of 32 | 31 | 27 | 27 |
| OpenCode, plain | `H406_NAME=real-oc bun outside-h406/real-oc.ts` | 32 | 31 | 32 of 32 | 31 | 29 | 29 |
| Pi, 48 `bash` tool calls | `H406_TOOLS=3 H406_TURNS=16 ... real-pi.ts` | 66 | 65 | 66 of 66 | 65 | 32 | 32 |
| OpenCode, 48 tool calls | `H406_TOOLS=3 H406_TURNS=16 ... real-oc.ts` | 66 | 65 | 66 of 66 | 65 | 63 | 63 |
| Pi, begun anew three times | `H406_RESTART_AT=8,16,24 ... real-pi.ts` | 32 | 31 | 32 of 32 | 28 | 26 | 24 |
| OpenCode, begun anew three times | `H406_RESTART_AT=8,16,24 ... real-oc.ts` | 32 | 31 | 26 of 26 lines | 28 | 29 | 26 |
| OpenCode, 70 sessions in one server, two prompts each in turn | `H406_SESSIONS=70 ... real-oc-many.ts` | 140 | 70 | 140 of 140 | 0 (the branch's member: 70) | 0 | 0 |
| OpenCode, 60 sessions | `H406_SESSIONS=60 ... real-oc-many.ts` | 120 | 60 | 120 of 120 | 60 (the branch's member: 60) | 0 | 0 |

Scripted sessions of the shipped pass client (`bun outside-h406/scripted.ts <case>`; 12 turns and 11 followed answers unless said; "hit" is applied and named, "miss" applied and not named, "false" not applied and named; the two members are the tip's `previous_output_revision` and my branch's `applied_output_revision`):

| case | applied / not | tip's member: hit, miss, false | branch's member: hit, miss, false | `edit_confirmation` of `session.status`: boundary moves, of them confirmed, unconfirmed |
|---|---|---|---|---|
| `plain` | 11 / 0 | 11, 0, 0 | 11, 0, 0 | 11, 10, 0 |
| `lost-answer` | 8 / 3 | 8, 0, 0 | 8, 0, 0 | 11, 7, 3 |
| `refused-publication` | 8 / 3 | 8, 0, 0 | 8, 0, 0 | 11, 7, 3 |
| `edit-during-pass` | 8 / 3 | 8, 0, 0 | 8, 0, 0 | 11, 7, 3 |
| `grown-in-place` | 11 / 0 | 7, 4, 0 | 11, 0, 0 | 11, 10, 0 |
| `begun-anew` | 11 / 0 | 7, 4, 0 | 7, 4, 0 | 11, 6, 4 |
| `nothing-retained` | 11 / 0 | 0, 11, 0 | 11, 0, 0 | 11, 10, 0 |
| `never-applied` (6 turns, 5 followed) | 0 / 5 | 0, 0, 0 | 0, 0, 0 | 5, 0, 4 |
| `raw-nothing-applied` (h365's c02: a consumer that names nothing; 6 turns) | 0 / 5 | no member sent | no member sent | 5, 0, 4, and `last_issued_moved: true` |
| `note-applied` (8 turns, a session note written ahead of the fourth) | 7 / 0 | 7, 0, 0 | 7, 0, 0 | 7, 6, 0; 0 `note_deliveries`, 0 `transform.ack` |
| `many-sessions-60` (one pass each, then a second; 60 followed) | 60 / 0 | 60, 0, 0 | 60, 0, 0 | not read |
| `many-sessions-70` (70 followed) | 70 / 0 | 0, 70, 0 | 70, 0, 0 | not read |
| `paged` (every request of more than 64 KiB in pages; one run) | 11 / 0 | 11, 0, 0 | 11, 0, 0 | 11, 10, 0 |

The two rows of many sessions were added to the finding's file at 06:16, behind the lead's answer of 06:09.

**B. The serve count (`OUTSIDE-explore-serve-counted-for-unapplied-answer`).** `review.use_outcome` for one seeded memory behind each fresh session; the cell is the count behind the session, and the last column of each block is what is right.

Pi 1.10.0 in the test's process (`E="H406_WINDOWS= H406_EXTRA_MEMORIES=30 H406_SCAN_WINDOW=20000 H406_SCAN_BYTES=30000,40000,50000,60000"`, then `env $E H406_NAME=... [H406_SERVE_AT_CONFIRMATION=next|ack] [H406_FIXTURE_BIN=<the tip's fixture>] bun outside-h406/serves.ts`):

| session | requests that held the memory | the tip's daemon | the branch's, no switch | `next` | `ack` | right |
|---|---|---|---|---|---|---|
| two prompts | 2 of 2 | 1 | 1 | 1 | 1 | 1 |
| three prompts | 3 of 3 | 2 | 2 | 2 | 2 | 2 |
| one prompt | 1 of 1 | 3 | 3 | 2 | 3 | 3 |
| a second extension undoes the plugin's array | 0 of 2 | 4 | 4 | 3 | 4 | 3 |
| window 20,000 tokens, first prompt 30,000 bytes | 2 of 2 | 5 | 5 | 4 | 5 | 4 |
| 40,000 bytes | 1 of 2 | 6 | 6 | 4 | 6 | 5 |
| 50,000 bytes | 0 of 2 | 7 | 7 | 4 | 6 | 5 |
| 60,000 bytes | 0 of 2 | 8 | 8 | 4 | 6 | 5 |

OpenCode 1.19.6 (`H406_SCAN_BYTES=30000,40000,45000,50000 ... bun outside-h406/serves-oc.ts`; added to the finding's file at 06:14, behind the lead's answer of 06:09):

| session | requests of a turn that held the memory | the tip's daemon | the branch's, no switch | `next` | `ack` | right |
|---|---|---|---|---|---|---|
| two prompts, window 200,000 | 2 of 2 | 1 | 1 | 1 | 1 | 1 |
| one prompt | 1 of 1 | 2 | 2 | 1 | 2 | 2 |
| window 20,000, first prompt 30,000 bytes | 2 of 2 | 3 | 3 | 2 | 3 | 3 |
| 40,000 bytes (`declined:invocation_budget`, then applied) | 1 of 2 | 4 | 4 | 2 | 4 | 4 |
| 45,000 bytes (declined twice) | 0 of 2 | 5 | 5 | 2 | 4 | 4 |
| 50,000 bytes (declined twice) | 0 of 2 | 6 | 6 | 2 | 4 | 4 |

Acknowledgements sent with `ack`: 6 in the 16 Pi requests, 6 in the 11 OpenCode requests. The column of the tip's daemon was run once more with the pass client's file of the default branch (nothing of the branch in either process): 1 to 8 and 1 to 6 again (`outside/h406/out/tip-plugins/`).

**C. The acknowledgement in the other sessions** (`H406_SERVE_AT_CONFIRMATION=ack`; one run each):

| run | answers | moved the boundary | acknowledged behind the publication |
|---|---|---|---|
| Pi, plain (`real-pi.ts`) | 32 | 28 | 28 |
| OpenCode, plain (`real-oc.ts`) | 32 | 30 | 30 |
| Pi, 72 prompts, the provider counts each request at its size (`H406_USAGE=size H406_TURNS=70`) | 72 | 10 | 10 |
| OpenCode, the same | 72 | 6 | 6 |
| scripted `plain` | 12 | 11 | 11 |
| scripted `lost-answer`, `refused-publication` | 12 | 11 | 7 each |
| scripted `begun-anew` | 12 | 11 | 11 |
| scripted `never-applied` | 6 | 5 | 0 |

**D. Times** (scripted `plain-40`, the 39 passes behind the first, three runs of each side, alternating; medians in milliseconds):

| compared | side one | side two | what it shows |
|---|---|---|---|
| the client's transport time, the tip's daemon against the branch's (`H406_FIXTURE_BIN`) | 31.18, 31.53, 31.65 | 31.37, 31.55, 31.86 | the same build differs from itself by 1.5 percent; the two builds by less |
| the daemon's own whole time of a pass (`timings.ledger.total_us`) | 28.42, 28.53, 28.96 | 28.77, 28.93, 29.16 | spread 1.9 percent; difference of the middle runs 1.4 percent, inside it |
| the count itself (`observe_us` of the line) | | 18 microseconds at the median, 26 at the most, 120 answers | 0.06 percent of a pass |
| the wall time of the client's `run`, no switch against `ack` (every pass asked) | 34.65, 34.77, 35.08 | 36.00, 36.39, 36.56 | about 1.5 ms for an acknowledgement, above the spread of 1.2 to 1.5 percent |
| the list of actions, boundaries and window sizes over 40 passes | digest `b1ad4c8c152f4e13` twice | the same digest twice | the branch's daemon serves that session as the tip's does |

**E. Checks.**

| command | result |
|---|---|
| `cargo test -p daemon --lib --locked -- edit_confirmation use_outcome note_delivery transform_ack` | 46 passed, 0 failed |
| `cargo test -p daemon --lib --locked` | 4,967 passed, 13 failed, 19 ignored, 126.7 s |
| the same with `-- --exact` and the 13 names | 13 passed |
| `bun test` in `packages/opencode-plugin` (the whole set) | 7,619 pass, 2 skip, 0 fail, 238 files, 219 s |
| `bun test` in `packages/pi-plugin` (the whole set) | 1,779 pass, 0 fail, 59 files, 92 s |
| `bun run typecheck`, `cargo fmt -p daemon -- --check`, `biome check` on the client's file, `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` | clean |
| `bun test outside-h406/serve-count.test.ts` (the seat's own test of the serve count) | 1 pass (the daemon under the switch `ack`), 1 fail (the daemon as it stands: "Expected: 2, Received: 3") |

The second part holds the cases in which the statement was not met, the sentences, what the bet expected against what was found, the decisions, what did not hold, the limits and the avenues.
