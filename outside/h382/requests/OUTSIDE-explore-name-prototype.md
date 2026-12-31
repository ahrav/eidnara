OUTSIDE explore: prototype, a row without an id is named by nothing that an answer withholds (4 places to 0, one price)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3. Host x86_64 (`uname -m`). The prototype is commit `443a7cbead` on `eid-outside/eid-1/outside-h382-system`, behind `79d092b482` (the tests that fail on the default branch at `33bded449b`). It is the cure of `OUTSIDE-explore-name-hashed-from-answer.md`, measured against the default branch in the daemon's own in-process harness, debug build. No pull request, and nothing of it is in a ticket's tree.

**The rule.** A name is made at decode, before any answer is known, because an answer is known by its name (`TransientAnswers` is keyed by `mid`, and `row_id` in `crates/daemon/src/transient.rs` calls `message_key`). So the cut cannot wait for the mark. On a route that lists any tool, a row of the model's that holds no id is named by what an answer keeps of it: its role, its session, its parent, its times, and of each call its ids, its tool's name, its state and its times, read under each name by which the decoder reads them (`TransientTools::named_by`, 41 lines in `crates/daemon/src/transient.rs`; `message_key` in `crates/daemon/src/codec/opencode.rs` calls it in the place of `without_results`, 3 lines). A route that lists no tool, and a row that is not the model's, are named as before.

**The comparison.** `cargo nextest run --profile ci -p daemon --lib --locked outside_h382` on each commit.

| | default branch (`79d092b482`: its tree and the tests) | prototype (`443a7cbead`) |
| --- | --- | --- |
| names of two answers of equal length without ids, `vault` listed | 2 (`opencode-hash-1515084b1ff0ee17ecbc8396`, `opencode-hash-b98e3de5d6766a218b9d3125`) | 1 |
| places below the data home, behind a turn, forty exchanges, a fold and a pass, that hold a name which changes with what the answer says | 4 (`block_identities.mid`, `tags.block_id`, the fold's retained publication, the write-ahead log) | 0 |
| places that hold the answer's text, or its SHA-256 | 0, 0 | 0, 0 |
| the same row with an id of its own: places for text, digest, name | 0 | 0 |
| two rows of the model without ids made at two times: names, listed and unlisted | 2, 2 | 2, 2 |
| two answers without ids, no tool listed: names | 2 | 2 |
| the tree's test for the result (`a_message_without_an_id_is_named_by_nothing_of_a_transient_result`) | passes | passes |
| the seat's tests | 1 of 3 pass | 4 of 4 pass |
| the daemon's whole in-process run | `4864 tests run: 4864 passed (3 slow), 19 skipped` (on `33bded449b`) | `4868 tests run: 4868 passed (3 slow), 19 skipped` |
| `cargo clippy -p daemon -p memory-store --all-targets --all-features --locked -- -D warnings`, `cargo fmt --all -- --check` | | both exit 0 |

**The price, run.** With the prototype and `vault` listed, two rows of the model without ids that differ in nothing but what they say (equal role, session, times, no calls) get one name, and the daemon refuses the pass:

```
unexpected handler error invalid_params: message id "opencode-hash-1f2fd00d9143828de87058bb" appears twice in the window
```

On the default branch the same window is served under two names (`opencode-hash-1515084b1ff0ee17ecbc8396`, `opencode-hash-b98e3de5d6766a218b9d3125`), and with no tool listed it is served under two names on both. I ran this as a probe (the record is `runs/nextest-h382-3.log` under `~/research/outside/`) and did not keep it as a test, since it would pin the price; the test that stays holds the ordinary case, two rows made at two times. A refused pass leaves the request as the harness made it and stores nothing, so the price is a session without Eidnara's fold while two such rows stand, not a kept byte.

**What it leaves open.** (1) The price above; a ticket can lower it by naming such a row also by the lengths of what was cut, since a size is kept anyway, at the cost that the name then tells a length. I did not build that. (2) The second id made of content, `synth_tool_id` (12 hex of a hash of a call's arguments, for a call part without a call id): it is unchanged, and in my run it stood in 0 places below the data home and 0 requests to the summarizer (OpenCode; Pi's form not run). Two log lines print a call id (`transform.rs:13610`, and the refusal text at `lib.rs:12003`); no run of mine reached them. (3) The log: in my run of the default branch 0 of the daemon's log lines held the name; lines that print a block id exist (`transform.rs:7116`, `8733`, and the first divergence at `4896`, `4996`, `7130`), and with the prototype what they would print is no digest. (4) A real OpenCode with a second plugin that adds a message without an id: not run.

**Decisions.** I named the row by a list of what stays (an allow list) and not by the row less what goes, because the row is the harness's and can grow fields; `info` beyond role, session, parent and times is left out for that reason (OpenCode's `info` can hold an error text and a structured answer). I kept `without_results` as it is for a row that is not the model's and for a route with no list, so that nothing else is renamed: a name is a key of stored rows, and a renamed row of a stored session would be a new message to the store. Under the prototype a stored session of a route with a list that already holds a model's row without an id would see that row under a new name once; I did not measure what the store then does with the old rows.
