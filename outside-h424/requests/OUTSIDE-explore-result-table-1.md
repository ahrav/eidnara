OUTSIDE explore: result table, part 1 of 2 (the acts, reader by reader, at the tip and at the prototypes' commits)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h424 (explore, system; statement O2.5; 09:00 to 13:00 UTC on 31 December; host x86_64 by `uname -m`, 96 cores). The tip is the default branch at `0193cd9012`. The branch is `eid-outside/eid-1/outside-h424-system`. All builds are debug builds of this host. No model runs in any cell: where a model has a place (capture's extraction), the test plays it. Each cell below is a line that a test on the branch prints (`H424 ...`) and holds with an assertion; the records stand under `~/research/outside/runs/` on this host. Readers: `alice` and `bob` are routes or bindings that name that person; `nobody` is a route that names no person; `v1` and `v2` are the contract's versions of a gateway binding.

### A. The agent's note (`eidnara_memory`, the memory tool's lineage), from "kept for alice alone" to "the project's"

Commands: `cargo test --locked -p daemon --test outside_h424_move -- --nocapture` (daemon's routes); `cargo test --locked -p daemon --test portable_gateway outside_h424 -- --nocapture --test-threads=1` (gateway); `cargo test --locked -p daemon --test workspace_lifecycle outside_h424 -- --nocapture` (export); `bun test tests/outside-h424-move.test.ts` in `packages/e2e-tests` (Pi 1.10.0's tool path over the fixture daemon).

