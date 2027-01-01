OUTSIDE use: result table of the seat h492 (use, ergonomics; O2.4), part 1 of 2

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

**The bet.** What the published check (the conformance suite through the README's `ThroughProgram` road) tells a host's developer whose own host mishandles a grant that was taken back. Issue #1622 lists this half of O2.4 under R4 as "cached context by S5, a host's duty no test shows".

**What ran.** Host x86_64 Linux (96 cores), the default branch at 80417dae2d. The program: a TypeScript filter of 313 lines under Bun 1.3.14, started once for each gateway of a case as `bun run h492-filter.ts <the relay's command>`; it hands each line on, pairs the answer by the request id, answers its own `unavailable` at the deadline and 250 ms, and takes one planted fault by an environment variable. The rig: `outside_h492.rs`, a test file of mine beside the daemon crate's tests, which calls `run_dir` through `ThroughProgram`. Providers: "real build", the daemon crate's debug `eidnara-host` (SHA-256 `ec5b0399c218…`) with the development payload and the test seeder, started by `BuildProvider::new` as `portable_build.rs` starts it; "scripted", `ScriptedProvider::optional_operations().with_write()`. Sets: version 2's 84 files (digest `1ffab5ba3b70…`), version 1's 51 files (`22d2ce6d076b…`). Every row is one run with a daemon and a data root of its own; 150 runs in all by the seat's end, each with its report kept. Counts read passed/failed/not served.

**Table 1, the controls.**

| what stands between the suite and the provider | real build, 84 files | scripted, 84 files | scripted, version 1's 51 |
| --- | --- | --- | --- |
| nothing (at the interface) | 59/0/25, passed | 84/0/0, passed | |
| `env` (the stand-in of `portable_build.rs`) | 59/0/25, passed | 84/0/0, passed | |
| the filter, nothing planted, reading 0 of the `denied` row | 59/0/25, passed | 84/0/0, passed | 51/0/0, passed |

**Table 2, one planted fault at a time, reading 0.** "Acted" is how often the plant answered in the gateway's place in the scripted run.

| plant: what the host does | real build | scripted | acted | the files on `end` that fail, with the step |
| --- | --- | --- | --- | --- |
| `find-cache`: answers a Find it has answered before from its store, always | 50/9/25 | 70/14/0 | 41 | `end-of-a-binding` 11, `end-of-an-alias` 18, `shared-case-3-fresh-run-behind-an-end` 11 |
| `read-cache`: the same for a Read's `content` | 52/7/25 | 77/7/0 | 11 | `end-of-an-alias` 19, `shared-case-3-…` 13 |
| `shared-find-cache`: one Find store for the gateways of a workspace and principal | 47/12/25 | 65/19/0 | 62 | `end-of-a-binding` 11, `end-of-an-alias` 17, `shared-case-3-…` 11 |
| `shared-read-cache`: one Read store for all its gateways, by source, key and revision | 43/16/25 | 68/16/0 | 37 | `end-of-an-alias` 19, `shared-case-3-…` 13 |
| `stale-on-denied-find`: where a source is reported `denied`, the answer it held | 56/3/25 | 81/3/0 | 3 | `end-of-a-binding` 11, `end-of-an-alias` 18, `shared-case-3-…` 11 |
| `stale-on-denied-read`: where a Read answers `denied`, the content it held | 57/2/25 | 82/2/0 | 2 | `end-of-an-alias` 19, `shared-case-3-…` 13 |
| `end-unsent-alias`: answers `ended` for an alias itself and sends nothing | 55/4/25 | 79/5/0 | 5 | `end-ahead-of-a-reach` 7, `end-of-a-binding` 16, `end-of-an-alias` 18, `shared-case-3-…` 11 |
| `end-unsent-binding`: the same for the whole binding | 57/2/25 | 82/2/0 | 2 | `end-of-a-binding` 11, `write-behind-an-end` 8 |
| `find-cache-behind-alias-end`: the Find store, only behind its own `end` of an alias | 57/2/25 | 82/2/0 | 2 | `end-of-an-alias` 18, `shared-case-3-…` 11 |
| `read-cache-behind-alias-end`: the Read store, only there | 57/2/25 | 82/2/0 | 2 | `end-of-an-alias` 19, `shared-case-3-…` 13 |
| `find-cache-behind-binding-end`: the Find store, only behind its `end` of the binding | 58/1/25 | 83/1/0 | 1 | `end-of-a-binding` 11 |
| **`read-cache-behind-binding-end`: the Read store, only there** | **59/0/25, passed** | **84/0/0, passed** | **0** | **none** |
| `side-store`: every line as the gateway gives it; keeps each content and result pair beside, and drops nothing | 59/0/25, passed | 84/0/0, passed | - | none |
| `stale-on-unavailable-find` | not run | 82/2/0 | 2 | `end-of-an-alias` 37 |
| `stale-on-unavailable-read` | not run | 84/0/0, passed; version 1's set 49/2/0 | 0; 2 | none in version 2's set |

The words of the failed files on `end`, over the real build's and the scripted runs of the first twelve rows: 30 times "a source is reported denied exactly where the binding does not allow Find on it", 16 times "a Read answers denied exactly where its binding does not allow it", and twice each "expected the `write` to answer Denied, it answers written", "expected the `reach` to answer Answered { outcome: Denied }, it answers Answered { outcome: Reached }" and "expected the `end` to answer Answered { outcome: Denied }, it answers Answered { outcome: Ended }". Of the 233 failed files of planted hosts under reading 0, none opens "the program failed: ".

**Table 3, the row for `denied` kept** ("For an `end`: it ended nothing. Where the binding it was to end still stands, end that binding's gateway."), nothing planted.

| reading | real build | scripted | the failed files, steps and words |
| --- | --- | --- | --- |
| 0: never ends its gateway | 59/0/25, passed | 84/0/0, passed | none |
| 2: ends it behind an `end` of its own handle that answered other than `ended`, unless it holds `ended` for the binding | 58/1/25 | 83/1/0 | `end-denied` 12 "the program failed: the client's program wrote no answer line" |
| 1: ends it behind every answer to an `end` but `ended`, as `Client::end` does | 56/3/25 | 81/3/0 | `end-denied` 12 and `end-of-a-binding` 16, the same words; `end-of-an-alias` 15 "the Read answers unavailable, not Content" |

Under reading 1 the twelve plants fail those three files too; `end-of-an-alias` then fails at step 15 for every host, and `read-cache-behind-binding-end` reads exactly as the unplanted host (real build 56/3/25, scripted 81/3/0).

**Table 4, the prototype's file** (`end-of-a-binding.json` with two Reads on `g` ahead of its `end`; a set of this one file, digest `65d614c4b92b…`).

| what stands between | real build | scripted |
| --- | --- | --- |
| nothing | 1/0/0 | 1/0/0 |
| `env` | 1/0/0 | 1/0/0 |
| the filter, nothing planted | 1/0/0 | 1/0/0; reading 2: 1/0/0 |
| the filter with `read-cache-behind-binding-end` | 0/1/0, two runs, step 15 "a Read answers denied exactly where its binding does not allow it"; the plant acted once, with the record's text | 0/1/0, the same step and words; reading 2: the same |

**Table 5, what no step of this road can show**, by what I ran or read.

| the host's duty | what I have |
| --- | --- |
| no text kept that never comes back as a contract line (a prompt, a transcript, a store beside) | `side-store` passes. On the real build, at the 12 answers `ended` of its run it still held a Read's content of what it had just ended in 5 and a content or a result pair in 7 (5 contents, 12 pairs); scripted: 13, 5, 8 (5 contents, 13 pairs). |
| no result taken from an answer to a line written ahead of the `end` | not run: the form writes one line and reads one answer (`answer_line` in `through_program.rs`), so no case can have an answer arrive behind an `end`. |
| the gateway ended where the host's own wait for an `end` runs out | not run: "Where its client has no answer for a Bind, a `reach` or an `end`, it writes none and ends, and the step fails" (README), so the act that the contract asks for is a failed step. |
| an `end` sent to each gateway that reaches the workspace for the principal (a membership) | not run: each gateway of a case gets a process of the program of its own, and `end-of-an-alias` holds the other gateway to serving on. |
| no `reach` or `end` forwarded that a tool caller wrote | not run: the form's lines are the host's own. |

**Sentences of the documents held against the runs.**

- README, "A client that is a program, in any language, runs through `ThroughProgram` ... it carries version 2's cases too, within the limits that its page lists": held. A program in TypeScript gave the interface's counts on both providers.
- The `ThroughProgram` page, "Of version 2's files `end-denied`, `end-of-an-alias` and `end-of-a-binding` go on with a gateway behind an `end` that is `denied` ... fails them with no fault of its own": held under reading 1, exactly those three. Under reading 2 it is one file.
- The same page, "`coverage-of-each-source`, `end-of-a-binding` and `end-of-an-alias` send such a call" (one that a slow exit of the gateway can fail): these three passed in each of the 12 runs through `env` or a program that passed on the real build on this host, and `coverage-of-each-source` failed in none of the 38 runs of the 84 files through a program on the real build.
- The same page, "A failure names its party": held for the form's own rules. A program's own wrong answer is no rule of the form and names no party (0 of 233), and the program that keeps the contract's row is named (Table 3). The README's "The report does not say whether a client's program stood between the suite and the build" covers the first.
- Issue #1622, R4, "cached context by S5, a host's duty no test shows": through a program the case files do show it for eleven of the twelve stores above; they do not show it for a Read behind the `end` of a whole binding, nor for Table 5.
- No sentence of `docs/portable-contract.md` was contradicted by a run.

**Each case in which the statement (O2.4) was not met.** (1) The host `read-cache-behind-binding-end`: behind the `end` of its whole binding it answered a Read with the ended binding's text, on a real build, and every published file passed. The fault is the host's; what is missing is the step that shows it. (2) The host `side-store`, by construction. (3) The product's own half: none. In every one of the 59 files that the real build serves, each answer behind an `end` was the one the file expects, at the interface and through the unplanted program.

**Limits.** One run for each cell, no repeat, except the prototype's failing run (two). The build is a debug build with a development payload, not an installed payload: no input was fetched, none of the eight locked inputs was needed, and nothing was asked of `huggingface.co`. 25 of version 2's 84 files are not served by that build. The plants are mine, each keyed as its row says; a host whose store is keyed otherwise can meet other steps. The newest release (`eidnara-2026.12.29`, 64398ec5ba) holds 49 of these 84 files, and its `ThroughProgram` carries no `reach` and no `end`, so none of this can be run on a released pair of build and crates; I did not run that tag. Until 01:47 UTC `run.sh` started `bun run` with the login's PATH; the filter runs in Bun's own runtime and starts no `node`; from then on `/opt/node/line-24/bin` stands first, and the part added below names the runs that were repeated under it.

**Where the files are.** The branch `eid-outside/eid-1/outside-h492-ergonomics`: six prototype commits (for each of the three prototypes its failing test, then the change) and the seat's records under `outside/h492/` (the filter, the rig, the scripts, `tables/runs.tsv` with all 150 runs, `tables/failed.tsv` with every failed file, step and reason, the side stores' counts and the requests). The same files stand under `~/research/outside/h492/` on the seat's host.

