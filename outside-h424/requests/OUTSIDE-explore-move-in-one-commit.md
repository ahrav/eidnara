OUTSIDE explore: the step from "kept for one person" to "the project's" is one commit of two operations that the daemon takes whole today; a prototype makes the memory tool's revise send it, against the README's road of two calls that leaves the words twice

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h424 (explore, system; statement O2.5). Build: the default branch's tip `0193cd9012`, debug, host x86_64 (`uname -m`). Branch `eid-outside/eid-1/outside-h424-system`: the measurement `21e7b2b4c2`, the prototype `cf96c07dd1` with its correction and its run in Pi `55a5ad9d58`. No model runs in any of this.

**The idea.** Seat h405 found by hand that no act of `eidnara_memory` moves a note between "mine alone" and "the project's", and that the README's road (create with `forProject: true`, then archive the own copy) leaves two notes. The built system already holds the simpler shape: one `kernel.commit` that carries `insert_decision` for the project and `retire_decision` of the own note. The daemon takes both or neither, and no line of Rust changes. Only the plugin has to send it.

**What I ran.** `cargo test --locked -p daemon --test outside_h424_move -- --nocapture` (the daemon's routes: alice, bob, and a route that names nobody, one project), 1 passed in 0.21 s. The cells, word for word:

The README's road, two commits:

    H424 act | s1.2 alice has the same words written for the project | available
    H424 look | s1.2 | alice | s1-ours [the-project's], s1-own [one-person's]
    H424 look | s1.2 | bob | s1-ours [the-project's]
    H424 act | s1.3 alice retires her own copy | available
    H424 look | s1.3 | alice | s1-ours [the-project's]
    H424 stored | s1-ours | author=Some("alice") applies_to=None

One commit of two operations:

    H424 act | s3.2 alice sends both in one commit | available
    H424 count | s3.2 | commits written by the move: 1
    H424 look | s3.2 | alice | s3-ours [the-project's], s2-own [one-person's], s2-shared [the-project's], s1-ours [the-project's]
    H424 look | s3.2 | bob | s3-ours [the-project's], s2-shared [the-project's], s1-ours [the-project's]
    H424 look | s3.2 | nobody | s3-ours [the-project's], s2-shared [the-project's], s1-ours [the-project's]
    H424 stored | s3-ours | author=Some("alice") applies_to=None
    H424 act | s3.3 alice sends the same commit again under its key | available     (the tip did not move: nothing written)
    H424 act | s3.5 alice sends a move whose retirement names no row of hers | invalid:not_found     (the tip did not move: neither half written)

Asked from two sessions of alice at once, each with a call of its own:

    H424 act | s5.2 session 1 has the words written for the project | available
    H424 act | s5.2 session 2 has the words written for the project | available
    H424 act | s5.3 session 1 retires the own copy | available
    H424 act | s5.3 session 2 retires the own copy | invalid:not_found
    H424 act | s5.4 session 1 sends both in one commit | available
    H424 act | s5.4 session 2 sends both in one commit | invalid:not_found
    H424 count | s5 | notes of the project with the one text: 2 behind the README's road from two sessions, 1 behind the one commit from two sessions

The way back (`s4.1`, a note for herself and the retirement of the project's, in one commit) is taken too: `available`, and bob and the route that names nobody lose the note, `author=Some("alice") applies_to=Some("alice")`.

Through the gateway (`cargo test --locked -p daemon --test portable_gateway outside_h424_the_ways -- --nocapture`, 1 passed): between the README's two commits alice's binding of version 2 finds the words twice,

    H424 gateway | r.2 | alice-v2 | find complete [r-ours@1 scope="workspace" author="alice" applies_to=-; r-own@1 scope="principal" author="alice" applies_to="alice"] | ...

and behind the one commit every binding is answered one note that names its author:

    H424 gateway | m.2 | alice-v2 | find complete [m-ours@1 scope="workspace" author="alice" applies_to=-] | read [m-own@1: missing; m-ours@1: content "Quote the ticket in each commit qvx22."]
    H424 gateway | m.2 | bob-v2 | find complete [m-ours@1 scope="workspace" author="alice" applies_to=-] | read [m-own@1: missing; m-ours@1: content "Quote the ticket in each commit qvx22."]
    H424 gateway | m.2 | bob-v1 | find complete [m-ours@1 scope=- author=- applies_to=-] | read [m-own@1: missing; m-ours@1: content "Quote the ticket in each commit qvx22."]

The file of `workspace export` (`--test workspace_lifecycle outside_h424`, 1 passed) holds the same four lines for either way: the own record `retired` with alice's term under `own` and `author`, the project's record `live` with her term under `author` alone, `{"records":4,"revisions":4,"retired":2,"kept_for_one_person":2,...}`, and no `replaces` that joins the two.

**The comparison.**

| | the README's road (tip) | one commit of two operations |
|---|---|---|
| calls of the tool | 2 (3 where a revise is tried first, h405) | 1 |
| commits | 2 | 1 |
| the person holds the words twice | between the two calls, and for good where the second is forgotten or refused | never |
| asked from two sessions | 2 notes of the project with one text | 1; the second call is refused whole with `not_found` |
| cut between the halves | the copy stands, the own note stands | neither is written |
| author of the project's note | alice | alice |
| what a binding of bob's reads | the note, `scope="workspace" author="alice"` | the same |
| lines of Rust | 0 | 0 |

**The prototype** (`cf96c07dd1` and `55a5ad9d58`: 55 lines changed in `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, 47 in its test file). In a session that names a person, `revise` with `forProject: true` on a memory kept for that person sends the one commit, where the tip sends a successor kept for the person and answers `Kept for alice alone` (h405's first act). The answer says what was done:

    "note":"Moved to the project: `mem_a` was kept for alice alone and is archived by this call, and its words stand under this new id. Kept for the project and stored for search: every session of the project lists and finds it, whatever name it has. ..."

A second delivery of the same call is answered `already applied` with the same note, from the commit's receipt (a second probe that rebuilds the two operations, behind the probe that rebuilds a successor). `bun test` in `packages/opencode-plugin`: 7,743 pass, 2 skip, 0 fail; `bun test src/tools/eidnara-memory.test.ts` in `packages/pi-plugin`: 82 pass; `tsc --noEmit` and `biome check` on the changed files: clean; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings`: clean.

**The prototype in Pi over the fixture daemon** (`55a5ad9d58`, `packages/e2e-tests/tests/outside-h424-move.test.ts`; `bun test tests/outside-h424-move.test.ts` in `packages/e2e-tests`, 1 pass in 4.7 s, behind `bun run --cwd packages/shm-native build` and `bun run --cwd packages/pi-plugin build`). Pi 1.10.0's test session calls the tools in sessions whose user file names alice, bob or nobody:

    H424 pi | 1 alice's agent keeps a note for her | alice | search finds 1 of 1 | get reads 1 of 1
    H424 pi | 1 alice's agent keeps a note for her | bob | search finds 0 of 1 | get reads 0 of 1
    H424 pi | 2 the revise that says forProject | answer | {"action":"revise","outcome":"applied","commitSeq":9,"knownAsOf":9,"objectId":"mem_3308...","served":"search_only","note":"Moved to the project: `mem_32a8...` was kept for alice alone and is archived by this call, and its words stand under this new id. Kept for the project and stored for search: ...","objects":["mem_32a8...","mem_3308..."]}
    H424 pi | 2 behind the move | alice | search finds 1 of 2 | get reads 1 of 2
    H424 pi | 2 behind the move | bob | search finds 1 of 2 | get reads 1 of 2
    H424 pi | 2 behind the move | nobody | search finds 1 of 2 | get reads 1 of 2
    H424 pi | 3 the README's road, between its two calls | alice | search finds 2 of 2 | get reads 2 of 2
    H424 pi | 4 the README's road, behind its second call | alice | search finds 1 of 2 | get reads 1 of 2

This run found a fault of my first commit that the fake kernel's test had not: a move of the note's own words, the common case, was answered `"outcome":"unchanged"` ("already reads as this call asks; nothing was written"), since the look for a call that states what already stands stood ahead of the move. `55a5ad9d58` decides the move first, and the unit test holds a changed text and an equal one.

**What the move does not carry, and the limits.**

- The words stand under a new key at revision 1. A host that holds the own note's pair reads `missing` behind the move, with no word of where the note went (`m-own@1: missing` above), and the tool answers an agent that revises the old id `Error: mem_862e... was taken out, as an archive or an erase does, and no version replaced it; nothing was written.` (the run in Pi, `25ff1c598e`). The kernel's supersede would keep the key, and the request `OUTSIDE-explore-successor-across-scopes` shows why it cannot be used.
- The daemon does not know that the two operations are one move, so it holds two things for the retirement alone (the target is a row that the route reads; a row that the user stated takes no retirement from an agent, `refuse_rewriting_user_authority`) and nothing between the two rows: that the new row's class is not below the old one's stands in the plugin (`strictestSensitivity`), as for a create.
- The prototype changes an answer that ticket #2299 ruled (`execute.test.ts`, "a revise and a merge leave each memory with the reader that it has"); the test keeps every other cell. A `merge` that says `forProject: true` of own notes stays as it is.
- At the tip a model can send `forProject: true` on a revise of its user's own note and nothing follows from it. With the prototype that call gives the note to everybody, so the argument's description to the model has to say so, and the commit `d3c36d9d2a` adds the words ("... and a revise of a memory kept for this user alone that sets it moves that memory to the project for every session: set it there only where the user asks to share the memory"). That changes the bytes of the tool's schema, which two tests pin as ruled words; the commit changes both, and the README's two sentences on the note.
- Run against the plugin's fake kernel, against the daemon's routes in Rust for the commit's bytes, and through Pi's tool path over the fixture daemon. Not run in OpenCode, whose plugin calls the same function, and not with a model that chooses the call; a second delivery is held on the fake kernel alone.
- It moves the agent's notes. A typed rule of the person's is the request `OUTSIDE-explore-typed-rule-shared-names-nobody`.

**Where it stands.** `crates/daemon/src/kernel_routes/commit.rs`, `apply`: the arms `InsertDecision` and `RetireDecision` in one plan; `decision_scope` gives the insert the project's scope and `author` from the route. `crates/kernel/src/slice/write.rs`, `validate_successor`: why a supersede cannot do it. `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: the revise branch, `moveOperations`, `movedMemory`.

**What I would change.** Take the prototype's shape for the tool, or keep the ruled answer and make the README's road one call: either way the two operations go in one commit. The README's sentence on sharing ("have the agent write it with `eidnara_memory` for the project") then names one call and says that the own note ends with it; `d3c36d9d2a` on the branch words it so.

**Records.** `~/research/outside/runs/tip-daemon-routes.txt`, `tip-gateway.txt`, `tip-export.txt`, `prototype-pi-e2e.txt` on this host; the tests on the branch print the same lines.
