OUTSIDE use: prototype, a refused correction in the tool mode says which records are protected and where the change can be made (26 lines of source and test, one README sentence)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1). The prototype for the finding `OUTSIDE-use-protected-record-says-no-cause`, on the branch `eid-outside/eid-1/outside-h507-usability` (pushed 05:45 UTC on 1 January; no pull request), two commits above the default branch's `c3e239dc3e`:

| Commit | What it holds |
| --- | --- |
| `5cac1118b0` | the failing test: `packages/e2e-tests/tests/tool-mode-correction-of-a-typed-rule-pi.test.ts` with its line in `mode-manifest.json` and in the validator's list of Pi tiers |
| `a050643fc5` | the prototype: `crates/portable-gateway/src/tools.rs` (`write_step`, the arm of `record_protected`, and its comment), `crates/daemon/tests/portable_gateway/tool_writes.rs` (the sentence that the gateway test expects, written out by hand), `README.md` (two sentences in the bullet "What a call of `memory_write` leaves") |

**The change.** At `record_protected` the second block of a `memory_write` answer keeps the contract's row and says behind it:

> For a `write` of `memory` through this server: nothing was written, and the record stands as it was. This build protects a record that is the user's own statement or has an approval behind it, one that another road than a `write` and the memory tools of Pi and OpenCode recorded, as a capture of what was said in a session is, and from a `correct` one whose source kind or person it cannot keep. To state the correction, `put` a new record, unless one with those words stands already. The record itself is the user's to change: where the workspace is a project of Pi or OpenCode, in a session there, with a sentence typed as a message or with `/eidnara-memory-mark mark_stale` and the id that its list shows.

The list of protected records is the one of `docs/portable-contract.md` (the paragraph "A `write` of `memory`" of this build's section); the contract's table row and the tool's description are unchanged, so the README's listing of the three tools stands as it is.

**The runs** (x86_64 Linux, Bun 1.3.14, Node v24.24.0, Pi 1.10.0 of the repository's tests, release build of `eidnara-host`, the fixture daemon and the scripted provider of the repository's end-to-end tests):

| Run | At `c3e239dc3e` | With the prototype |
| --- | --- | --- |
| the seat's end-to-end test, 4 cases, three runs each | 3 pass, 1 fail; 3 pass, 1 fail; 3 pass, 1 fail (`e2e-typed-rule-tip-run1.txt` to `-run3.txt`) | 4 pass; 4 pass; 4 pass (`e2e-typed-rule-prototype-run1.txt` to `-run3.txt`) |
| `cargo test -p daemon --test portable_gateway --locked -- tool_writes tools::` | not run apart | 35 passed, 0 failed (`logs/13-portable-gateway-tool-tests-prototype.log`), among them `each_word_of_a_write_carries_the_plain_gateways_answer_and_its_rows_sentence`, which now expects the added text and rejects the row alone |
| `cargo fmt --check`, `cargo clippy -p portable-gateway --all-targets --locked`, `scripts/forbid-comment-markers.sh` | | clean, clean, 0 |
| `bun test ./scripts/check-doc-anchors.test.ts ./scripts/readme-search-claim.test.ts`; in `packages/e2e-tests`: `bun test scripts/run-tool-only-harness.test.ts scripts/support-matrix.test.ts scripts/validate-mode-manifest.test.ts`, `bun run typecheck`, `biome check` of the two files | | 62 pass, 0 fail; 95 pass, 0 fail; clean; clean |

**Not run:** the whole workspace's tests and clippy, the other end-to-end tests, and GitHub's checks on the branch (read once behind the push at the seat's end). **Left for the lead's ruling:** whether the words belong in the contract's row itself (then every host's client gets them, and the second reference example with them) or in the tool mode alone, as here; and the second half of the finding, the `retire` that the tool mode refuses where Pi's memory tool archives, which this prototype does not touch.
