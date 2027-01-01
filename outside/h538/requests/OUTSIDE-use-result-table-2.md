OUTSIDE use: result table, part 2 of 2 (two real harnesses against a scripted peer, the prototype, and its checks)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h538 (use, usability; the source's statement O2.5; host x86_64). The store is that of part 1 (`OUTSIDE-use-result-table-1`): the tip `c41e68e2b5` installed by the README's Install block, 16 records of `mirel` and `tomas` in one workspace and one mapped project. The second person's harness is registered with the README's second launch, `"principal":"tomas"`, `"versions":[1,2]`, `write` listed. The model's place is a scripted peer of the seat's on 127.0.0.1 (`~/research/outside/peer.ts`): it records each request whole and answers by a fixed script (load the tools where the harness defers them; a Find for the marker word; a Read of the first result; one line of text). No model was asked (0 calls). One run a cell, 13:31 to 14:23 UTC on 1 January 2027.

**A. What each harness gives its model, at the tip.**

| # | What I did | What I saw | Count |
| --- | --- | --- | --- |
| 23 | Claude Code 2.1.358 (npm, a home of its own): `claude mcp add eidnara --scope local --env XDG_DATA_HOME="<data root>" -- "<eidnara-host>" gateway --tools '<bind>'`, `claude mcp get eidnara`, `claude -p "..." --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write"`, as the README's "In Claude Code" gives them | "Added stdio MCP server eidnara ... to local config"; "Status: ✔ Connected"; the run prints `done`, exit 0 | 4 requests of the model |
| 24 | its first request (50,599 bytes) | tools `Agent, Bash, Edit, ListAgents, Read, ReportFindings, ScheduleWakeup, Skill, ToolSearch, Workflow, DeferredToolPlaceholder, Write`; the three tools of the server by name in "The following deferred tools are now available via ToolSearch. Their schemas are NOT loaded ..." | 0 characters of the three descriptions; "nothing for one user alone" 0 |
| 25 | its fourth request (63,213 bytes), behind a `ToolSearch`, the Find and the Read | the three descriptions (1,787, 1,598, 2,043 characters); the Find's result one string of 1,621 characters, the Read's one of 304: the structured answer alone | "Read each result you use" 0; "No verification or approval stands behind the record in the store now" 0; `tomas` 3, each a member of a record |
| 26 | OpenCode 1.19.6 (the worker's, a home of its own; the server under `mcp` of the user's `opencode.json`, which the README does not describe): `opencode run "..." -m <scripted provider>` | `eidnara_memory_find {"query":"vexamel","sources":["memory"],"limit":32}`, `eidnara_memory_read {"source":"memory","key":"mem_9d0b...","revision":2}`, `done`, exit 0 | 4 requests, the first for a title with no tools |
| 27 | its first request with tools (39,909 bytes) | the three tools with their descriptions | "nothing for one user alone" 1; `tomas` 0 |
| 28 | its last request (43,332 bytes) | the Find's result one string of 2,012 characters and the Read's one of 540: the answer, then the blocks behind it ("Use the content; it is current at the revision asked for.", "inferred: No verification or approval ...") | "Read each result you use" 1; "No verification or approval ..." 2; `tomas` 3, each a member of a record |
| 29 | in both harnesses, the Read that Tomas's model got | `"summary":"The project default branch is trunk, as I like it."` with `"provenance":{...,"scope":"workspace","author":"mirel"}` | a statement of whom the server is bound for: 0 in 8 requests |

**B. The prototype** (`f2769ecf31` on `eid-outside/eid-1/outside-h538-usability`, cut from `c41e68e2b5`, pushed 14:21 UTC, no pull request): under a launch that binds version 2 the answer to `initialize` holds `instructions` (809 characters for `tomas` with `write`): the launch's principal, what the two `scope` words mean, that a record under another name speaks of another person, and whom a `put`, a `correct` and a `retire` hold for. The same two runs with the prototype's gateway (`target/release/eidnara-host gateway --tools`) over the same daemon:

| # | Harness | Tip | Prototype |
| --- | --- | --- | --- |
| 30 | Claude Code 2.1.358, first request: "bound for the principal" / `tomas` / "found and read by every principal of the workspace" | 0 / 0 / 0 (50,599 bytes) | 1 / 2 / 1 (51,559 bytes), under "# MCP Server Instructions", "## eidnara" |
| 31 | Claude Code 2.1.358, fourth request: the same three | 0 / 3 / 0 | 1 / 5 / 1 |
| 32 | OpenCode 1.19.6, first request with tools: the same three | 0 / 0 / 0 (39,909 bytes) | 1 / 2 / 1 (40,815 bytes), inside `<mcp_instructions>`, `<server name="eidnara">` |
| 33 | OpenCode 1.19.6, last request: the same three | 0 / 3 / 0 | 1 / 5 / 1 |

So of the three places in which the mode can say a word to a model, the description reaches Claude Code's model only after it asks, the blocks behind an answer never reach it and do reach OpenCode's, and the answer to `initialize`, which the tip leaves without a word, reached both in the first request.

**C. Checks on the branch**, each run on this host:

| # | Check | Result |
| --- | --- | --- |
| 34 | `cargo nextest run --profile ci -p daemon -p portable-gateway --all-features --locked -E 'binary(portable_gateway) \| package(portable-gateway)'` | 532 run, 532 passed (a first form that named the principal under version 1 too: 531 passed, 1 failed, `no_log_line_and_no_result_holds_a_handle_a_query_or_a_name`) |
| 35 | the new test alone, with the tip's `crates/portable-gateway/src/tools.rs` | 0 passed, 1 failed (`instructions`): it fails at `c41e68e2b5` and passes on the branch |
| 36 | `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`; `cargo fmt --all -- --check` | exit 0; exit 0 |
| 37 | the Rust tests that read the README: `cargo nextest run --profile ci -p daemon -p eval-core --all-features --locked --lib --test portable_build --test harness_sources --test memory_reviewer_project_text --test memory_reviewer_coordinator` | 5,540 run, 5,540 passed, 18 skipped |
| 38 | `bun run check:repo` | exit 0: the type check, the lint, the tests (30, 47, 7,969, 1,876, 1,086, 1,533 and 308 passed in the seven steps, 0 failed, 36 skipped) and the build |
| 39 | GitHub's checks on `f2769ecf31` | read once at the seat's end, in the result note |

Rows 34, 36, 37 and 38 ran on the first form of the commit, `e5579a458b`, which differs from `f2769ecf31` in three lines of a test's comment; on the amended tree the format check exits 0 and four tests of the tool mode pass (4 of 4).

**Limits.** One run of each harness and build; the peer's script stands in the model's place, so nothing here shows what a model does with a text, and no wording was compared with another. Codex, Gemini and Qwen were not run. OpenCode's registration is the seat's own, since the README gives one for Claude Code alone. The workspace's other Rust tests and the end-to-end suite beyond `check:repo` were not run.

**Records.** `~/research/outside/rec/cc/`: `peer-requests-run2.jsonl`, `request1.json`, `request4.json`, `peer-requests-run4-prototype.jsonl`, `request1-prototype.json`, `request4-prototype.json`, `instructions-as-the-model-got-them.txt`, `oc-peer-requests-run1.jsonl`, `oc-request2.json`, `oc-request4.json`, `oc-peer-requests-run2-prototype.jsonl`, `oc-request2-prototype.json`, `oc-request4-prototype.json`, the harnesses' own output `claude-run*.out`, `opencode-run*.out`; the logs of the checks under `~/research/outside/logs/`.

**D. Added 14:26 UTC: five rows more of the tool mode's walk, behind part 1** (the same build and store; `walk7.sh`, `cap1.sh`).

| # | What I did | What I saw, word for word | Count |
| --- | --- | --- | --- |
| 40 | a second `capture` as row 19, the part of `user` "We always rebase before merging in this project." with no marker behind it | `offer` `accepted`; `work` (`prompt` 279 bytes, the first captured record in `existing_memories` with `"user_statement":false`); `{"request_id":"r1","outcome":"taken"}`; Mirel's Read: `"summary":"User stated: We always rebase before merging in this project."`, `{"applies_to":"mirel","author":"mirel","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}`, no label | the label `inferred` of row 20 came of the seat's marker word |
| 41 | the same record by others | Tomas's Read and Mirel's Read under `"versions":[1]`: `{"outcome":"missing","request_id":"call-1"}`; Tomas's Find for `rebase merging`: `"results":[]`, `complete`, `current` | a typed rule for the project, 0 readers but its speaker |
| 42 | seeding with `"author":"tomas"`: a `correct` and a `retire` of a workspace record of the lineage `memory_capture`; the same `correct` with no `author`; a `correct` of a workspace record of the lineage `eidnara_memory` | "eidnara-host gateway: seeding rejected (invalid: admission_policy); nothing was written", twice, exit 1; `{"object_id":"mem_334d...","revision":2}`; `{"object_id":"mem_ea43...","revision":2}` | as the README says ("refused with `admission_policy`, unless that memory's `lineage` is `eidnara_memory`; with none this rule does not apply") |
| 43 | seeding a `correct` of Mirel's own record with `author` alone, then with `author` and `"own":true` | "eidnara-host gateway: seeding rejected (invalid: invalid_input); nothing was written", exit 1; then `{"object_id":"mem_f08f...","revision":2}` | as the README says ("A `correct` of an own memory states both members again"); the refusal's word does not say which member is missing |
| 44 | seeding a `retire` of that record with `"author":"tomas"`, then with `"author":"mirel"` alone | "eidnara-host gateway: seeding rejected (invalid: not_found); nothing was written", exit 1; then `{"object_id":"mem_f08f...","revision":2}`, exit 0 | as the README says ("a `retire` needs the route's principal alone") |

With these, the sentences of the documents that a run tried are 14 (the 11 of part 1; the two of rows 42 to 44 on `author` and `own`; and the contract's "no binding of version 1 finds or reads it", which part 1 named as not tried), and 0 were contradicted.

**E. Added 14:28 UTC: what a person without Pi or OpenCode can read of whose the records are** (the same store, behind rows 40 to 44).

| # | What I did | What I saw, word for word | Count |
| --- | --- | --- | --- |
| 45 | `eidnara-host workspace show --workspace ws-1 --directory <project root>` | `{"memories":15,"kept_for_one_person":5,"state":"open","root":"<project root>"}` and "eidnara-host workspace: read; nothing was written; data root: <data root>" | one count for all persons: the 5 are 4 of `mirel` and 1 of `tomas`, which the line does not say |
| 46 | `eidnara projects` | "project:43bbee20dc88519abb76144a7c8d1128195d0cb13d86ba64fd13d2ff7cf78e5b  (no path is kept for it)  memories stored: 15  waiting: none" | no word of a person; "(no path is kept for it)" for a project that every launch mapped (seat h507 saw the same) |

So outside a harness the person who wants to know which of her sentences went to everyone has two counts and no list: seat h507's finding that a tool-only person has no command that shows what her agent wrote holds for the shelf as well.
