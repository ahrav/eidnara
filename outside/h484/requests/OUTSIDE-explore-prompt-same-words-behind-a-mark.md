OUTSIDE explore: the same words handed in again behind the person's mark were answered "recorded" and stayed stale; a seventh commit makes them a new statement (and three further runs at the head)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h484 (explore, fields; for the source's statement O5.2), host x86_64, the prototype of `OUTSIDE-explore-a-prompt-is-the-persons-word` and `OUTSIDE-explore-prompt-kept-for-the-person` on `eid-outside/eid-1/outside-h484-fields`. This request holds a fault of the prototype that a run found at its sixth commit, the commit that cures it, and three runs at the head that the earlier requests do not have. The head is `ab88775bdc6b383383c7cbac8b84ea2a616c5a6b`; its debug build prints `sha256: 8f7f8ea96e1bd8e7626cb8d4e85d9dbb8287e56385dd3414e601c87ec490d8e5`. Transcripts: `outside/h484/out/p5-restart.txt`, `p7-restate.txt`, `p7-move.txt`.

**The fault, at `a61ef03f87`** (`out/p5-restart.txt`, `rig/restart.ts`). A statement's write was named by a digest of its words, so that the same words are one record. I handed in "Keep migrations reversible (woodruffe).", marked it stale by the second prompt, and handed the same words in again. The answer, word for word in its first line and its key: "Keep migrations reversible (woodruffe)." with "recorded as my own statement […] under the key `mem_99fd9b840ae38917c9386288f0827426` at revision 1. Follow it from now on.)". A Find then answered `mem_99fd9b840ae38917c9386288f0827426@1` with `"label":"outdated"`. The daemon had answered the write from its receipt: the person is told that the rule is recorded, the model is told to follow it, and the store holds it as stale and gives it to no session. Behind an operator's erase the same identity refused the words for good (`-32003`, in the earlier request). Both come from one cause: a name that the words alone give outlives the record.

**The cure, `ab88775bdc`** (+66 −25 in `crates/portable-gateway/src/tools.rs`). The tool mode already reads the pair back behind a statement's write. Where that Read answers the label `outdated`, or the write answers `write_id_reused`, the words are sent again under the next name of those words (the digest of the words and a count), at most eight times; behind the eighth the answer is `-32007`, "these words were handed in and taken back too often". A hand-in sent again while its record stands still names that record.

**What the run shows at the head** (`out/p7-restate.txt`, one server, one marker):

| step | answer | a Find for the marker |
| --- | --- | --- |
| state the words | key `mem_fce62b3d…` | `mem_fce62b3d…`: no label |
| mark it | marked | |
| state the same words again | key `mem_6139fe8f…`, a new one | `mem_6139fe8f…`: no label; `mem_fce62b3d…`: `outdated` |
| and once more | `mem_6139fe8f…`, the same | |
| mark the second, state again | key `mem_d5a71c94…`, a new one | the third with no label, the first two `outdated` |
| an operator erases the third (`--principal me`: `{"joined":[],"state":"done"}`), state again | key `mem_eb4c62c2…`, a new one | the fourth with no label, the first two `outdated`, the third in no result |

The seat's test holds the first three rows on the fixture daemon: behind the mark and the restatement the key differs and the person's next session is given `User stated: Always run the unit tests before a commit.` again.

**Three further runs at the head.**

1. *Behind a restart of the daemon* (`out/p5-restart.txt`, at the sixth commit; the write's road is the same at the head). The same hand-in sent again behind `eidnara-host stop` and `start` answers the same key and the same message, byte for byte (`same_answer: true`); the same mark sent again behind a second restart answers the same message (`marked_again_equal: true`).
2. *The operator's count.* `eidnara-host workspace show --workspace ws-h484` on the third data root: `{"memories":18,"kept_for_one_person":14,"state":"open"}`; for Claude Code's project, `{"memories":1,"kept_for_one_person":1,"state":"open","root":"…/proj"}`. The command counts a hand-in as a memory kept for one person, as it counts a captured statement.
3. *The operator's hand-over to a second data root* (`out/p7-move.txt`, `rig/move.ts`): a workspace with one statement of the person's, one that the person marked stale, and one record that the agent wrote by the contract's `put`. `workspace archive`, then `workspace export`: `{"records":2,"revisions":2,"retired":0,"kept_for_one_person":1,"left_out":{"hidden":0,"disputed":0,"stale":1,"erased":0,"joined":0,"daemon_written":0},"state":"written"}`. `workspace import` into a second root without `--principal`: `{"records":1,"revisions":1,"carried_for_one_person":0,"left_behind":1,"state":"done"}`; with `--principal me=me`: `{"records":2,"revisions":2,"carried_for_one_person":1,"left_behind":0,"state":"done"}`. So the export and the import take a hand-in as they take a person's kept memory. One thing changes on the way: in the first root the statement reads with no label; in the second it reads `"provenance":{"applies_to":"me","author":"me","label":"inferred","lineage":"memory_capture","scope":"principal","source_kind":"assistant"}`. The approval is not carried. I did not run a statement that capture wrote through the same road, so I do not know that the import does the same to one; the rows have the same shape, and the import's road (#2646) is another seat's statement (O2.6), so this is one observation for whoever holds it, with its run.

**The checks at the head** (`out/final-checks.log`, `out/variants.log`, `out/wider-checks.log`): the seat's test with 69 of the repository's tests of the tool mode and of a write, "70 tests run: 70 passed"; `-p portable-gateway -p portable-contract`, 329 passed; clippy with `-D warnings`, `cargo fmt --check` and the comment markers pass. The wider set, at the sixth commit `a61ef03f87` and at the head alike: `-p portable-conformance`, 354 passed; the whole of `-p daemon --test portable_gateway`, 426 passed; `-p daemon --test portable_build --test release_contract_conformance --test portable_isolation`, 107 passed, the conformance suite on a real build and the isolation set among them. The seat's test fails at the head with the gateway's half alone ("the memory's block") and on the default branch's product code (`Method not found`), as before.

**Whole prototype at the head, seven commits:** +624 −9 lines against the default branch in 5 production files (534 lines that are neither comment nor blank): `tools.rs` +367 −8, `write.rs` +100 −1 and `lib.rs` +5 of the gateway; `memory_capture.rs` +107 and `kernel_routes/commit.rs` +45 of the daemon. With the seat's test and the two test files it touches: 8 files, +767 −15.

**What I would change.** In the ticket of the first request: the statement's identity is not the words alone. Either the prototype's chain (the words and a count, walked behind a stale or erased record), or the daemon's road gives a hand-in an identity that ends with its record.

**Limits.** Debug builds, a development payload, no model. One run a row. The chain was walked to its end once (`out/p7-cap.txt`): ten hand-ins of the same words with a mark behind each of the first nine made 9 records, and the tenth answered `{"code":-32007,"message":"Not recorded: these words were handed in and taken back too often; word the statement anew"}`. A binding whose launch lists `write` and not `read` cannot read the pair back: there a stale record's replay would still be answered "recorded"; the launches of the rig all list `read`.
