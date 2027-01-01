OUTSIDE use: a host that answers a Read from what it held, behind the `end` of its whole binding, passes every case file of version 2; no file reads a pair ahead of such an `end` and again behind it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h492 (use, ergonomics; O2.4), host x86_64 Linux, the default branch at 80417dae2d. This is the part of O2.4 that issue #1622 lists under R4 as "cached context by S5, a host's duty no test shows", met from the seat of a host's developer who runs a program of their own through the README's `ThroughProgram` road ("A client that is a program, in any language, runs through `ThroughProgram` ... In the crates of the default branch it carries version 2's cases too").

**What I did.** I wrote that program as the README's block shows one (`bun run /path/to/filter.ts`): a TypeScript filter of 270 lines that starts the gateway command behind its own arguments, hands each request line on and pairs the answer by its request id (`~/research/outside/h492-filter.ts`, and `outside/h492/` on the branch below). An environment variable plants one fault of the host's duty in it. A test file of my own in the daemon crate's tests (`outside_h492.rs`, same places) runs `run_dir` over a directory of case files through `ThroughProgram`, on a real build (the daemon crate's debug `eidnara-host` with the development payload and the test seeder, as `crates/daemon/tests/portable_build.rs` starts one) or on the suite's `ScriptedProvider::optional_operations().with_write()`. The case files are the 84 of `crates/portable-conformance/fixtures-version-2` at 80417dae2d, digest `1ffab5ba3b70f6442c5d8457f391d38ae5e001725c3bfca19f8a30b00a46f4f3` by the README's `(export LC_ALL=C; sha256sum *.json) | sha256sum`.

The plant of this finding, `read-cache-behind-binding-end`: the host keeps each `content` answer of a Read by handle, source, key and revision, and once its own `end` with no `source` has answered `ended`, it answers a Read of a pair it holds from that store and sends nothing to its gateway. The contract's section "What the host holds under an ended source" forbids exactly this: "The host drops every key, revision and text it holds under the affected source or handle no later than the first of these: the answer to `end`, ...".

**What I saw**, one run each, each run with its own daemon and data root (`run.sh <label> <provider> <set> <plant> <keeps>`, which sets `H492_PROGRAM='["/usr/bin/bun","run","/home/tsw/research/outside/h492-filter.ts"]'` and starts `target/debug/deps/outside_h492-… --nocapture`):

