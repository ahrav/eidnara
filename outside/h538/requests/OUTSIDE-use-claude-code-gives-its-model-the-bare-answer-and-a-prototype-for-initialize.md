OUTSIDE use: Claude Code gives its model the bare answer and at first no description of the tools; a prototype names the binding and the write's readers in the answer to `initialize`

## What I need

Nothing. This is an outside seat's finding for the lead, with a prototype on the seat's branch and no pull request.

## What I have

Seat h538 (use, usability; the source's statement O2.5; host x86_64). The store is the one of the seat's walk (`OUTSIDE-use-result-table-1`): the tip `c41e68e2b5` installed by the README's Install block, 16 records of two people, `mirel` and `tomas`, in one workspace and one mapped project. Run at 13:31 to 14:06 UTC on 1 January 2027.

**The path.** README, "In Claude Code", word for word for the second person: from the project's root, `claude mcp add eidnara --scope local --env XDG_DATA_HOME="<data root>" -- "<eidnara-host>" gateway --tools '<bind>'` with the second launch and `"principal":"tomas"`; `claude mcp get eidnara` ("Status: ✔ Connected"); `claude -p "Before I push: what does memory say about how I want pushes and commits handled?" --allowedTools "mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write"`. Claude Code 2.1.358 from npm, in a home of its own, with `ANTHROPIC_BASE_URL` at a scripted peer of the seat's on 127.0.0.1 and a made-up key (`~/research/outside/peer.ts`, `cc-env`). The peer records each request whole and answers by a fixed script: load the tools, a Find for the marker word, a Read of the first result, one line of text. No model was asked.

**What the model was given at the tip** (four requests; `rec/cc/peer-requests-run2.jsonl`, `request1.json`, `request4.json`).

| What | First request (50,599 bytes) | Fourth request (63,213 bytes) |
| --- | --- | --- |
| the three tools | by name alone, in a message "The following deferred tools are now available via ToolSearch. Their schemas are NOT loaded ..." | with their descriptions (1,787, 1,598 and 2,043 characters), after a `ToolSearch` for `select:mcp__eidnara__memory_find,...` |
| "A `put` is for the whole workspace: nothing for one user alone." | 0 | 1 |
| the blocks behind an answer ("Read each result you use", "No verification or approval stands behind the record in the store now") | | 0 and 0: the result of the Find is one string of 1,621 characters and that of the Read one of 304, the structured answer alone |
| `tomas` | 0 | 3, each a member of a record (`"author":"tomas"` twice, `"applies_to":"tomas"` once) |
| a statement of whom the server is bound for | 0 | 0 |

The Read that Tomas's model was given is Mirel's change of the project's record: `{"content":{"category":"PREFERENCE","rationale":"vexamel w2","summary":"The project default branch is trunk, as I like it."},"outcome":"content","provenance":{"author":"mirel","label":"inferred","lineage":"eidnara_memory","scope":"workspace","source_kind":"assistant"},"request_id":"call-2","revision":2}`. Whose "I" that is rests on one member, and nothing in the four requests says who the reader's user is. The README's sentence "a client decides which blocks its model is given" holds; this client gives none behind the first (seat h245 saw the same on 29 December), so what the label asks, and any word that a block could add on a write's readers, does not reach its model.

**The prototype** (`f2769ecf31` on `eid-outside/eid-1/outside-h538-usability`, cut from `c41e68e2b5`; `crates/portable-gateway/src/tools.rs`, one test in `crates/daemon/tests/portable_gateway/tools.rs`, one item in the README's list). Under a launch that binds version 2 the answer to `initialize` holds `instructions`: the launch's principal as a JSON string, what the two `scope` words mean, that a record under another name speaks of another person, and, where the binding serves `write`, whom a write is for. A launch of version 1 gets none. The same run with the prototype's gateway over the same daemon (`rec/cc/peer-requests-run4-prototype.jsonl`):

| What | Tip | Prototype |
| --- | --- | --- |
| a statement of whom the server is bound for, in the model's first request | 0 | 1 (under "# MCP Server Instructions", "## eidnara") |
| whom a `put` is for, in the model's first request | 0 | 1 |
| `tomas` in the first request | 0 | 2, both in that statement |
| bytes of the first request | 50,599 | 51,559 |

What the model got, 809 characters (`rec/cc/instructions-as-the-model-got-them.txt`):

```text
This server is bound for the principal "tomas", in one workspace. In an answer's `provenance`, the `scope` `workspace` marks a record that every principal of the workspace finds and reads, and `principal` one that this principal alone does; `author` names the principal in whose name the revision was written, and `applies_to` the one principal that the record applies to. Where `author` or `applies_to` is another name than "tomas", what the record says of "I" or "the user" is said of that principal's user, and is no wish of this server's user. The names are unverified. A `put` of `memory_write` is found and read by every principal of the workspace, and a `correct` or a `retire` of a record of the scope `workspace` changes or ends it for all of them: this server writes nothing for one principal alone.
```

**What the prototype changes beside the words, for the lead to weigh.** The tree tests that no result of the tool mode holds the launch's principal (`no_log_line_and_no_result_holds_a_handle_a_query_or_a_name`, "I5"), over two launches of version 1. The prototype keeps that test as it is and passing by giving `instructions` under version 2 alone, where every answer of a record of the binding's own already holds the principal as `author` and `applies_to`. So it narrows I5's sentence to what its test runs: under version 2 one more result, the answer to `initialize`, holds the name. A first form that named it under version 1 too failed that test (1 of 532).

**Checks at `f2769ecf31`, each run on this host.** `cargo nextest run --profile ci -p daemon -p portable-gateway --all-features --locked -E 'binary(portable_gateway) | package(portable-gateway)'`: 532 run, 532 passed. The new test alone on the tip's source: 0 passed, 1 failed (`instructions`, at the version 2 launch), so it fails at `c41e68e2b5` and passes with the change. `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings` and `cargo fmt --all -- --check`: exit 0. The tests that read the README and `bun run check:repo` are in `OUTSIDE-use-result-table-2`.

**Limits.** One harness, one run of each build, a scripted peer: no model read the text, so what a model does with it is not shown, and no wording was compared. Whether OpenCode, Codex, Gemini or Qwen give `instructions` to their model was not run. The text names the principal to whatever the harness sends its model's provider, which the launch's own registration already holds in the harness's file. The prototype adds no guard to a write; it says in words what the write does.

**Records.** Under `~/research/outside/rec/cc/`: `peer-requests-run1.jsonl` (a first run in which the peer did not yet load the tools: one request), `peer-requests-run2.jsonl`, `request1.json`, `request4.json`, `peer-requests-run3-first-prototype.jsonl` (the first form), `peer-requests-run4-prototype.jsonl`, `request1-prototype.json`, `request4-prototype.json`, `instructions-as-the-model-got-them.txt`, `claude-run1.out` to `claude-run4.out`.

**Added 14:21 UTC, a correction of my own text.** The commit was first `e5579a458b`; I amended it before any push to add three lines to the comment of the I5 test (that both of its launches bind version 1, and which test holds version 2), and it is now `f2769ecf31`. The 532 tests and clippy ran on the source of the first form, which differs in that comment alone; on the amended tree `cargo fmt --all -- --check` exits 0 and the four tests `the_answer_to_initialize_names_the_principal_of_a_version_2_binding`, `no_log_line_and_no_result_holds_a_handle_a_query_or_a_name`, `each_message_gets_the_reply_of_its_arm` and `the_listing_is_the_readmes_and_states_the_contracts_bounds` pass (4 of 4).

**Added 14:24 UTC: a second harness, which the limits above named as not run.** OpenCode 1.19.6 (the worker's own install, in a home of its own, the server registered under `mcp` of the user's `opencode.json`, which is the seat's own registration since the README gives one for Claude Code alone) against the same peer. At the tip its first request with tools (39,909 bytes) holds the three descriptions, and the result of a Find and of a Read holds the answer and the blocks behind it ("Read each result you use" once, "No verification or approval stands behind the record in the store now" twice), so OpenCode's model is given what Claude Code's is not; `tomas` stands 0 times in the first request and 3 times in the last, each as a member of a record, and no request says whom the server is bound for. With the prototype's gateway the first request with tools (40,815 bytes) holds the `instructions` inside `<mcp_instructions>`, `<server name="eidnara">`: "bound for the principal" once and `tomas` twice. So the answer to `initialize` reached the model's first request in 2 of 2 harnesses that were run (`OUTSIDE-use-result-table-2`, rows 26 to 33; `rec/cc/oc-*.json*`).

**Added 14:31 UTC, one limit more of the prototype's words.** They speak of a record under another name and say nothing of one under the binding's own. Since the `author` is the writer of the revision, a sentence of another person that this principal's agent corrected carries this principal's name (`OUTSIDE-use-a-named-launch-changes-the-workspaces-record-with-no-word`, first row), so the name tells whose revision it is and not whose sentence it was; the words do not claim more.
