OUTSIDE use: result table, part 2: the rows after part 1, and the two prototypes, tip against prototype

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Part 1 is `OUTSIDE-use-result-table-1`. Same host (x86_64), same rig, same two people under one login. The tip is the default branch at `74b2e19ffc`; the prototype is the seat's branch `eid-outside/eid-1/outside-h393-ergonomics` at `80d8ac18a3`, built, packed and installed by the README's Install block and its update steps (payload manifest sha256 `0717f94ef0d84522...` for the tip, `62d596c0c3b4e83d...` for the prototype). No pull request is open.

### Rows of the section's sentences that part 1 left open

| # | sentence (cut) | run | verdict | what showed it |
|---|---|---|---|---|
| S3 | "... or with a `host.connection_file` that names one daemon." | KC | held | otto, with a data home of his own, was sent mira's three rules once the one user file named her daemon. What the commands then say is the finding `OUTSIDE-use-connection-file-status-names-another-data-root` |
| S5 | "... and the model that reads the messages of one is sent the stored rules of the other to compare." | N0b, N0c, N0a | held | model requests of kind `memory_capture` that held a word of the other person: 8 at mira's proxy and 7 at otto's in the runs with no name; 1 and 3 more in N2 and KC, where the store held statements under no name, which the README says are read; on the stores where every statement was captured under a name (N1 and the walks of the pair): 0 |
| S9 | "what was captured under a name is given to sessions of that name alone", for open work | N1c | held | mira's next block: `<CURRENT_WORK ...>` `mem_f7ca...: (for this user alone) User stated: Next I want to finish the parser named larkspur.`; otto's next block held no CURRENT_WORK element. In the same two blocks the NAMED_FILES lines were equal for both: the files alone cross |
| S10a | "what was captured before the names were set ... stays the project's and reaches both" | N2 | held | on the store of the no-name runs, with a name each: otto's and mira's first requests held the same four statements with no `(for this user alone)`; a rule that otto then stated under his name was not in mira's block |

Not walked by this seat: S2 (another login's OpenCode server), S11 and the OpenCode half of S12 (Pi alone in this bet), a fold in a session of an equal id (h239 ran it on 29 December).

### The two prototypes, tip against prototype

One walk, `rig/walk-proto.sh`, run once on each build, on a new data home each (`$S/st`, `$S/sq`): one data home, a name each, a Pi directory each, the same folder, both `pi --session-id standup-<tag>`. Mira states a rule and has her agent read `docs/umberfall-runbook.md`; otto opens the equal id (refused), then a session of his own, and has his agent read `docs/gravelhythe-ledger.md`; mira deletes her session of the equal id in Pi and types `/eidnara-forget`; otto types `/eidnara-forget`.

| what was read | tip `74b2e19ffc` | prototype `80d8ac18a3` |
|---|---|---|
| NAMED_FILES lines in otto's first request (he had named no file) | 1: `docs/umberfall-runbook.md (the agent used it in 1 earlier session, ...)` | 0 |
| words of mira's in otto's whole first request | 1 (`umberfall`) | 0 |
| NAMED_FILES lines in mira's next request | 2 (hers and `docs/gravelhythe-ledger.md`) | 1 (hers) |
| mira's `/eidnara-forget` behind her delete in Pi, his file of the id standing | `Eidnara knows no session of this project whose file is gone. ...` | the question for her file alone: `Pi has no file any more at:` `1. .../pi/mira/sessions/.../2026-12-31T03-05-08-430Z_standup-proto2.jsonl` |
| behind her `yes` | (no question; the word went to the model as a message) | `Deleted: 1. .../pi/mira/sessions/.../..._standup-proto2.jsonl` |
| rows of the Memory Store under the id, before and behind | 28 and 28 | 28 and 0 |
| paths of mira's Pi directory on otto's `/eidnara-forget` screen | 0 here (nothing of hers alone was deleted in this walk); 2 of 2 entries in run N1d | 0 |
| an operator's `delete-memory` of the project still takes the named file | not asked | yes: `{"joined":[],"state":"done"}`, and mira's next block held 0 lines |

A first build of the prototype (`629471a219`, data home `$S/sp`) changed the record's writer alone and showed the tip's figures for the files (1 and 2 lines): the pass handed the writer the project without the route's name. The walk found that; the commit `80d8ac18a3` hands it the route's reader, and a second test goes through that call.

### What the prototypes are (192 lines added and 23 taken out in 7 files, 122 of the added in two test files; the README: 12 added, 4 taken out)

- `packages/pi-plugin/src/opened-sessions.ts`, `commands/eidnara-forget.ts`, `index.ts` (commit `75f5df834f`): a note under `opened-pi` holds the name that its route read as; `/eidnara-forget` lists the asking reader's notes. A note without a name keeps its file name, so the notes of an earlier build stay readable and stay the project's.
- `crates/daemon/src/named_files.rs` (commits `629471a219`, `80d8ac18a3`): the use record takes its scope from the route as a captured statement does (`decision_scope`), and the pass hands the writer `SessionBinding::reader()`. The read is unchanged.
- `README.md` (commit `8d09f10fbd`): four sentences of the section (how each of two people under one login sets a name; what an equal id does where each has a Pi directory; what `eidnara_memory` writes under a name; that a new `PI_CODING_AGENT_DIR` holds no Eidnara).

### The checks, and what each ran on

| check | at the tip's source | with the prototype |
|---|---|---|
| the two new tests of `eidnara-forget.test.ts` (`bun test` of that file) | 18 pass, 2 fail (the two new ones) | 20 pass |
| `bun test` of `packages/pi-plugin` (58 files) | not run | 1763 pass, 0 fail |
| `bun run typecheck`, `bun run lint` of `packages/pi-plugin` | not run | clean |
| new test `a_file_that_a_route_of_one_name_used_is_delivered_to_that_name_alone` | fails: `left: ["docs/hers.md", "docs/his.md", "docs/shared.md"]`, `right: ["docs/hers.md", "docs/shared.md"]` | passes |
| new test `a_pass_of_a_route_that_names_a_principal_keeps_its_file_for_that_reader` | fails with the first half alone: `assertion failed: listed(Some("otto")).is_empty()` | passes |
| `cargo test --locked -p daemon --lib named_file` | not run | 89 passed |
| `cargo nextest run --profile ci -p daemon --locked` (one process a test, as CI runs it) | not run | `8078 tests run: 8078 passed (18 slow), 115 skipped`, 1,192 s |
| `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` | not run | clean |
| `cargo test --locked -p daemon --lib`, the whole suite in one process, twice | not run | 4916 passed and 20 failed, then 4920 passed and 17 failed; each failure a watchdog or a bound of a test beside the others in one process; the failed ones run alone: 20 of 20 passed, then 16 of 17, and the 17th passed alone 3 of 3 times. This host's spread for that way of running, not a figure of the change |

### Limits

Each walk once on each build, on one host; two people as one uid. The prototype's branch does not update the catalogs under `docs/properties/` that cite the changed lines, does not touch the wire document, and was not run through the workspace's other packages (`bun run check:repo`, the whole workspace's nextest): it is a prototype on an outside branch. A store that holds named-file records written by the tip keeps them as the workspace's: every reader is still given those, and only new records follow the name. The note of the NAMED_FILES element ("a message of the user") is unchanged. OpenCode was not run on the prototype.

Evidence: `research-outside/h393-two-people-section/` on the branch: `runs/tip-walk.txt`, `runs/proto-walk.txt` (the first build), `runs/proto2-walk.txt`, `runs/proto-*.txt` (the checks), `shots/tip-*.txt`, `shots/proto2-*.txt`.
