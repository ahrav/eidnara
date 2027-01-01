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
