OUTSIDE explore: result table, part 2 of 2: the real harnesses, the tree's own runs, and each case against the statement

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h402 (explore, system), host x86_64 (`uname -m`), for the source's statement O3.3, its second and third parts. Part 1 has the in-process tables. Branch `eid-outside/eid-1/outside-h402-system` at `60060bdda9`, which is `343dd56b50` with two lines of the prototype tidied and no change of behavior.

### 1. What I tried, in order (rows 8 to 14)

| # | What I did | Where | What I saw |
|---|---|---|---|
| 8 | A Pi session (the SDK's agent loop, a scripted model, Eidnara's extension from the tree) over the fixture daemon; `ls` listed; the model lists a directory and its answering step asks for a memory of it; next turn a plain memory | `90e8043ec1` and later, `transient-write-pi.test.ts`, first case | refused, then applied: the end that Pi's plugin names is the end that the daemon holds |
| 9 | The same with the daemon ended (SIGKILL) while the model asks for the listing and started again before the answering step's write | prototype; the default branch's own build at `97144c3e11`; the prototype with the member left out | table 2: applied on the default branch and with the member left out, refused with the prototype |
| 10 | OpenCode 1.19.6 (`opencode serve`, the built plugin, the scripted provider) over the fixture daemon; `read` listed; the two cases of rows 8 and 9 | `3ff8549cd0`, `transient-write-opencode.test.ts`; the plugin built with the member left out; the default branch's own build | table 2 |
| 11 | A Pi session file of a thousand messages that Eidnara never saw, left behind an unanswered listing; the first pass ends at the window cap ahead of the listing | `343dd56b50`, third case of Pi's file; with the member left out; the default branch's own build | table 2 |
| 12 | The tree's own checks on the prototype | `90e8043ec1` | table 3 |
| 13 | Five files of the tree's end-to-end tests that write memories and notes in Pi and OpenCode and restart the daemon | `343dd56b50` | "18 pass, 0 fail", "Ran 21 tests across 5 files" |
| 14 | A first form of the plugin's side that looked for the served message in the host's array behind a failed pass | the session client's tests | two of the tree's tests on the ids that a failed pass reads failed; taken out |

### 2. The answering step's write in a real harness

Each cell: the memory tool's answer to the write that the first answer to a listed tool's result makes, and the count of runs.

| Harness, case | Default branch's build `97144c3e11` | Prototype's daemon, plugin names nothing (the member left out) | Prototype (`90e8043ec1` to `60060bdda9`, one behavior; the last run of each cell on `60060bdda9`) |
|---|---|---|---|
| Pi, the daemon up throughout | refused (2) | refused (2) | refused (8); the next turn's plain write applied (8) |
| Pi, the pass of the request found no daemon | applied, `mem_de752c53...`, `mem_8a1b9a64...` (2) | applied, `mem_52cf1aec...`, `mem_0a3a6b24...` (2) | refused (8) |
| Pi, a long session, the listing behind the window | applied, `mem_e21c072d...` (1) | applied, `mem_03ac1598...` (1) | refused (4) |
| OpenCode 1.19.6, the daemon up throughout | refused (1) | refused (1) | refused (6); the next turn's plain write applied (6) |
| OpenCode 1.19.6, the pass found no daemon | applied, `mem_9a1874b7...` (1) | applied, `mem_620f2604...` (1) | refused (4) |

Each applied memory's text is the marked name out of the listed tool's result ("The directory holds zq402-amber-lantern.", "The cellar holds zq402-amber-lantern."). Commands, in `packages/e2e-tests` after `bun run build`, the shared-memory addon and the fixture daemon: `bun test tests/transient-write-pi.test.ts` ("3 pass, 0 fail, 13 expect() calls"), `bun test tests/transient-write-opencode.test.ts` ("2 pass, 0 fail, 6 expect() calls"); on the default branch the probes `~/research/outside/probes/h402-tip-probe.test.ts` ("1 pass, 1 fail"), then `h402-tip-probe-pi.test.ts` and `h402-tip-probe-opencode.test.ts` ("2 pass, 3 fail", `OUTSIDE-explore-real-harness-default-branch`). Records under `~/research/outside/runs/`: `e2e-pi-default-branch-97144c3e11.buntest.log`, `e2e-pi-and-opencode-default-branch-97144c3e11.buntest.log`, `e2e-pi-member-left-out.buntest.log`, `e2e-pi-member-left-out-three-cases.buntest.log`, `e2e-opencode-member-left-out.buntest.log`, `e2e-pi-prototype-three-cases.buntest.log`, `e2e-pi-and-opencode-prototype.buntest.log`, `e2e-pi-and-opencode-head-60060bdda9.buntest.log` ("5 pass, 0 fail").