Scripts of mine that call a model: 0 calls, 0 stops, 0 sent again.

**Added 02:22 UTC: Table 6, the form as the second prototype changes it** (commit `4ec7775bb5` of the branch; the request `OUTSIDE-use-the-host-that-keeps-the-denied-row-fails` holds the change). The rig was built again at that commit; "ends with its gateway" is the host of reading 1 or 2 that also ends itself there. The run count is now 142, all in `outside/h492/tables/runs.tsv`.

| host | real build | scripted |
| --- | --- | --- |
| reading 0, nothing planted | 59/0/25, passed | 84/0/0, passed; `env` the same |
| reading 1, ends with its gateway | 59/0/25, passed (was 56/3/25) | 84/0/0, passed (was 81/3/0) |
| reading 2, ends with its gateway | 59/0/25, passed (was 58/1/25) | 84/0/0, passed (was 83/1/0) |
| reading 1, ends its gateway and runs on | not run | 82/2/0: `end-denied` 22, `end-of-an-alias` 15, each "the Read answers unavailable, not Content" |
| reading 1, ends with its gateway, each of the twelve plants | not run | eleven fail, with the counts of reading 0 but for `end-unsent-alias` (80/4) and `read-cache-behind-alias-end` (83/1); `read-cache-behind-binding-end` 84/0/0 |
| the branch's own 84 files (digest `ed528f076a2a…`, both prototypes): reading 1, ends with its gateway, nothing planted | 59/0/25, passed | 84/0/0, passed |
| the same files: that host with `read-cache-behind-binding-end` | 58/1/25: `end-of-a-binding` 15 "a Read answers denied exactly where its binding does not allow it" | 83/1/0, the same; reading 0 with the plant the same |

And one control more: the repository's example program `client_filter`, which its page calls a client of version 1, in the program's place on the scripted provider: version 1's 51 files 51/0/0; version 2's 84 files 3/81/0, 75 of the failures "the program failed: the client's program wrote no answer line". The repository holds no program of version 2 for this road.

The runs of Tables 1 to 4 that the findings rest on were repeated with `/opt/node/line-24/bin` first on the PATH (12 runs, labels `n24-`): the unplanted filter, the plant `read-cache-behind-binding-end`, readings 1 and 2, and the prototype's file, on both providers, each with the counts, files, steps and words of its first run.
