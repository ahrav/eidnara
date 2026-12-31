OUTSIDE explore: result table, part 2 of 2 (the 103 functions that read content and do not ask the mark themselves)

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h382 (explore, system), for the source's statement O3.3, default branch at `33bded449b`. Part 1 is `OUTSIDE-explore-result-table.md`. Each row is one function of the daemon's production code that reads content of a window's block by a field and does not name the transient mark in its own body: the file under `crates/daemon/src/`, the function, the line where it begins, how many reads the compiler named in it, the verdict, and the evidence. `SERVES`: decodes the harness's rows or renders the response. `SIZE`: a length, a shape, a boolean, or an in-memory memo. `GATED`: a caller asks the mark before the bytes reach a place that keeps. `NEVER`: the block read cannot be transient. No row is `UNGATED`. The same table stands on the branch as `outside/h382/census/table.tsv`.

| file | function | line | reads | verdict | evidence |
| --- | --- | --- | --- | --- | --- |
| `codec/json.rs` | `opaque_block` | 43 | 3 | SERVES | decode: builds a block from a native part |
| `codec/opencode.rs` | `media_from_part` | 774 | 2 | SERVES | decode: builds a block from a native part |
| `codec/opencode.rs` | `tool_output_from_part` | 802 | 5 | SERVES | decode: builds a block from a native part |
| `codec/opencode.rs` | `block_matches_meta` | 1104 | 2 | SIZE | kind and id test, text.is_empty() |
| `codec/opencode.rs` | `update_part_from_block` | 1127 | 9 | SERVES | encode into response.native_messages (lib.rs:17384) |
| `codec/opencode.rs` | `render_synthetic_todo_pair` | 1209 | 3 | SERVES | encode; the daemon's own synthetic pair |
| `codec/opencode.rs` | `render_block_as_part` | 1311 | 9 | SERVES | encode into response.native_messages |
| `codec/opencode.rs` | `render_tool_pair_as_part` | 1368 | 1 | SERVES | encode into response.native_messages |
| `codec/opencode.rs` | `render_media_part` | 1387 | 2 | SERVES | encode into response.native_messages |
| `codec/opencode.rs` | `output_status_text` | 1417 | 11 | SERVES | encode into response.native_messages |
| `codec/opencode.rs` | `output_attachments` | 1448 | 7 | SERVES | encode into response.native_messages |
| `codec/pi.rs` | `decode_rows` | 201 | 1 | SERVES | decode; a starts_with test and a length |
| `codec/pi.rs` | `rewrite_single_block` | 463 | 1 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `block_matches_meta_of` | 636 | 2 | SIZE | kind and id test, text.is_empty() |
| `codec/pi.rs` | `part_decodes_to` | 791 | 1 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `assistant_part_decodes_to` | 809 | 3 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `is_text_block` | 842 | 1 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `tool_call_part_decodes_to` | 850 | 1 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `tool_result_decodes_to` | 886 | 2 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `tool_output_decodes_to` | 919 | 11 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `media_part_decodes_to` | 976 | 2 | SIZE | boolean: a served block equals its native part |
| `codec/pi.rs` | `update_pi_message_content` | 1323 | 1 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `update_tool_result_message` | 1418 | 2 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `update_content_part` | 1459 | 8 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `render_block_as_content_part` | 1578 | 9 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `pi_tool_result_output` | 1708 | 7 | SERVES | decode: builds a block from message.content |
| `codec/pi.rs` | `render_tool_result_content` | 1782 | 8 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `render_tool_result_block` | 1800 | 5 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `output_text` | 1836 | 10 | SERVES | encode_pi_rows into response.native_messages |
| `codec/pi.rs` | `pi_media_from_part` | 1854 | 2 | SERVES | decode: builds a block from a native part |
| `codec/pi.rs` | `render_media_part` | 1873 | 2 | SERVES | encode_pi_rows into response.native_messages |
| `codec/sidecar.rs` | `matches` | 307 | 1 | SIZE | boolean: served text equals the native part's, in memory |
| `codec/sidecar.rs` | `holds_float_zero` | 365 | 12 | SIZE | boolean |
| `codec/sidecar.rs` | `media` | 372 | 1 | SIZE | boolean |
| `codec/sidecar.rs` | `opaque` | 376 | 3 | SIZE | boolean |
| `crates/memory-store/src/lib.rs` | `bare` | 345 | 1 | SERVES | constructor of a ToolOutput |
| `history_summarizer_archive.rs` | `block` | 61 | 1 | SIZE | bytes().len() of a block |
| `history_summarizer_chunk.rs` | `message_part` | 1394 | 2 | GATED | its texts come through text_parts and tool_parts, which ask (1454, 1460, 1520, 1531); its own read is one equality |
| `history_summarizer_chunk.rs` | `media_placeholder` | 1485 | 1 | GATED | called from text_parts behind `BlockKind::Media(_) if block.transient => None` (1460) |
| `history_summarizer_chunk.rs` | `says_no_word` | 1743 | 2 | SIZE | boolean |
| `injection.rs` | `of` | 317 | 2 | SIZE | hashes a to-do call's list in memory and compares it with the stored list's hash; writes a message id |
| `memory_capture.rs` | `native_texts` | 2102 | 1 | GATED | capture_checkpoint passes over `request.transient_answers.include(mid)` (2664); assistant texts alone |
| `memory_capture/failures.rs` | `text_of` | 599 | 4 | GATED | `is_withheld: answers.include(mid)` (1470) and `tools.matches` (1566) |
| `memory_capture/failures.rs` | `single` | 600 | 2 | GATED | inside text_of |
| `named_files.rs` | `named_paths` | 298 | 1 | NEVER | the user's typed text; a call's use asks `answers.include` (472) |
| `retained_size.rs` | `opaque_block_heap_bytes` | 174 | 3 | SIZE | heap bytes |
| `retained_size.rs` | `media_block_heap_bytes` | 181 | 2 | SIZE | heap bytes |
| `retained_size.rs` | `result_block_heap_bytes` | 189 | 4 | SIZE | heap bytes |
| `retained_size.rs` | `output_kind_heap_bytes` | 198 | 7 | SIZE | heap bytes |
| `retained_size.rs` | `tool_output_heap_bytes` | 210 | 1 | SIZE | heap bytes |
| `retained_size.rs` | `kind_heap_bytes` | 215 | 8 | SIZE | heap bytes |
| `tail_hygiene.rs` | `get` | 164 | 1 | SIZE | in-memory memo keyed by the block's hash; behind `if block.transient` (886) |
| `tail_hygiene.rs` | `insert` | 192 | 1 | SIZE | in-memory memo; behind `if block.transient` (886) |
| `tail_hygiene.rs` | `media_content` | 457 | 2 | GATED | measure_tail_hygiene takes a transient block by its tag row's count and the fixed word (886-905) |
| `tail_hygiene.rs` | `tool_output_content` | 574 | 10 | GATED | `!block.transient &&` (852) and the branch at 886 |
| `tool_outcome.rs` | `pieces` | 96 | 2 | GATED | reached through shown_outcome (chunk 1531, lib.rs 21052); lib.rs:21044 keeps a durable outcome of every result in the in-memory token cache |
| `tool_outcome.rs` | `from_output` | 147 | 8 | GATED | as pieces |
| `tool_outcome/shape.rs` | `classify` | 50 | 1 | SIZE | returns a shape; no caller in the library outside its tests |
| `transform.rs` | `block_counts_for_coverage` | 3174 | 1 | SIZE | opaque kind name |
| `transform.rs` | `continuation_summary_anchor` | 3699 | 3 | NEVER | a text block of the first message, role user; stores the raw content_hash (4587, 4607) |
| `transform.rs` | `validate_lineage_anchor` | 3761 | 2 | SIZE | compares the hex hash with the stored one in memory |
| `transform.rs` | `protected_tail_floor_ordinal` | 8551 | 1 | SIZE | token estimate gives an ordinal |
| `transform.rs` | `log_reasoning_drop_seed_skips` | 8723 | 1 | SIZE | kind test; the line carries block id and session id (8733) |
| `transform.rs` | `split_user_text_drops` | 8767 | 1 | SIZE | kind test |
| `transform.rs` | `consumed_pending_drop_ids` | 8787 | 1 | SIZE | kind test |
| `transform.rs` | `new_reduction_units` | 8880 | 1 | GATED | stored payload is `[dropped]` or made of `block.kept_input(input)` (9052) |
| `transform.rs` | `first_uncovered_live_block` | 9161 | 1 | SIZE | id and ordinal |
| `transform.rs` | `tag_mint_block_key` | 9472 | 1 | SIZE | SHA-256(id, content_hash) into an in-memory memo (9464) |
| `transform.rs` | `taggable_source` | 9781 | 10 | GATED | the one use that reaches a row is `source_bytes: block.kept(source)` (9648) |
| `transform.rs` | `tagged_block_kind` | 10015 | 3 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `tool_output_text` | 10052 | 7 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `prepend_tag_to_tool_output` | 10067 | 7 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `temporal_block_kind` | 10095 | 1 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `user_hint_block_kind` | 10107 | 1 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `channel1_block_kind` | 10119 | 2 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `append_channel1_to_output` | 10133 | 7 | SERVES | apply_tag_overlay_to_message edits the response |
| `transform.rs` | `is_system_reminder_transport_message` | 10285 | 1 | NEVER | user-role text; boolean |
| `transform.rs` | `compute_active_overlay_decisions` | 10380 | 2 | GATED | kind tests; tag mints pass `block.kept(source)` (9648) |
| `transform.rs` | `maybe_decide_live_user_hint` | 10562 | 1 | NEVER | the authored user tail |
| `transform.rs` | `user_hint_message_text` | 11453 | 1 | NEVER | the authored user tail; matched in process, not stored |
| `transform.rs` | `newest_tool_result_for_channel1` | 12417 | 1 | SIZE | shape test; the stored row holds a block id and counts |
| `transform.rs` | `tool_result_can_carry_channel1` | 12441 | 5 | SIZE | shape test |
| `transform.rs` | `is_metadata_block` | 12529 | 1 | SIZE | boolean for a strip unit whose payload is a sentinel |
| `transform.rs` | `is_ignored_block` | 12547 | 2 | SIZE | boolean |
| `transform.rs` | `is_dropped_placeholder_block` | 12604 | 2 | SIZE | boolean |
| `transform.rs` | `whole_system_injected` | 12620 | 1 | SIZE | boolean; the cleaned text is skipped by `transient_answers.hold` (12805) |
| `transform.rs` | `has_meaningful_content` | 12638 | 1 | SERVES | boolean inside apply_surface_strips |
| `transform.rs` | `is_structural_noise` | 12660 | 2 | SERVES | boolean inside apply_surface_strips |
| `transform.rs` | `image_block_is_large` | 12670 | 3 | SIZE | boolean |
| `transform.rs` | `apply_surface_strips` | 12925 | 6 | SERVES | writes into the rebuilt response alone |
| `transform.rs` | `projection_reasoning_ineligible_arc_ids` | 13053 | 1 | SIZE | kinds and arc ids |
| `transform.rs` | `renderer_transition_shapes` | 13247 | 2 | SIZE | kinds; stores enum classes (13362) |
| `transform.rs` | `full_drop_tool_ids` | 13389 | 3 | SIZE | ids removed from the served output |
| `transform.rs` | `build_output_with_tags` | 14034 | 5 | SERVES | response.messages (7190) |
| `transform.rs` | `is_sentinel_invisible_text_block` | 14672 | 1 | SIZE | boolean |
| `transform.rs` | `is_reasoning_ignored_block` | 14676 | 1 | SIZE | boolean |
| `transient.rs` | `is_mark` | 503 | 2 | SIZE | opaque kind name |
| `wire.rs` | `text` | 174 | 2 | SERVES | accessor; its 4 callers are counted as their own rows |
| `wire.rs` | `bytes` | 183 | 1 | SERVES | accessor; its 1 caller is counted as its own row |
| `wire.rs` | `is_host_summary` | 230 | 1 | SIZE | a flag of the message |
| `wire.rs` | `reduced_block` | 528 | 3 | SERVES | renders a reduced block into the response |
| `wire.rs` | `text_from_message` | 594 | 1 | SIZE | no caller in the library outside its tests |
| `wire.rs` | `fingerprint_from_projected_wire` | 753 | 3 | GATED | from_message_reusing withholds by `block.transient` (transform.rs:329); in-memory served fingerprints |
