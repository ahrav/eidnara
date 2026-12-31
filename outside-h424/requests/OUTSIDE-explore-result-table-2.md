OUTSIDE explore: result table, part 2 of 2 (the statement cell by cell, the documents' sentences, the checks, the limits, the avenues)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h424 (explore, system; statement O2.5). Part 1 holds the acts; the letters and numbers below name its rows.

### D. The statement O2.5, clause by clause

| clause | at the tip | at the prototypes' commits |
|---|---|---|
| "a memory records who made the statement" | Met for the agent's note written in a session that names a person (`author=alice`: A2, A5) and for a rule typed under a name (B0). **Not met** for the project's copy that the README's road for sharing a typed rule leaves: `author=None` in 2 of 2 rows (B1). | Met for the shared rule: `author=Some("alice")` in 2 of 2 rows, and a version 2 binding of a second person reads `author="alice"` (B4). |
| "who can read it" | Met, and by construction: no successor and no fold stands under another scope than its predecessor's (A3, A4: `invalid:invalid_input`; the kernel's `validate_successor`). No commit that I sent widened or narrowed a record's readers without retiring it. | Unchanged. Both prototypes write a new record and retire the old one; neither relaxes the kernel's rule. C shows what relaxing it costs. |
| "whom it applies to" | Stored. In every row that my runs read back, `applies_to` names a person exactly where the scope is that person's (11 rows of 11: A2, A5, A8, B0, B1, B4, B6), since the route sets all three values. The store never held a row that the project reads and that applies to one person. | Unchanged (seat h308's ground). |
| "one retrieval searches several authorized scopes at once" | Met for the two scopes of one project: one Find of alice's version 2 binding returns her own record and the project's (A1, B1), and one search in Pi finds both (A1: 2 of 2). The other scopes were not run by this seat. | Unchanged. |
| "a personal preference never becomes a team instruction silently" | No silent road at the kernel (A3). The deliberate roads: a note in two calls with the words twice between them (A1) and two notes where two sessions ask (A9); a typed rule only by typing it again without the name, which is deliberate, **anonymous**, and leaves the person two lines (B1). **Not met** in what the second person is told: bob's block says `User stated: ...` of alice's rule (B1). | A note in one call that says so in its answer (A11). A typed rule by the user's own word alone, refused to her agent and to every other reader (B2 to B4), with her name stored. **Still not met** in what the second person is told: bob's block says `User stated: ...` (B4); the line is not built. |