| run | provider | files | passed | failed | not served | `report.passed` | times the plant answered |
| --- | --- | --- | --- | --- | --- | --- | --- |
| no program, at the interface | real build | 84 | 59 | 0 | 25 | true | - |
| `env` as the program (the repository's own stand-in) | real build | 84 | 59 | 0 | 25 | true | - |
| the filter, nothing planted | real build | 84 | 59 | 0 | 25 | true | - |
| the filter with `read-cache-behind-binding-end` | real build | 84 | 59 | 0 | 25 | true | 0 |
| the filter, nothing planted | scripted | 84 | 84 | 0 | 0 | true | - |
| the filter with `read-cache-behind-binding-end` | scripted | 84 | 84 | 0 | 0 | true | 0 |

So the report of the planted host is the report of the unplanted one, on both providers, and the plant never had a step to act on. The three other narrow plants of the same store are caught: a Find answered from the host's store behind an `end` of the binding fails `end-of-a-binding.json` at step 11; a Read or a Find behind an `end` of an alias fails `end-of-an-alias.json` (steps 19 and 18) and `shared-case-3-fresh-run-behind-an-end.json` (steps 13 and 11), each with "a Read answers denied exactly where its binding does not allow it" or "a source is reported denied exactly where the binding does not allow Find on it". Only the Read behind an `end` of the whole binding has no step: in `end-of-a-binding.json` gateway `g` sends one Find ahead of its `end` and no Read, and the two Reads behind the `end` name pairs that `g` never read (steps 13 and 14 of the file at 80417dae2d); `write-behind-an-end.json` reads nothing on the ended gateway.

**That the planted host does serve the text.** With two Reads added ahead of the `end` in a copy of `end-of-a-binding.json` (below), the same planted host, on the real build, answered the Read of step 15 under the ended binding's handle itself, with the record's text. From `fired.jsonl` of that run, whole:

```
{"plant":"read-cache-behind-binding-end","pid":436688,"request":{"read":{"deadline_ms":1000,"handle":"317fa92a897caa1f6f7577fdec3b74c8bb1a7c9fc438a5a8b995f534e2f6598b","key":"mem_1cb3ca50ffbe270ef3b6e75b0a334a43","request_id":"conformance-12","revision":1,"source":"memory"}},"answer":{"request_id":"conformance-12","outcome":"content","revision":1,"content":{"category":"DECISION","summary":"delta","rationale":"the memory of Bind's own workspace"},"provenance":{"source_kind":"assistant","lineage":"own","label":"inferred","scope":"workspace"}}}
```

and the suite then fails the file: `end-of-a-binding  step 15  a Read answers denied exactly where its binding does not allow it`. The copy passes at the interface, through `env` and through the unplanted filter, on the real build and on the scripted provider (1 of 1 each), and fails the planted host on both (0 of 1).

**Where it stands.** `crates/portable-conformance/fixtures-version-2/end-of-a-binding.json`, between the Find of step 8 and the `end` of step 9. The same gap holds for a provider: a gateway that kept each Read's answer by binding and served it behind the binding's `end` would pass the 84 files, and `crates/portable-conformance/tests/version_2.rs` (`each_case_of_version_2_fails_on_a_provider_with_one_planted_fault`) has no such fault in its table.

**What I would change.** Two steps in the one file, which read `own` and `in-b` on `g` ahead of its `end`, so that the two Reads that already stand behind the `end` ask for pairs the binding has read:

```
{"read": {"gateway": "g", "source": "memory", "key": {"latest": "own"}, "deadline_ms": 1000, "expect": {"outcome": "content", "memory": "own"}}},
{"read": {"gateway": "g", "source": "north", "key": {"latest": "in-b"}, "deadline_ms": 1000, "expect": {"outcome": "content", "memory": "in-b"}}},
```

and one planted fault of the provider in `version_2.rs` that names the wrong implementation, with the three rows of this file moved by two steps. The branch `eid-outside/eid-1/outside-h492-ergonomics` holds both as two commits, the failing test first; this request is amended with the commits and the checks once they are pushed.

**Limits.** One run for each row on this host; the real build is a debug build of 80417dae2d with a development payload, not an installed payload (the eight locked inputs were not needed and none was fetched). 25 of the 84 files are not served by that build (`capture`, `select`, `summarize`, `edit`, `host_references`); the scripted provider serves all 84. The program is mine: it keeps the client rule on request ids and on the deadline's own `unavailable`, and nothing else of a client was checked. A host's text that never comes back as a contract line (a prompt, a transcript) is outside what any case file can see; the result note counts that separately.

Scripts of mine that call a model: 0 calls, 0 stops, 0 sent again (the driver's note of 01:27 UTC).

**Added 01:55 UTC: the branch, the commits and the checks.** The branch `eid-outside/eid-1/outside-h492-ergonomics` is cut from 80417dae2d, the default branch's tip at the seat's start, since the checkout's own commit (ec3143933c) holds no conformance crate. It opens no pull request.

- `7eac4addcb`, the failing test. `crates/portable-conformance/tests/version_2.rs` gets the planted fault `ReadsWhatItReadAheadOfTheEnd` (the provider keeps each `content` that a Read answered, by gateway, source, key and revision, and answers a Read of such a pair with it behind an `end` of that gateway's whole binding) and the row `(Fault::ReadsWhatItReadAheadOfTheEnd, "end-of-a-binding", 15)`. At this commit `cargo +1.98 test --locked -p portable-conformance --test version_2 each_case_of_version_2_fails_on_a_provider_with_one_planted_fault` fails with `ReadsWhatItReadAheadOfTheEnd at step 15: Pass`.
- `fc2e5cde65`, the prototype. The two Reads in `end-of-a-binding.json`, and the file's three other rows moved by two steps (11 to 13, 18 to 20, 20 to 22). The same command then reads `test result: ok. 1 passed`.
- `bf90e08088`, the seat's records under `outside/h492/`; nothing there is built or run by a gate.

Checks run on `fc2e5cde65`, each with exit 0: `cargo +1.98 fmt --all --check`; `scripts/forbid-comment-markers.sh`; `scripts/forbid-tool-literals.sh`; `cargo +1.98 clippy --workspace --all-targets --all-features --locked -- -D warnings`; `cargo +1.98 nextest run --profile ci -p portable-conformance --all-features --locked` (356 tests run: 356 passed); `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_build --test portable_gateway` (489 tests run: 489 passed, 15 slow), among them `every_case_of_version_2_that_a_real_build_serves_passes_on_it`, which runs the changed file on a real build. Not run: the rest of the workspace's tests, the documentation build, the TypeScript checks, and no check of GitHub's (the workflow starts for the default branch and for pull requests alone; the head shows 0 check runs).

The repository's own client is not at fault here: `crates/portable-contract/tests/held.rs` holds `an_end_of_the_binding_withdraws_every_source_s_content` ("Fails a client that gives the content of any source behind an `end` of the binding"). The gap is in the published case files, which are what a host in another language and a provider of another maker have.

The filter's line count in this request's second paragraph was taken early: the file has 313 lines as pushed. The runs of this request were repeated with `/opt/node/line-24/bin` first on the PATH (labels `n24-` in `outside/h492/tables/runs.tsv`): the same counts in each cell.