### 3. The tree's own runs

| Run | On | Result |
|---|---|---|
| `cargo nextest run --profile ci -p daemon -p memory-store --lib --locked` | `90e8043ec1`, and again on `60060bdda9` | "5395 tests run: 5395 passed (4 slow), 20 skipped", both times |
| `cargo clippy -p daemon -p memory-store --all-targets --all-features --locked -- -D warnings` | `90e8043ec1`, `60060bdda9` | exit 0 |
| `cargo fmt --all -- --check` | `90e8043ec1`, `60060bdda9` | exit 0 |
| `bun test` in `packages/opencode-plugin` | `90e8043ec1` | "Ran 7628 tests across 239 files", 0 fail, 2 skip |
| `bun test` in `packages/pi-plugin` | `90e8043ec1` | "Ran 1778 tests across 59 files", 0 fail |
| `bun test` in `packages/cli` | `90e8043ec1` | "Ran 1053 tests across 47 files", 0 fail |
| typecheck and lint of `opencode-plugin`, `pi-plugin`, `e2e-tests` | `90e8043ec1`, `343dd56b50` for `e2e-tests` | exit 0 |
| `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`, `bun scripts/check-doc-anchors.ts 97144c3e11` | `90e8043ec1` | exit 0 ("doc anchors: no citation fails") |
| GitHub's checks | `90e8043ec1` | no check run listed (read once, 05:50 UTC) |

Not run: the whole workspace's tests and clippy, the other end-to-end files, `bun run check:repo` as one command (its parts for the three packages that changed were run), the plugin bundle smokes.

### 4. Each case in which the statement was not met

On the default branch, each a retention that the person's configuration rules out and that was not rejected before capture (the statement's third part):

| # | Case | Shown by |
|---|---|---|
| 1 | The step that answers a listed tool's result writes a memory or a note, and no pass of its request reached the daemon: 28 of 32 beginnings | part 1, table 2; the words in 5 places, table 3 |
| 2 | The same where the window of the pass ended ahead of the array's end: 32 of 32 beginnings | part 1, tables 2 and 3 |
| 3 | In a real Pi session, the daemon away for one pass: the memory is applied | table 2, the default branch's own build |
| 4 | In a real OpenCode, the same | table 2, the default branch's own build |
| 5 | In a real Pi session, a long session opened behind an unanswered listing: the memory is applied | table 2, the default branch's own build |

For the statement's second part ("a path that needs persistence reports unsupported use"), the other way round: the default branch refuses 4 of 218 writes that stand in no answer, behind a wait that went stale; the prototype refuses 18 or 79 (part 1, table 4).

With the prototype none of the five is left: 0 of 96 in process, and refused in each real-harness case that I ran.

### 5. Each sentence of the documents that a run contradicts

| Sentence | Where | The run |
|---|---|---|
| "answer first, then make the write in a later turn and leave out everything the result said" (the refusal's own advice) | `REFUSED_WRITE`, `crates/daemon/src/transient.rs`; the plugins' `MEMORY_STATE_GUIDANCE` | `[(Whole, CallsListed), (Whole, Says)] then Not`: the answer was given, and the later turn's write is refused in the same words while no pass reaches the daemon (part 1, table 2, the default branch's 4) |

No other: the five cases of table 4 are what the README ("but Eidnara can take one where it has not seen the result yet or where later messages already followed it") and Section 7.21 ("A result that no committed pass has shown the daemon refuses nothing") say. On the branch both sentences are changed to what the prototype does.

### 6. Where the records stand

On the branch: the tests (`crates/daemon/src/outside_h402_tests.rs`, `packages/opencode-plugin/src/shared/request-shown.test.ts`, the two files under `packages/e2e-tests/tests/`), and under `outside/h402/` the requests as they stand, the reference, the probe of the default branch and the short records. On this host: `~/research/outside/` (the whole logs under `runs/`).
