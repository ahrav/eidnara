OUTSIDE explore: result table, part 1 of 2 (what was tried, what was seen, the counts)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h382 (explore, system), 22:56 UTC on 30 December to the seat's end, host x86_64 (`uname -m`, 96 cores), for the source's statement O3.3. Default branch read at `33bded449b`. Branch `eid-outside/eid-1/outside-h382-system`: `79d092b482` (tests), `443a7cbead` (prototype), `25692b9b07` and later (records under `outside/h382/`). All runs are of the daemon's library in a debug build, in its own in-process harness with the tree's fake summarizer; no real Pi or OpenCode, no kill, no real model. Part 2, `OUTSIDE-explore-result-table-2.md`, lists the 103 functions.

### Each thing tried

| # | what I did | what I saw, word for word | the count |
| --- | --- | --- | --- |
| 1 | `cargo nextest run --profile ci -p daemon --lib --locked` on `33bded449b` with the census attributes on | `Summary [ 109.995s] 4864 tests run: 4864 passed (3 slow), 19 skipped` | 0 failed; the attributes change no behavior |
| 2 | `cargo check -p memory-store -p daemon --lib --locked --message-format=json` with `#[deprecated]` on every content field of a block | `Finished dev profile ... in 9.20s`, exit 0 | 407 warnings, 17 bind nothing: 390 reads, 125 functions, 19 files |
| 3 | the same with `--tests` | `Finished ... in 1m 51s`, exit 0 | 636 places |
| 4 | the same trick on the doors of the mark | exit 0 | 60 places in 11 files ask the mark |
| 5 | read each of the 103 functions that do not ask, with two helpers | part 2 | serves 37, size 48, gated 13, never transient 5, ungated 0 |
| 6 | read the readers that take a block or a row whole, with a third helper | the table below | 21 places, 1 wrong |
| 7 | `a_message_without_an_id_is_named_by_nothing_of_a_transient_answer` on `79d092b482` | `left: "opencode-hash-1515084b1ff0ee17ecbc8396"` `right: "opencode-hash-b98e3de5d6766a218b9d3125"` | 2 names for 2 answers of equal length; each row keeps the fixed word |
| 8 | `the_name_of_an_unnamed_answer_stands_nowhere_below_the_data_home` on `79d092b482` | `left: {"data/eidnara/context/store.db-wal: ...", "...store.db:block_identities.mid: ...", "...store.db:made_copies.payload inflated: ...", "...store.db:tags.block_id: the hash in the id opencode-hash-30989f86406644d5beeba51a"}` `right: {}` | 4 places hold the name; 0 hold the answer's text or its SHA-256; 0 of the run's log lines hold the name; with an id of its own 0 places |
| 9 | `the_id_of_an_unnamed_call_of_an_answer_stands_nowhere_below_the_data_home` on `79d092b482` | `PASS [ 2.172s]` | the hash in `synth-tool-..` is served once and stands in 0 places and 0 requests to the summarizer |
| 10 | the three tests and a fourth on the prototype `443a7cbead` | `Summary [ 3.422s] 5 tests run: 5 passed` (with the tree's test for the result) | 4 places to 0; 2 names to 1 |
| 11 | the whole in-process run on the prototype's tree | `Summary [ 106.664s] 4868 tests run: 4868 passed (3 slow), 19 skipped` | 0 failed |
| 12 | `cargo clippy -p daemon -p memory-store --all-targets --all-features --locked -- -D warnings`; `cargo fmt --all -- --check` on the prototype's tree | `Finished dev profile ... in 1m 48s`; no output | exit 0, exit 0 |
| 13 | probe: two rows of the model without ids that differ only in what they say, on the default branch's code | `PROBE names=["a1", "opencode-hash-1515084b1ff0ee17ecbc8396", "opencode-hash-b98e3de5d6766a218b9d3125", "u1"] committed=true`, listed and unlisted | 2 names, served |
| 14 | the same probe on the prototype | unlisted as in 13; listed: `unexpected handler error invalid_params: message id "opencode-hash-1f2fd00d9143828de87058bb" appears twice in the window` | 1 name, the pass refused |

A first run of the prototype failed clippy (`usage of bool::then in filter_map`, `crates/daemon/src/transient.rs:188`) and the format check (the place of the test module in `lib.rs`); both are corrected in `443a7cbead`, and `79d092b482` alone does not pass the format check for that module line.

### Cases in which the statement was not met

1. A row of OpenCode without an id that answers a transient result: 96 bits of a SHA-256 over what the answer says stand as the row's name in `block_identities.mid`, `tags.block_id`, a fold's retained publication and the write-ahead log (rows 7 and 8). Needs a row with neither `info.id` nor `id`; not reached by OpenCode's own messages.

No other case in 390 reads by field and 21 whole readers.

### Sentences of the documents that a run contradicts (all by case 1)

- `README.md`, Configuration: "Eidnara writes no text and no digest of such a tool's result, or of the model's first answer to a request that carried it: not into the session's stored history, a summary, a captured source, a memory, a log or a temporary file."
- `docs/host-wire-protocol.md`: "The daemon neither writes nor summarizes that content, and writes no digest of it, but for a memory or note write that a call of the answer makes and that Section 7.21 does not refuse."
- `docs/portable-contract.md`, Deployment: "The daemon writes neither the content of a transient answer, including reasoning and call arguments, nor a digest of that content under the data root, into a log or into a temporary file".
- `assets/eidnara.schema.json`, `retention.transient_tools`: "No text and no digest of such a result, or of the model's first answer to a request that carried it, is stored, summarized or captured".

### The 22 functions that ask the mark themselves (67 reads)

| file | function | line | reads | the words by which it asks |
| --- | --- | --- | --- | --- |
| `history_summarizer_chunk.rs` | `build_chunk` | 574 | 1 | kept( |
| `history_summarizer_chunk.rs` | `text_parts` | 1449 | 6 | transient shown_text( |
| `history_summarizer_chunk.rs` | `tool_parts` | 1510 | 3 | transient kept_input( shown_outcome( |
| `history_summarizer_chunk.rs` | `tool_pairs` | 1542 | 2 | kept_input( |
| `lib.rs` | `cached_boundary_messages` | 21004 | 8 | transient shown_text( shown_outcome( withheld |
| `lib.rs` | `sel_kind_for_flat` | 21085 | 3 | kept_input( |
| `memory_capture/failures.rs` | `command_results` | 1426 | 3 | withheld |
| `named_files.rs` | `used_by_calls` | 433 | 3 | transient withheld |
| `tail_hygiene.rs` | `measure_tail_hygiene` | 818 | 13 | transient TRANSIENT_DIGEST |
| `transform.rs` | `from_message_reusing` | 259 | 2 | transient |
| `transform.rs` | `apply_once` | 4540 | 1 | transient withheld |
| `transform.rs` | `enforce_block_identity` | 7477 | 1 | transient withheld |
| `transform.rs` | `new_terse_text_compression_units` | 8333 | 2 | transient |
| `transform.rs` | `system_content_for_m0` | 8616 | 1 | .marks( |
| `transform.rs` | `sel_item_from_flat` | 9045 | 3 | kept_input( |
| `transform.rs` | `absent_shape_fingerprint` | 9193 | 1 | kept( |
| `transform.rs` | `newest_todo_call_is_withheld` | 9349 | 1 | transient withheld |
| `transform.rs` | `new_frozen_strip_units` | 12741 | 1 | transient .hold( |
| `wire.rs` | `kept_digest` | 193 | 1 | transient kept_digest( TRANSIENT_DIGEST |
| `wire.rs` | `shown_text` | 212 | 4 | transient withheld |
| `wire.rs` | `project_messages_from_state` | 354 | 1 | transient kept_digest( .marks( .hold( TRANSIENT_DIGEST |
| `wire.rs` | `flatten_block` | 603 | 6 | transient |

### The readers that take a block or a row whole (read by hand)

| place | what it takes | where it goes | verdict |
| --- | --- | --- | --- |
| `codec/opencode.rs` `message_key` | SHA-256 of a row without an id, 24 hex, less the results of listed tools | the message's `mid`: identity rows, tag rows, a fold's publication, `meta.newest_live_block_id`, block ids in log lines | **ungated** for a transient answer (case 1) |
| `codec/json.rs` `synth_tool_id` | 12 hex of a hash of a call's arguments, for a call without an id | the served response; two log lines print a call id | run: 0 places (row 9); the log lines not reached |
| `wire.rs` `canonical_block_receipt` | each block serialized and hashed | `FlatBlock.bytes`, `content_hash` | gated: the stored identity is `kept_digest` |
| `transform.rs` `ServedMessage::from_message_reusing` | the message serialized; SHA-256 of each served block | the response; in-memory fingerprints | serves; gated at `transform.rs:3459-3466` |
| `transform.rs` `system_content_for_m0` | the text of a system message | covered-system rows | gated by `tools.marks` (8618) |
| `transform.rs` `block_identity_hash_prefix` | the identity vector, 12 hex | a log line (7116) | gated: made of kept digests |
| `transform.rs` `trailing_blank_identity_replays_stored`, `window_shows_session` | a message cloned and projected with no marks | compared in memory | size |
| `lib.rs` `TransformSnapshot::Ready` | the whole request kept past the pass | memory; the wrapup reads it | gated at `lib.rs:9646`, `9652` |
| `memory_capture.rs` `capture_checkpoint` (`source_digest`, `PendingText::of`) | a message's text copied and digested | capture queue rows | gated at 2664 |
| `memory_capture/failures.rs` | command line and output copied | a failure record | gated at 1470, 1566 |
| `source_capture.rs` `offer` | the native window cloned | source units | gated at 526, 531 |
| `memory_capture/held.rs` | fragments held; SHA-256 of message ids | memory; the queue once shown durable | gated at 199-200 |
| `lib.rs:13380`, `13389`, `12747` | a page digest over the messages; a length | compared with the sender's digest | size |
| `lib.rs` `cached_boundary_messages` and its token cache | counts and a durable outcome by `content_hash` | memory | size; holds an excerpt of a listed result in memory |
| `lib.rs:8089` `{outcome:?}` | the summarizer's state with a chunk fingerprint | a log line | gated: the fingerprint is ids, kinds, lengths through `kept` |
| the response encoders, `NativeOutputStore` | messages cloned and re-encoded | the response; the last served output in memory | serves |
| `WireError`, `TransformError` | display text | the response and a trace line | ids, kinds, ordinals alone |
| `#[instrument]`, `{:?}` of a block or a message, a serialized `FlatBlock` or request | none in production code | | |
