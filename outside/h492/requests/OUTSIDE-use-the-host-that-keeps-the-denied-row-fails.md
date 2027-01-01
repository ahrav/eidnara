OUTSIDE use: on the README's road for a program, the host that keeps the contract's row for an `end` answered `denied` fails version 2's files on `end`, in words that name the program as the party at fault; the host that leaves its gateway running there is the only one that reads `passed: true`

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h492 (use, ergonomics; O2.4), host x86_64 Linux, the default branch at 80417dae2d, the same rig as the request `OUTSIDE-use-read-held-behind-a-binding-end` (a TypeScript filter in a gateway's place through `ThroughProgram`, the 84 files of `fixtures-version-2`, a debug build of that commit with a development payload, and the suite's scripted provider).

**The rule.** `docs/portable-contract.md`, "The caller's action for each word", row `denied`: "For an `end`: it ended nothing. Where the binding it was to end still stands, end that binding's gateway." It is the one act that takes a grant back where the `end` did not, so it is the host's half of O2.4 for a binding of version 1, for one whose Bind listed no `end`, and for a wrong handle.

**What I ran.** The same filter with nothing planted, in three readings of that row (`H492_KEEPS`): 0, it leaves its gateway running behind every answer to an `end`; 2, it ends its gateway behind an `end` that named its own handle and answered anything but `ended`, unless it already holds `ended` for its whole binding, which is the narrowest reading of "still stands"; 1, it ends its gateway behind every answer to an `end` but `ended` once it is bound, as the contract crate's own `Client::end` does ("the contract has the host end the gateway, and the client does: at a `denied`, at a refusal ...", `crates/portable-contract/src/client.rs`).

**What I saw**, one run each:

| reading of the row | provider | passed | failed | not served | `report.passed` | the failed files, their steps and the reasons as printed |
| --- | --- | --- | --- | --- | --- | --- |
| 0, never ends its gateway | real build | 59 | 0 | 25 | true | none |
| 0 | scripted | 84 | 0 | 0 | true | none |
| `env` in the program's place (the repository's own stand-in in `portable_build.rs`) | real build | 59 | 0 | 25 | true | none |
| 2, narrowest | real build | 58 | 1 | 25 | false | `end-denied` step 12 "the program failed: the client's program wrote no answer line" |
| 2 | scripted | 83 | 1 | 0 | false | the same file, step and words |
| 1, as `Client::end` | real build | 56 | 3 | 25 | false | `end-denied` step 12 and `end-of-a-binding` step 16, each "the program failed: the client's program wrote no answer line"; `end-of-an-alias` step 15 "the Read answers unavailable, not Content" |
| 1 | scripted | 81 | 3 | 0 | false | the same three files, steps and words |

In `end-denied.json` step 11 sends an `end` to `h`, whose binding is of version 1, and expects `denied`; the binding stands, so the host that keeps the row ends that gateway, and step 12, the next `end` on `h`, has no gateway to go to. Every later step of `h` would fail the same way.

**Why this is a finding of the seat.** A developer who keeps the rule reads one to three failed files and `passed: false`, and two of the three texts open "the program failed: ", the opening by which the form "names its party" (the `ThroughProgram` page). A developer whose host breaks the rule reads a clean report. The one place that says so is a bullet in the rustdoc of `ThroughProgram` ("A program whose client ends its gateway there, as the contract crate's does behind every answer to an `end` it sends but `ended`, fails them with no fault of its own"); the README, which gives the road, says "within the limits that its page lists" and names no file, and the report says nothing. So on this road the files about `end` cannot show that a host keeps the row, and they count it as a failure where it does. With the planted hosts of the other request it compounds. Under reading 0, `end-of-an-alias.json` catches nine of the twelve planted hosts at its steps 17 to 19. Under reading 1 it fails at step 15 with "the Read answers unavailable, not Content" for every host, planted or not, so it shows none of them, and the plants on an alias's `end` are then caught by `shared-case-3-fresh-run-behind-an-end.json` alone (for example `stale-on-denied-read` under reading 1, on the real build: `end-denied` 12, `end-of-a-binding` 16 and `end-of-an-alias` 15 as the unplanted host, and `shared-case-3-fresh-run-behind-an-end` 13). `read-cache-behind-binding-end` under reading 1 fails the unplanted host's three files at the same steps, in the same words, and nothing more.

The repository's own runs do not meet it: `version_2s_cases_give_the_same_results_through_a_program_on_a_real_build` puts `env` in the program's place, which keeps no rule, and leaves `end-of-a-binding` and `end-of-an-alias` out for a timing reason; `ThroughClient`, which holds the contract crate's client, "carries version 1's cases alone" (README).

