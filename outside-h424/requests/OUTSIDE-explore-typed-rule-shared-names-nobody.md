OUTSIDE explore: a typed rule reaches the project only by the README's road "state it in a new session with the name taken out", and that road stores the rule twice, records nobody as the one who stated it, and tells the second person's agent "User stated:"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h424 (explore, system; statement O2.5). Build: the default branch's tip `0193cd9012`, debug, host x86_64. Test on the branch `eid-outside/eid-1/outside-h424-system` at `21e7b2b4c2`: `outside_h424_the_readmes_road_from_a_persons_typed_rule_to_the_projects` in `crates/daemon/src/principal_capture_tests.rs`, on that file's own rig (the daemon's capture and block with the extraction scripted; no model runs).

**The run.** `cargo test --locked -p daemon --lib outside_h424 -- --nocapture`, 1 passed in 0.34 s. Alice types the repository's own example rule in a session that names her; then the same sentence is typed in a session with the name taken out, which is the README's first road for sharing (Configuration: "To share one rule with another named person, state it in a new session with the name taken out, or have the agent write it with `eidnara_memory` for the project, which keeps it for search alone"). What the store holds and what the next block of each reader holds, word for word:

    H424 typed | 1 alice types the rule under her name | stored | memory under alice's scope, author=Some("alice") applies_to=Some("alice")
    H424 typed | 1 alice types the rule under her name | stored | user-statements under alice's scope, author=Some("alice") applies_to=Some("alice")
    H424 typed | 1 | block of alice-2 (alice) | 1 line(s): ["(for this user alone) User stated: Write my hand-off notes in French and address them to Alice."]
    H424 typed | 1 | block of bob-1 (bob) | 0 line(s): []
    H424 typed | 1 | block of plain-1 (no name) | 0 line(s): []
    H424 typed | 2 the same sentence typed with the name taken out | stored | memory under the project's scope, author=None applies_to=None
    H424 typed | 2 the same sentence typed with the name taken out | stored | memory under alice's scope, author=Some("alice") applies_to=Some("alice")
    H424 typed | 2 the same sentence typed with the name taken out | stored | user-statements under the project's scope, author=None applies_to=None
    H424 typed | 2 the same sentence typed with the name taken out | stored | user-statements under alice's scope, author=Some("alice") applies_to=Some("alice")
    H424 typed | 2 | block of alice-3 (alice) | 2 line(s): ["User stated: Write my hand-off notes in French and address them to Alice.", "(for this user alone) User stated: Write my hand-off notes in French and address them to Alice."]
    H424 typed | 2 | block of bob-2 (bob) | 1 line(s): ["User stated: Write my hand-off notes in French and address them to Alice."]
    H424 typed | 2 | block of plain-2 (no name) | 1 line(s): ["User stated: Write my hand-off notes in French and address them to Alice."]

**What it shows against the statement.**

1. "A memory records who made the statement": the project's copy, the only one that a second person is given, records nobody (`author=None`), in 2 of 2 rows. The road that the README names for a deliberate share is the one road on which the name is lost, because the name and the reader are one setting: a session that names alice writes for alice alone, and a session that can write for the project names nobody (`write_row` in `crates/daemon/src/memory_capture.rs` takes the scope, the author and `applies_to` from the route, all three).
2. Bob's agent is given `User stated: Write my hand-off notes in French and address them to Alice.` with no word of whose statement it is. In bob's session "the user" is bob. This is the cell of the roadmap's fourth finding of the outside run of 12 December ("one person's hand-off rule reached another person's work"), reached here on purpose and by the documented road.
3. The person holds her rule twice from then on: 2 lines of one sentence in each later block of hers, 4 stored rows. Nothing ends her own copy but her own `mark_stale`, which the README's sentence does not name. (Seat h359 saw the doubled rule in a search; here it is the block.)
4. No commit that a caller may send does better. The agent's note for the project keeps the author (`author=Some("alice")`, the request `OUTSIDE-explore-move-in-one-commit`) and is "kept for search alone": no session is given it unasked. A caller writes no row of the statement domain (`caller_domain` in `crates/daemon/src/kernel_routes/commit.rs` refuses it: "Capture alone writes the statement domain"), and a stated row takes no successor and no retirement from an agent. So of the two roads the README gives, one yields an instruction without an author and the other an author without an instruction.

**The cells in which the statement is not met:** the project's copy (who made it: unrecorded); bob's block (whose statement: unsaid); alice's block (one rule, two lines).

**What I would change.** When I filed this I had a sketch; it is built since, at `60dd9bdb3c` on the branch, and the request `OUTSIDE-explore-share-a-typed-rule` holds its run: one act of the person's own word (`share_decision` of `kernel.commit`) writes the memory and its statement record again under the project's scope with `author` kept and no `applies_to`, admits the new memory on the new record as capture's publication does, and retires the two rows of her own, in one commit. What that prototype leaves open stands there: the command that a person types, the block's line that still says `User stated:` to a second person, and the citations of her message's evidence.

**Limits.** One rule, one project, the extraction scripted to store the sentence as a lasting statement on both routes; what a model makes of the second typing is not measured, and a real second typing can be read as a repeat or reworded. The rig is the daemon's own (`Rig` of `principal_capture_tests.rs`), with no harness in front of it.

**Record.** `~/research/outside/runs/tip-typed-rule.txt`.
