OUTSIDE explore: a prototype in which the user's own word moves her typed rule to the project in one commit and keeps her name, against the README's road that stores the rule twice with no author

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h424 (explore, system; statement O2.5). Build: the branch `eid-outside/eid-1/outside-h424-system`, the prototype at `60dd9bdb3c` with its later cells at `8088e288e3`, cut from the default branch's tip `0193cd9012`; debug, host x86_64. The tip's side of the comparison is the request `OUTSIDE-explore-typed-rule-shared-names-nobody`; when I filed that one I had only a sketch, and this is the sketch built.

**The idea.** Who wrote a row, who reads it and whom it applies to are taken from the route, all three (`write_row`, `crates/daemon/src/memory_capture.rs`), so a rule that a named person types is hers alone, and the only way to the project is to type it again with the name taken out, which loses the name. The built system holds every part of a better way: capture's own functions that write a statement record and admit a memory on it (`accept_statement`, `admit_capture`), the person's own word as the daemon already tells it for her marks (the taint class `user_inferred`), and the commit that takes several changes whole. So one operation, `share_decision`, writes the two rows again under the project's scope with her name as `author` and no `applies_to`, and retires her own two, in one commit.

**The run.** `cargo test --locked -p daemon --lib outside_h424 -- --nocapture --test-threads=1`, 2 passed in 0.55 s, on the daemon's own capture rig (`Rig` of `principal_capture_tests.rs`; the extraction is scripted, no model runs). Alice has typed the repository's example rule under her name; then, word for word:

    H424 share | bob's word | invalid:not_found
    H424 share | a word that names nobody | invalid:not_found
    H424 share | her agent's commit | invalid:admission_policy
    H424 share | her own word | available
    H424 share | behind her own word | stored | memory under the project's scope, author=Some("alice") applies_to=None
    H424 share | behind her own word | stored | user-statements under the project's scope, author=Some("alice") applies_to=None
    H424 share | behind her own word | block of alice-3 (alice) | 1 line(s): ["User stated: Write my hand-off notes in French and address them to Alice."]
    H424 share | behind her own word | block of bob-2 (bob) | 1 line(s): ["User stated: Write my hand-off notes in French and address them to Alice."]
    H424 share | behind her own word | block of plain-2 (no name) | 1 line(s): ["User stated: Write my hand-off notes in French and address them to Alice."]
    H424 share | her own word, again | invalid:not_found
    H424 share | her own word | available          (the same key: answered from the receipt, the tip did not move)
    H424 share | her word on the project's statement | invalid:admission_policy
    H424 share | her word on her agent's note | invalid:admission_policy
    H424 share | typed again under her name, behind the share | rows that hold the rule: 4; lines in her block: 2
    H424 share | her word on a statement that she rejected | invalid:admission_policy

The six refusals wrote nothing (the store's tip did not move); the last of them is of a second rule of hers that she had taken out by her own mark (`3f442540f9`). The line before it is a limit and no fault of the share: where the model reads her later typing of the same sentence as a new statement (the test's model does), the rule stands twice again, since a repeat is judged by her own records, as at the tip for any rule of the project that a named person types.

**The same through the gateway**, on the fixture daemon's process with the test in the capture's model's place (`77b94eb14b`; `cargo test --locked -p daemon --test portable_gateway outside_h424_a_typed -- --nocapture --test-threads=1`, 1 passed in 34.6 s). Bindings of version 2 for alice and for bob and one of version 1 for bob; a Find's results as key@revision with the three stored values:

    H424 gateway | t.2 the same sentence typed with the name taken out | alice-v2 | find complete [mem_d1bb...@1 scope="workspace" author=- applies_to=-; mem_82dc...@1 scope="principal" author="alice" applies_to="alice"] | read []
    H424 gateway | t.2 the same sentence typed with the name taken out | bob-v2 | find complete [mem_d1bb...@1 scope="workspace" author=- applies_to=-] | read []
    H424 act | s.2 alice's own word shares it | available
    H424 gateway | s.2 | alice-v2 | find complete [mem_bf1c...@1 scope="workspace" author="alice" applies_to=-] | read [mem_3472...@1: missing]
    H424 gateway | s.2 | bob-v2 | find complete [mem_bf1c...@1 scope="workspace" author="alice" applies_to=-] | read [mem_3472...@1: missing]
    H424 gateway | s.2 | bob-v1 | find complete [mem_bf1c...@1 scope=- author=- applies_to=-] | read [mem_3472...@1: missing]