| act | answer | alice | bob | nobody / bob-v1 |
|---|---|---|---|---|
| A0 alice's agent keeps a note for her (tip) | `available` | page: `s1-own [one-person's]`; v2 Find: `r-own@1 scope="principal" author="alice" applies_to="alice"`; Pi: search 1 of 1, get 1 of 1 | page: nothing; v2 Find: `complete []`, Read `missing`; Pi: 0 of 1, 0 of 1 | nothing; `complete []`; 0 of 1 |
| A1 the README's road, first call: the same words written for the project (tip) | `available` | **the words twice**: page `s1-ours [the-project's], s1-own [one-person's]`; v2 Find `r-ours@1 scope="workspace" author="alice" applies_to=-; r-own@1 scope="principal" ...`; Pi: search 2 of 2, get 2 of 2 | `s1-ours`; `r-ours@1 scope="workspace" author="alice" applies_to=-` | `s1-ours`; v1: `r-ours@1` with no provenance |
| A2 the README's road, second call: the own copy retired (tip) | `available` | one note, the project's; `r-own@1: missing` | the same | the same |
| A3 one supersede with a successor for the project (tip) | `invalid:invalid_input` | unchanged | unchanged | unchanged |
| A4 one supersede of the project's note with a successor for herself (tip) | `invalid:invalid_input` | unchanged | unchanged | unchanged |
| A5 one commit: insert for the project and retirement of the own note (tip, daemon's routes) | `available`, 1 commit | `s3-ours [the-project's]`, own gone; v2: `m-ours@1 scope="workspace" author="alice" applies_to=-`, `m-own@1: missing` | the same | the same; v1 without provenance |
| A6 the same commit sent again under its key (tip) | `available`, nothing written | | | |
| A7 a move whose retirement names no row of hers (tip) | `invalid:not_found`, neither half written | | | |
| A8 the way back in one commit: a note for herself and the retirement of the project's (tip) | `available` | `s4-hers [one-person's]`, `author=alice applies_to=alice` | the note is gone | the note is gone |
| A9 the README's road from two sessions of alice at once (tip) | 2 copies written, 1 retirement `available`, 1 `invalid:not_found` | | **2 notes of the project with one text** | |
| A10 the one commit from two sessions of alice at once (tip) | 1 `available`, 1 `invalid:not_found` | | 1 note | |
| A11 prototype: `eidnara_memory` revise with `forProject: true` on her own note, in Pi | `"outcome":"applied"`, 1 commit, note "Moved to the project: ... was kept for alice alone and is archived by this call ..." | search 1 of 2, get 1 of 2 (the new id) | the same | the same |
| A12 prototype: the same call delivered twice (fake kernel) | `"outcome":"already applied"`, the same note, nothing written | | | |

Stored: the project's note names `author=Some("alice") applies_to=None` on every road (A2, A5, A11). The file of `workspace export` holds the same four lines for the README's road and for the one commit: the own record `retired` with alice's term under `own` and `author`, the project's `live` with her term under `author`; the command's line `{"records":4,"revisions":4,"retired":2,"kept_for_one_person":2,...}`; no line joins the two records.

### B. A typed rule (capture's statement, the block's line), from alice's to the project's

Commands: `cargo test --locked -p daemon --lib outside_h424 -- --nocapture --test-threads=1` (the daemon's capture rig); `cargo test --locked -p daemon --test portable_gateway outside_h424_a_typed -- --nocapture --test-threads=1` (gateway, fixture daemon's process).

| act | answer | stored rows that hold the rule | alice's next block | bob's next block | a nameless session's next block |
|---|---|---|---|---|---|
| B0 alice types the rule under her name (tip) | stored | 2: memory and statement record under alice's scope, `author=alice applies_to=alice` | 1 line: `(for this user alone) User stated: ...` | 0 | 0 |
| B1 the README's road: the same sentence typed in a session with the name taken out (tip) | stored | **4**: hers, and memory and statement record under the project's scope with **`author=None applies_to=None`** | **2 lines** of one sentence | 1 line: `User stated: ...` | 1 line |
| B2 prototype `share_decision` from bob, from a nameless route | `invalid:not_found` | unchanged | | | |
| B3 prototype `share_decision` from alice's agent (`source_kind` `assistant`) | `invalid:admission_policy` | unchanged | | | |
| B4 prototype `share_decision`, alice's own word | `available` | 2: memory and statement record under the project's scope, `author=Some("alice") applies_to=None`; her two retired | 1 line: `User stated: ...` | 1 line: `User stated: ...` | 1 line |
| B5 the same word under another key; under the same key | `invalid:not_found`; `available` from the receipt, nothing written | unchanged | | | |
| B6 behind B4 she types the sentence again under her name, the model reading it as new | stored | 4 again (a repeat is judged by her own records, as at the tip) | 2 lines | | |
| B7 prototype `share_decision`, her own word on a second rule of hers that she had rejected by her own mark | `invalid:admission_policy`, nothing written | unchanged | | | |

Through the gateway: behind B1 `alice-v2` finds two records (`... scope="workspace" author=- applies_to=-; ... scope="principal" author="alice" applies_to="alice"`) and `bob-v2` one, `scope="workspace" author=- applies_to=-`. Behind B4 `alice-v2` and `bob-v2` each find one, `scope="workspace" author="alice" applies_to=-`, `bob-v1` finds it without provenance, and the old key reads `missing` to all three.

### C. The alternative that I tried and do not keep: a successor under the other scope (a switch in the kernel, on no branch)

Commands: the same two lanes with `EIDNARA_H424_CROSS_SCOPE=1` on a tree with `~/research/outside/cross-scope-switch-and-tests.patch` applied.

| act | alice | bob (v2) and bob-v1 / nobody |
|---|---|---|
| C1 alice's own note takes a successor for the project | page: `w-ours [the-project's]`; `kernel.chain`: resolved, `first_id=w-own head_id=w-ours head_revision=2`; v2 Find: `x-own@2 scope="workspace" author="alice"`; Read `x-own@1: changed to x-own@2` | page: the row is served; `kernel.chain`: **`absent`**; a Find that matches the note: **`partial gap="read_interrupted"`** without it; every Read of its pairs: `missing` |
| C2 bob corrects that note | chain resolved to `w-bobs`, revision 3 | his own correction's chain: `absent` |
| C3 a Find for words that the moved note does not hold | `complete`, 2 of 2 | `complete`, 2 of 2 |
| C4 a Find for a word that the moved note and two others hold | `complete`, 3 results | `partial gap="read_interrupted"`, 2 results |
| C5 the project's note takes a successor for alice alone | chain resolved to `n-hers` | the key that bob held: `absent` |

Part 2 holds the statement cell by cell, the documents' sentences, the checks, the limits and the avenues.
