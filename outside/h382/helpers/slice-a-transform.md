No row in this slice is UNGATED or UNKNOWN. All paths are in `crates/daemon/src/transform.rs` unless another file is named.

| function | line | verdict | evidence |
|---|---|---|---|
| `taggable_source` | 9781 | GATED | Its only use that reaches a row is `tag_mint_inputs_from`: `source_bytes: block.kept(source)` at 9648, and `token_count` at 9647 is a count. Other callers take a kind, a boolean, a token count or an in-memory compare (9089, 9501, 9559, 9770, 9811, 9842 with `block.transient \|\|` at 9847, 11936). |
| `new_reduction_units` | 8880 | GATED | Its own read is a kind test (8895). The stored payload comes from selection: constant `[dropped]`, or `skeleton_payload`/`edit_marker_payload` of a call input (selection.rs:607-634). That input is `block.kept_input(input)` at 9052. |
| `compute_active_overlay_decisions` | 10380 | GATED / SIZE | Reads `wire` only to test "is Text" on authored user messages (10459, 10532). Tag mints pass 9648. Temporal marks hold a time gap (10497). |
| `continuation_summary_anchor` | 3699 | NEVER-TRANSIENT | The block is a Text block of the first message, role `user` (3704). `marks` matches ToolResult alone (transient.rs:98). Answers mark blocks of assistant messages alone (transient.rs:235, 277, 495). The raw SHA-256 is stored: 4587, 4607, memory-store lib.rs:14805. |
| `maybe_decide_live_user_hint`, `user_hint_message_text` | 10562, 11453 | NEVER-TRANSIENT | The message is the authored user tail, role `user` (10306-10327). Only its Text blocks are joined (11458). |
| `is_system_reminder_transport_message` | 10285 | NEVER-TRANSIENT | User-role Text only; returns a boolean. |
| `validate_lineage_anchor` | 3761 | SIZE | Compares the hex hash with the stored one in memory (3810-3819). Error texts carry block id and ordinals; logged at 4778. |
| `tag_mint_block_key` | 9472 | SIZE | SHA-256(id‖`content_hash`) goes into `TagMintFrontierMemo.block_keys` (9464) in a process static (9734, 10401-10419). It has no Serialize and no store call. |
| `log_reasoning_drop_seed_skips` | 8723 | SIZE | Kind test; the line carries block id and session id (8733). |
| `renderer_transition_shapes`, `projection_reasoning_ineligible_arc_ids` | 13247, 13053 | SIZE | Kinds, call ids, arc ids. Stored: enum classes (13362). Logged: arc ids (7134-7140). |
| `full_drop_tool_ids` | 13389 | SIZE | Kinds, call ids and frozen-unit kinds give ids removed from the served output (14115). |
| `newest_tool_result_for_channel1`, `tool_result_can_carry_channel1` | 12417, 12441 | SIZE | Shape tests. The stored `Channel1AppendRow` holds a block id and a reminder built from token counts and tag numbers (11813, 12474). |
| `protected_tail_floor_ordinal` | 8551 | SIZE | Local token estimate of `bytes` gives an ordinal in meta (6619). |
| `split_user_text_drops`, `consumed_pending_drop_ids` | 8767, 8787 | SIZE | Kind tests give drop ids. |
| `first_uncovered_live_block`, `block_counts_for_coverage` | 9161, 3174 | SIZE | Opaque kind name; callers use id and ordinal (6046). |
| `whole_system_injected`, `is_dropped_placeholder_block`, `image_block_is_large`, `is_metadata_block`, `is_ignored_block` | 12620, 12604, 12670, 12529, 12547 | SIZE | Booleans that decide strip units whose payload is the sentinel (12788, 12857, 12878, 12887). |
| `is_sentinel_invisible_text_block`, `is_reasoning_ignored_block` | 14672, 14676 | SIZE | Booleans; the stored payload is "" or a blank count (13742, 13926). |
| `has_meaningful_content`, `is_structural_noise` | 12638, 12660 | SERVES | Booleans used inside `apply_surface_strips` only. |
| `tagged_block_kind`, `tool_output_text`, `prepend_tag_to_tool_output` | 10015, 10052, 10067 | SERVES | Reached only from `apply_tag_overlay_to_message` (9957), which edits the response message (9268, 14172, 14280). |
| `temporal_block_kind`, `user_hint_block_kind`, `channel1_block_kind`, `append_channel1_to_output` | 10095, 10107, 10119, 10133 | SERVES | Same caller. |
| `apply_surface_strips` | 12925 | SERVES | Writes into `rebuilt` only. The units it reads come from `new_frozen_strip_units` (12741). |
| `build_output_with_tags` | 14034 | SERVES | Output goes to `response.messages` (7190). `served_output_fingerprints` withholds by `tools.marks` and `holds_an_answer` (3459-3466, 328). |

