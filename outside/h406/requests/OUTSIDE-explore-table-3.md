OUTSIDE explore: the result table, part 3: the runs made behind the lead's answers of 06:50

## What I need

Nothing. This is an outside seat's result table for the lead. It holds only what parts 1 and 2 did not hold when the lead took them.

## What I have

Seat h406 (explore, system; O5.3). Branch `eid-outside/eid-1/outside-h406-system` at `246b39c7db` and behind; host, builds and commands as in `OUTSIDE-explore-table-1`. At `41c79b5172` the plugin's look at Pi's request compares the whole first message in place of one string in it; the runs of blocks F and G that touch Pi were made again there, with the same counts (the figures below are of that commit where the two differ in a run's chance, as in the number of answers that moved the boundary).

**F. The word from Pi's last hook ahead of the request** (`OUTSIDE-explore-word-from-the-last-hook`). `review.use_outcome` for the seeded memory behind each of the eight Pi sessions of part 1, block B; two runs of the fourth column with the same counts.

| session | requests that held the memory | the tip's daemon | acknowledgement behind the publication (`667b6b62ab`) | acknowledgement from `context_with_system` (`246b39c7db`) | the next request's word alone (`246b39c7db`) | right |
|---|---|---|---|---|---|---|
| two prompts | 2 of 2 | 1 | 1 | 1 | 1 | 1 |
| three prompts | 3 of 3 | 2 | 2 | 2 | 2 | 2 |
| one prompt | 1 of 1 | 3 | 3 | 3 | 2 | 3 |
| a second extension undoes the plugin's array | 0 of 2 | 4 | 4 | 3 | 2 | 3 |
| window 20,000 tokens, first prompt 30,000 bytes | 2 of 2 | 5 | 5 | 4 | 3 | 4 |
| 40,000 bytes | 1 of 2 | 6 | 6 | 5 | 3 | 5 |
| 50,000 bytes | 0 of 2 | 7 | 6 | 5 | 3 | 5 |
| 60,000 bytes | 0 of 2 | 8 | 6 | 5 | 3 | 5 |

OpenCode at `246b39c7db`, the acknowledgement behind the publication as before: 1, 2, 3, 4, 4, 4 with 6 acknowledgements in 11 requests, where 4 is right and the tip says 6.

**G. Other runs at `246b39c7db`.**

| run | command | what was seen |
|---|---|---|
| a probe extension in Pi's test session, two prompts | `bun <scratch>/probe-hook.ts` (the file stands on the branch as `outside/h406/out/probe-hook.ts.txt`) | `{"context":2,"context_with_system":2,"before_provider_headers":2,"after_provider_response":2}`; `before_provider_request` did not fire with the faux provider |
| a real Pi process, 32 prompts, the acknowledgement from the hook | `H406_SERVE_AT_CONFIRMATION=ack ... real-pi.ts` | 32 answers, 29 moved the boundary, 29 acknowledged, 31 of 31 named by the next request, 32 of 32 passes applied |
| the same with three restarts | `H406_RESTART_AT=8,16,24 H406_SERVE_AT_CONFIRMATION=ack ... real-pi.ts` | 28 moved, 28 acknowledged, 28 of 31 named |
| the same with 48 tool calls (`41c79b5172`) | `H406_TOOLS=3 H406_TURNS=16 H406_SERVE_AT_CONFIRMATION=ack ... real-pi.ts` | 66 answers, 32 moved, 32 acknowledged, 65 of 65 named |
| the scripted cases, no switch | `bun outside-h406/scripted.ts plain lost-answer refused-publication edit-during-pass grown-in-place begun-anew nothing-retained never-applied many-sessions-70` | the counts of part 1, block A, unchanged |
| the scripted cases with `ack` | `H406_SERVE_AT_CONFIRMATION=ack ... scripted.ts plain lost-answer begun-anew` | 11, 7 and 11 acknowledged, as in part 1, block C |
| the seat's test of the serve count, now with the undone session as its fourth | `bun test outside-h406/serve-count.test.ts` | 1 pass (the daemon under `ack`), 1 fail (the daemon as it stands: "Expected: 2, Received: 4") |
| the whole test set of Pi's plugin | `bun test` in `packages/pi-plugin` | 1,779 pass, 0 fail, 59 files |
| the whole test set of OpenCode's plugin | `bun test` in `packages/opencode-plugin` | 7,619 pass, 2 skip, 0 fail, 238 files |
| `bun run typecheck`; `biome check` on the three changed files | | clean |
| the smoke run that `packages/opencode-plugin/AGENTS.md` asks for behind a change of the bundle | `bun run --cwd packages/opencode-plugin smoke` at `e1e785829a` | "smoke-sidebar: all checks passed" |

**H. Rows that parts 1 and 2 gained behind 06:50 by an edit of their files**, in case the lead's copy is older: the whole test sets of the two plugins in block E of part 1 (7,619 and 1,779, 0 fail), which stood there as 287 and 390 tests of the client alone; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings`, clean; the run of the serve counts with the pass client's file of the default branch (nothing of the branch in either process): 1 to 8 for Pi and 1 to 6 for OpenCode.

**What it changes in part 2.** The case "serves written for sessions whose requests went out without the memory" stays at 3 of 8 Pi sessions and 2 of 6 OpenCode sessions at the tip; with the prototype's last part it is 0 of 8 in Pi and 0 of 6 in OpenCode. The avenue "a word from the provider request" is taken for Pi by `context_with_system`; for OpenCode it stands.