So a host of a second person reads, under version 2, who made the statement: `author="alice"` behind her own word, and no author behind the README's road. (The ids are cut here; the run prints them whole.)

**The comparison** (the left column is the tip's run of the other request):

| | the README's road at the tip: typed again with the name taken out | `share_decision` |
|---|---|---|
| acts of the person | take the name out of the user file, open a new session (or `/reload`), type the sentence again, put the name back | one word |
| a model reads the sentence again | yes, and can store other words or nothing | no |
| stored rows that hold the rule | 4: two of hers, two of the project's | 2, both the project's; her two are retired |
| `author` of the project's memory | none | alice |
| `applies_to` of the project's memory | none | none |
| what a version 2 binding of bob's reads of it | `scope="workspace" author=- applies_to=-` | `scope="workspace" author="alice" applies_to=-` |
| records that alice's own version 2 binding finds | 2 | 1 |
| lines of the rule in her next block | 2 | 1 |
| lines in bob's and in a nameless session's block | 1 | 1 |
| what bob's agent is told of whose statement it is | `User stated:` | `User stated:` (unchanged, see below) |
| who can do it | whoever types in a session that names nobody | the person whose statement it is, by her own word; not her agent, not another person |

**The size.** `crates/daemon/src/memory_capture.rs` +103 (`share_statement`), `crates/daemon/src/kernel_routes/commit.rs` +29 (the operation, its place among the operator's orders and the reserved ids, its arm), `docs/host-wire-protocol.md` +1 paragraph, and its test. `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` and `cargo fmt --all --check`: clean. `cargo test --locked -p daemon --test principal_records`: 22 passed. The daemon's whole package, `cargo nextest run --profile ci -p daemon --all-features --locked`: 8,294 tests run, 8,294 passed, 111 skipped.

**What it must not do, and what the run holds of it.** Move another reader's row (bob, a nameless route: `not_found`, as an id never written); let an agent widen its user's statement (`admission_policy`); move what is no statement of her own (the project's statement, a note that her agent keeps for her: `admission_policy`); take effect twice (a repeat under another key finds no row of hers; under the same key it is the receipt's answer); leave the person with two lines (1 of 1). A statement that she rejected is not moved (`admission_policy`). Not run: a statement that is contested or labeled by another road, an archived project, a route with memory off; by my reading of `handle_kernel_commit` its own checks ahead of every operation refuse the last two, and I did not run them.

**What is not built, each a thing the lead would have to weigh.**

1. The command that a person types. The operation has no caller in either plugin: `/eidnara-memory-mark` would carry it, with its question before the act, since this is the one place where a personal rule becomes everybody's.
2. The block's line. Bob's agent is still told `User stated:` with no word of whose statement it is. The row now holds the name that a line could say; the line is `principal_marked` in `crates/daemon/src/canonical_memory.rs`, which knows no reader and whose text the block's digest and capture's reading of a statement line cover, so I did not touch it. Seat h271 prototyped the same for the list and the search.
3. Evidence. The new memory names its message's anchor and cites no evidence again; with source capture on, a faithful copy has to cite what the project's readers may cite (seat h384's ground).
4. The way back, from the project's rule to hers alone, is not built; a named person's correction of the project's rule is already kept for her alone at the tip.
5. The operation's name and its place on the wire are a prototype's: the wire document's paragraph is on the branch so that the diff is whole, and no TypeScript peer knows the operation.

**Limits.** One rule, one project, three readers, the extraction scripted; no harness and no model in front of the daemon. The measured thing is what the store and the next block hold.

**Where it stands.** `crates/daemon/src/memory_capture.rs`: `share_statement`, beside `record_statement` and `retire_statement`. `crates/daemon/src/kernel_routes/commit.rs`: `Operation::ShareDecision` and its arm in `apply`. Test: `outside_h424_a_persons_own_word_shares_her_typed_rule_and_keeps_her_name` in `crates/daemon/src/principal_capture_tests.rs`.

**Record.** `~/research/outside/runs/prototype-share-typed-rule.txt`, `prototype-gateway-typed-rule-and-notes.txt`.