**1. Tags.** A tag row of a transient block holds its block id, its kind, a token count computed from the withheld text (9647), and empty source bytes. It holds no digest.
- The check at 9771 (`count_as_it_stands`) is a read-side count. No path to a stored tag passes it.
- The storage gate is `block.kept(source)` at 9648, and every stored tag passes it. `commit_transform` takes `pending_overlays.tag_mints` (7062-7069, 7099), built at 10423 from `tag_mint_inputs_from` alone.
- The store has three inserts into `tags` and no update: the commit (memory-store lib.rs:13129), the lineage copy of existing rows (15020), and `mint_or_get_tags` (11566), which only tests call.
- The `TagRow`s built at 11852 and 11871 have empty source and are not committed.
- The frontier memo keeps a digest of every block, transient ones included, in process memory only.

**2. Reductions and frozen sets.** No text or digest of a transient block reaches a frozen unit from these functions.
- `red:` units: `[dropped]`, or a payload from a Null input for a call in a transient answer (9052).
- `cav:` units (compressed text): skipped by `block.transient` at 8361.
- `strip:system_injected_block` (cleaned text): skipped by `req.transient_answers.hold` at 12805. Only Text blocks are cut there, so results are not involved.
- Other strip units: sentinel, "", or a blank count.
- Transition marker: enum classes.

**3. Logs.** No log line in or near these functions carries content or a digest. `reportln!` writes to stderr. The lines carry block ids (8733), arc ids (7135), a tool call id and indexes (13608-13611, from the belt called at 14351), and anchor id and ordinals (4778). There is no `tracing::` call in this range.

**4. Overlays and channel 1.** No text of a transient answer or result is used as a query or stored with an overlay decision.
- The auto-search query is the Text of the authored user tail. It is matched in process against `load_history_segment_candidates` (10705-10729). There is no embedding and no model call, and the query is not stored.
- The stored hint row is a block id plus text cut from stored history segments (10622-10626).
- A `question` result is a ToolResult block, so `user_hint_message_text` never reads it, also where it shares a user-role message with typed text.
- Channel 1 picks the newest tool result by shape, and that result can be transient. Its text is touched only in the served copy.

**5. Lineage anchor.** The anchor is the last Text block of the first message, role `user`, beginning "This session is being continued from a previous conversation" (3699-3739). That block cannot be transient under the present marks. The code stores the raw `content_hash`, not `kept_digest()`, so only the role protects it.

**Other things noticed**
- **Belt path drops the answer mark.** `drop_later_tool_uses` rebuilds a message with `ServedSlot::Rendered(rendered, None)` (13701), so `holds_an_answer` is false for a transient answer that lost a duplicate tool call. Its 128-bit hash prefixes and lengths then enter the in-memory `DerivedState` only. The stored and logged `FirstDivergence` (divergence.rs:25-36; 7086, 7127) holds ids, kind and `approx_token_depth`, so no digest is written. The size is counted and a change shows as `ContentChanged`, which the comment at 3420 says does not happen.
- **Harness summaries are never marked.** `is_the_models` excludes `meta.summary` (transient.rs:495), and a Claude Code continuation text is user-role. An assistant-role summary text is taggable, so its text enters a tag row (9648). The anchor message is skipped at 9632, but its SHA-256 is stored. Such a summary can restate a transient result. This is outside the rule's two classes, and I did not trace what a harness writes there.
- **In-memory digests.** `ServedMessage.block_fingerprints` holds full digests of every served block, transient ones included (290-324). I found no write of them in transform.rs. Their use in lib.rs and dispatch.rs is outside this slice.