**Where it stands.** `crates/portable-conformance/src/through_program.rs` (`answer_line`, the text "the client's program wrote no answer line", and the page's limits), the three files in `crates/portable-conformance/fixtures-version-2`, and the README's paragraph that opens "A client that is a program, in any language, runs through `ThroughProgram`".

**What I would change**, smallest first:

1. The README names the three files where it gives the road, with the reason in one sentence, so that the developer meets it before the first run.
2. The form knows which steps were an `end` that the wrapped provider answered with another word than `ended`. Where the program then writes no line for a later step of that gateway, its text can say so, for example "the client's program wrote no answer line; it may have ended its gateway behind the `end` of step 11, which answered `denied`, as the contract has a host do", and leave out "the program failed: ".
3. A way for the files to hold a host to the row instead of against it: a step, or a mark on an `end` step, that says "the gateway may end here", behind which the form takes the program's end as the expected act and lets the provider's gateway stand for the file's later steps. This is a design of its own and no prototype of mine.

No prototype is on the branch for this request; the measurement files are there under `outside/h492/`.

**Limits.** One run for each row on this host. The three readings are mine; I did not run the contract crate's `Client` itself through the files, since the repository's only program over it, the example `client_filter`, serves version 1 alone and refuses an `end` itself. The first run of reading 1 ended the gateway also ahead of Bind and failed `end-denied` at step 5; the table holds the corrected filter, which ends nothing ahead of Bind.

**Added 02:15 UTC: a prototype after all, and its runs.** The third change above needed a design; a smaller one does the work and stands on the branch `eid-outside/eid-1/outside-h492-ergonomics`, as two commits behind the seat's first three.

- `b04f80371e`, the failing test (`crates/portable-conformance/tests/through_program.rs`): a shell program of 13 lines that relays each line and ends behind an `end` whose answer is not `ended` is held to the results of the run at the interface over `end-denied.json`, `end-of-an-alias.json` and `end-of-a-binding.json`, on the scripted provider. At this commit all three fail with "the program failed: the client's program wrote no answer line" (steps 5, 15 and 18; the shell program ends also ahead of Bind, and the branch's `end-of-a-binding.json` holds two steps more).
- `4ec7775bb5`, the change (`crates/portable-conformance/src/through_program.rs`, its page, and one sentence of the README's paragraph on a client's program). The form marks a program whose last answer was an `end` with another word than `ended`. Where such a program has ended, with whatever status, by the time it is to answer the next line of its gateway, the form starts it anew and writes the line once more: the wrapped provider's gateway stands, so the three files still hold a provider to "none of these ends anything". Such an end fails no `close` and no end of its case; a failure of the far end stays the step's; a `close` still closes the provider's gateway that the first program bound, which a second test holds (without the form's record of the first program's line, its second Bind answers "expected Bound { version: None, retention: {}, unsupported: [] }, it is AlreadyBound"). A program that ends its gateway and runs on still fails the first step that its own `unavailable` answers, and the page and the README say so. So the rule for a program on this road becomes: where your host ends its gateway behind such an `end`, end the program with it.

What the filter reads with the changed form (the rig built again at that commit; `H492_LEAVES=1` makes the host end with its gateway), one run each:

| host | provider | set | passed/failed/not served |
| --- | --- | --- | --- |
| reading 1, ends with its gateway | scripted | the tip's 84 | 84/0/0, passed (was 81/3/0) |
| reading 2, ends with its gateway | scripted | the tip's 84 | 84/0/0, passed (was 83/1/0) |
| reading 1, ends with its gateway | real build | the tip's 84 | 59/0/25, passed (was 56/3/25) |
| reading 2, ends with its gateway | real build | the tip's 84 | 59/0/25, passed (was 58/1/25) |
| reading 1, ends its gateway and runs on | scripted | the tip's 84 | 82/2/0: `end-denied` 22 and `end-of-an-alias` 15, each "the Read answers unavailable, not Content" |
| reading 0, and `env` | scripted | the tip's 84 | 84/0/0 each, as before |
| reading 0 | real build | the tip's 84 | 59/0/25, as before |
| reading 1, ends with its gateway, each of the twelve plants | scripted | the tip's 84 | eleven fail (70/14, 77/7, 65/19, 68/16, 81/3, 82/2, 80/4, 82/2, 82/2, 83/1, 83/1); `read-cache-behind-binding-end` 84/0 |
| reading 1, ends with its gateway, `read-cache-behind-binding-end` | real build and scripted | the branch's 84, with the other prototype's file | 58/1/25 and 83/1/0: `end-of-a-binding` 15 "a Read answers denied exactly where its binding does not allow it" |
| reading 1, ends with its gateway, nothing planted | real build and scripted | the branch's 84 | 59/0/25 and 84/0/0, passed |

So with both prototypes the report of a host that keeps the row is clean, and the report of each of the twelve planted hosts is not.

Checks on `4ec7775bb5`, each with exit 0: `cargo +1.98 fmt --all --check`; `scripts/forbid-comment-markers.sh`; `scripts/forbid-tool-literals.sh`; `bun scripts/check-doc-anchors.ts HEAD^1`; `cargo +1.98 clippy --workspace --all-targets --all-features --locked -- -D warnings`; `RUSTDOCFLAGS="-D warnings" cargo +1.98 doc -p portable-conformance --no-deps --all-features --locked`; `cargo +1.98 nextest run --profile ci -p portable-conformance --all-features --locked` (358 tests run: 358 passed); `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_build --test portable_gateway` (489 tests run: 489 passed, 4 slow), which holds the runs of `ThroughProgram` on a real build. Not run: the rest of the workspace's tests and the TypeScript checks. A mutant of the change (the `close` asks the closed program alone) fails the second test, as quoted above.

**Limits of the prototype.** The restart drops what the program held, its store and its knowledge of its own Bind among it, so a store filled ahead of a denied `end` is empty behind it: `end-of-an-alias.json` then catches the Find stores at step 37 and no longer at 18, and `read-cache-behind-alias-end` is caught by `shared-case-3-fresh-run-behind-an-end.json` alone. A program that crashes exactly behind such an `end` is started anew with no word. I did not run the contract crate's `Client` in a program of version 2, since the repository has none: its example `client_filter` passes version 1's 51 files and 3 of version 2's 84 on the scripted provider (75 of the 81 failures read "the program failed: the client's program wrote no answer line").