Against my bet. Expectation 1 (the daemon takes a supersede whose `principal_only` differs from its predecessor's scope): **wrong**. The kernel refuses it in both directions, and the repository holds it by a test of its own (`a_successor_and_a_fold_stand_under_the_predecessors_scope`). Expectation 2 (behind such a commit the readers part, and the earlier wording stays reachable): shown only under my switch (C): the other readers lose the note and the word `complete`; the earlier wording is not served to them. Expectation 3 (a prototype of under about 150 production lines makes the move one recorded act): met in another shape than I expected. For the agent's note: 55 lines changed in the plugin and none in Rust, as one commit of two operations. For a typed rule: 132 lines of Rust (`share_statement` 103, the operation 29) and one paragraph of the wire document. Neither keeps the record's key: the person's own key reads `missing` behind the move.

### E. The documents' sentences

| sentence | what the runs say |
|---|---|
| README, Two people on one machine: "what was captured before the names were set, and what the agent writes with `eidnara_memory`, stays the project's and reaches both." | **Contradicted** in its second half by A0: a note that the agent writes in a session that names alice, with no `forProject`, reached bob in 0 of 1 searches and 0 of 1 `get`. Seat h405 reported this sentence first; this is a second run of it, in Pi over the fixture daemon. |
| README, Configuration: "To share one rule with another named person, state it in a new session with the name taken out, or have the agent write it with `eidnara_memory` for the project, which keeps it for search alone" | Agrees. It leaves unsaid that the person then holds the rule twice (B1: 2 lines; A1: 2 hits), that the first road's copy names no author (B1), and that the second road needs a second call to end the own copy (A2). |
| README, Configuration: "one that it revises or merges stays with whom it was kept for; the tool's answer says which." | Agrees at the tip (A3, A4 below the tool). The prototype changes one cell of it (A11). |
| `docs/portable-contract.md`, Read: "The scope, the author and the applicability are three stored values. A provider answers each as stored and derives none from another" | Agrees: `scope="workspace"` with `author=-` (B1), with `author="alice"` (A2, B4); `scope="principal"` with both names (A0, B0). |
| `docs/portable-contract.md`, Write's answer: "a `correct` keeps the record's `scope` and `applies_to`" | Agrees for the kernel under it (A3, A4). I sent no `write` of the contract. |
| `docs/host-wire-protocol.md`: "On such a route a `supersede_decision` or a `retire_decision` of `kernel.commit` that names a memory standing under the project alone answers `invalid:admission_policy`, unless that memory's `source_id` is `eidnara_memory`" | Agrees (A8 retires a note of the tool's lineage from a named route). |

Sentences contradicted by a run of mine: 1 of the 6 that the runs touch.

### F. The checks, and what a pass leaves unestablished

- `cargo fmt --all --check`: clean. `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings`: clean at each pushed commit that changes Rust.
- `cargo test --locked -p daemon`: `--test outside_h424_move` 1 passed; the whole lanes `--test portable_gateway` 378 passed, `--test workspace_lifecycle` 201 passed, `--test kernel_routes` 180 passed, `--test principal_records` 22 passed, each 0 failed; `--lib outside_h424` 2 passed. The daemon's whole unit suite by the repository's runner, `cargo nextest run --profile ci -p daemon --all-features --locked --lib` at `25ff1c598e`: 5,073 tests run, 5,073 passed (3 slow), 18 skipped, in 110 s. The whole package, `cargo nextest run --profile ci -p daemon --all-features --locked` at `855cd38f4c`: 8,294 tests run across 159 binaries, 8,294 passed (14 slow), 111 skipped, in 1,188 s.
- `bun test` in `packages/opencode-plugin`: 7,743 pass, 2 skip, 0 fail. In `packages/pi-plugin`: 1,821 pass, 0 fail. `tsc --noEmit` in `packages/opencode-plugin`, `packages/pi-plugin` and `packages/e2e-tests`, `biome check` on the changed files: clean. `bun test scripts` at the root: 677 pass, 4 skip, 0 fail, once the new test file had its entry in `packages/e2e-tests/mode-manifest.json` (the check refused the file without one: `missing manifest entries: tests/outside-h424-move.test.ts`).
- `packages/e2e-tests`, Pi 1.10.0 over the fixture daemon: `tests/outside-h424-move.test.ts` 1 pass; `tests/pi-rust-delivery.test.ts` 2 pass, 1 skip; `tests/typed-capture-pi.test.ts` 3 pass, 1 skip; `tests/two-people-pi.test.ts` 18 pass, 1 skip (the last two behind a rebuilt `packages/pi-plugin/dist`; see G). `bun test scripts src` there: 1,253 pass, 18 skip, 10 fail; the 10 stand in three suites that ask for OpenCode's built bundle (`plugin bundle missing at .../packages/opencode-plugin/dist/index.js`), which I did not build, or for a terminal program, and none reads a file that the branch changes.
- `scripts/forbid-comment-markers.sh`: exit 0. `bun scripts/check-doc-anchors.ts origin/main`: "no citation fails (322 notices)" at the branch's head: 315 of the notices are citations of the property catalog into `commit.rs` and `memory_capture.rs` whose lines the prototype of `share_decision` moved, a cost that every change of those two files pays (seat h39's ground).
- GitHub's checks on the branch's head: 0 check runs and no status; no workflow runs on this branch.
- Not run: the whole workspace's tests and clippy, the stable toolchain's lanes, Miri, valgrind, the native addon's lanes, OpenCode.

What a pass leaves unestablished: every table is one store, one project, two named people and one nameless reader, a handful of records, debug builds, each run once or twice with the same cells; nothing here is a timing. The typed rule's cells rest on a scripted extraction that stores the sentence as a lasting statement; what a model makes of a sentence typed twice is not measured. The prototype of the tool ran in Pi's test session with the test calling the tool; no model chose the call. `share_decision` has no caller but the tests.

### G. Further avenues, one line each, none followed

- The block's line for a row of the project whose author is another person than the reader: `principal_marked` (`crates/daemon/src/canonical_memory.rs`) knows no reader; bob's block says `User stated:` of alice's rule in 2 of 2 runs (B1, B4).
- `applies_to` carries nothing that the scope does not in any row that the product's roads write (11 of 11 rows read back here); a row that the project reads and that applies to one person has no writer.
- The key behind a move: the person's host that holds the own note's pair reads `missing` with no word of where it went; a pointer that only the owner reads would be a link that is no supersession.
- The way back for a note has no safe word in the tool: `forProject: false` is what a model sends by default, so a move back by that word would take notes from everybody by mistake; the daemon takes it in one commit (A8).
- `cargo test --locked -p daemon --lib`, the whole suite in one process, did not end on this host: `tests::pi_native_serving_tests::the_reads_behind_a_look_for_own_statements_end_by_its_time` ran for over 60 minutes, with eight threads named `nf-history-walk` beside it, until I ended it. The same test passes alone in 0.74 s and in the suite under nextest, which gives each test a process. I did not find the cause; a person who runs the plain command, as I did first, waits for good.
- A `packages/pi-plugin/dist` that I built at 09:56 made two test files of Pi's process fail an hour later (`tests/two-people-pi.test.ts`: nothing was offered to capture in 180 s; `tests/typed-capture-pi.test.ts`: 2 of 3); built again at 10:53 from the same plugin sources, both pass. Between the two builds stood `bun test` of both plugins and of the e2e package. I did not find which run changed what the built extension reads.
- A store where nobody sets a name, the default: every typed preference is the project's at once, and only a reading of the sentence itself (a model's work) could tell a preference from a rule; not run.
- The file of `workspace export` carries each person's own notes in clear text beside the `own` term, and names no link between the two records of a move.
