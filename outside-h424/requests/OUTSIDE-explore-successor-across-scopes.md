OUTSIDE explore: a successor under the other scope, tried with a switch in the kernel, costs every other reader the note and the word `complete`; the kernel's refusal is what keeps a move from being a supersede, and my bet's first expectation did not hold

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h424 (explore, system; statement O2.5). Build: the default branch's tip `0193cd9012`, debug, host x86_64. This is the alternative that I tried and do not keep: the experiment's patch stands in `~/research/outside/cross-scope-switch-and-tests.patch` (587 lines: 15 lines of kernel, the rest tests) and on no branch.

**What my bet expected, and what the tip does.** I expected that the daemon takes a supersede whose `principal_only` differs from its predecessor's scope, since `apply` in `crates/daemon/src/kernel_routes/commit.rs` compares the two only where the successor folds into a live row. It does not take it: the kernel does the comparing, in `validate_successor` (`crates/kernel/src/slice/write.rs`: "The scopes are compared as the ids of the scope objects, so no correction and no fold widens who can read a row"), and the repository's own test holds both directions (`crates/daemon/tests/principal_records.rs`, `a_successor_and_a_fold_stand_under_the_predecessors_scope`, RM3). My run of the same at the tip:

    H424 act | s2.2 alice corrects her own note with a successor for the project | invalid:invalid_input
    H424 act | s2.3 alice corrects the project's note with a successor for herself | invalid:invalid_input

So the rule "a correction stays with whom the memory was kept for" has its owner in the kernel, and no commit at the tip widens or narrows who reads a record. That part of the statement is met by construction.

**The experiment.** A move that keeps the record's key and its history would be a successor under the other scope. I let the kernel take one where the two scopes are one project's and one person's of that project, behind an environment switch (`EIDNARA_H424_CROSS_SCOPE`), and ran the same looks: `EIDNARA_H424_CROSS_SCOPE=1 cargo test --locked -p daemon --test outside_h424_move a_successor_across -- --nocapture` and `... --test portable_gateway outside_h424_a_successor -- --nocapture --test-threads=1`, each 1 passed.

On the daemon's routes, alice's own note `w-own`, then her successor `w-ours` for the project, then bob's correction `w-bobs` of it:

    H424 look | x1.2 | bob | w-ours [the-project's]
    H424 chain | x1.2 | alice | {"chains":[{"caution":"inferred","first_id":"w-own","head_first_id":"w-own","head_id":"w-ours","head_live":true,"head_revision":2,"state":"resolved"}, ...
    H424 chain | x1.2 | bob | {"chains":[{"state":"absent"},{"state":"absent"}],"state":{"kind":"available"}}
    H424 chain | x1.2 | nobody | {"chains":[{"state":"absent"},{"state":"absent"}],"state":{"kind":"available"}}
    H424 act | x1.3 bob corrects the project's note | available
    H424 chain | x1.3 | bob | {"chains":[{"state":"absent"},{"state":"absent"},{"state":"absent"}],"state":{"kind":"available"}}

The page serves the row to bob, and `kernel.chain` answers `absent` for it, also for the correction that bob himself wrote: the chain steps onto alice's own row, and a chain that steps outside the route's scope is `absent` (`crates/daemon/src/kernel_routes/chain.rs`, `ChainEntry::Absent`).

Through the gateway, the note `x-own` moved with a successor, beside two plain notes of the workspace:

    H424 gateway | x.2 | alice-v2 | find complete [x-own@2 scope="workspace" author="alice" applies_to=-] | read [x-own@1: changed to x-own@2; x-own@2: content "Second wording, for the workspace qvx23."; ...]
    H424 gateway | x.2 | bob-v2 | find partial gap="read_interrupted" [] | read [x-own@1: missing; x-own@2: missing; x-ours@1: missing; x-ours@2: missing]
    H424 gateway | x.2 | bob-v1 | find partial gap="read_interrupted" [] | read [x-own@1: missing; x-own@2: missing; x-ours@1: missing; x-ours@2: missing]
    H424 gateway | x.3 a word of all three | alice-v2 | find complete [x-newer@1 ...; x-own@2 scope="workspace" author="alice" applies_to=-; x-other@1 ...] | read []
    H424 gateway | x.3 a word of all three | bob-v2 | find partial gap="read_interrupted" [x-newer@1 scope="workspace" author="alice" applies_to=-; x-other@1 scope="workspace" author="alice" applies_to=-] | read []
    H424 gateway | x.3 other words | bob-v2 | find complete [x-newer@1 ...; x-other@1 ...] | ...

**The counts.** For the person the move is what one would want: one key, `x-own@1: changed to x-own@2`, the author kept. For each of the 2 other readers (a second person at version 2, a binding of version 1): the moved note is in 0 of 2 Finds that match it, each of those Finds answers `partial` with `read_interrupted` where it answered `complete`, every Read of its pairs answers `missing`, and a Find for words that the moved note does not hold is as before (`complete`, 2 of 2 results). The narrowing direction (`x2.2`, the project's note with a successor for alice alone) answers bob `absent` for the key that he held, which reads as a key never written.

**What it shows.** The first-id rule (a record's key is its chain's first id, and every reader must be able to walk the chain) and the rule that a walk leaves the route's scope nowhere cannot both hold for a chain that crosses the two scopes. A move as a supersede would need a chain walk that ends, for the other readers, at the first row they may see, with a second key for one record; that is new machinery in `chain.rs`, its memo, the gateway's keys and the export's lines. One commit of two operations needs none of it (the request `OUTSIDE-explore-move-in-one-commit`), at the price that the person's own key reads `missing` behind the move.

**Limits.** One store, one project, three readers, debug build; the switch is 15 lines that compare scope ids by their prefix and is no design. What the block, the list and the plugins' search do with such a chain I did not run.

**Records.** `~/research/outside/runs/daemon-routes-with-switch.txt`, `gateway-with-switch.txt`, `gateway-with-switch-blast-radius.txt`.
