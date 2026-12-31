**Slice B: 35 functions, 0 UNGATED, 0 UNKNOWN.** Every function either decodes the request's native rows into blocks, compares a served block with its native row in memory, or renders served blocks into `response.native_messages`. Read-only tracing; nothing was run.

| Function(s) | file:line | Verdict | Evidence |
|---|---|---|---|
| UNGATED / UNKNOWN | none | | |
| `update_part_from_block`, `render_block_as_part`, `render_tool_pair_as_part`, `render_media_part`, `output_status_text`, `output_attachments` | codec/opencode.rs:1127, 1311, 1368, 1387, 1417, 1448 | SERVES | Called only on the encode path (opencode.rs:945-982, 1206, 1275-1279, 1493-1507). Its one production entry is `encode_opencode_shared` (481) at lib.rs:17356, and the result becomes `response.native_messages` (lib.rs:17384). |
| `render_synthetic_todo_pair` | opencode.rs:1209 | SERVES | One caller, opencode.rs:521; needs both messages `meta.synthetic` and a `synthetic_todo_` id; the part goes into the encoded row. |
| `block_matches_meta` | opencode.rs:1104 | SIZE | Kind and id test plus `text.is_empty()`; alignment predicate (889, 893). |
| `media_from_part`, `tool_output_from_part` | opencode.rs:774, 802 | SERVES (decode) | The census "reads" are struct literals that build blocks from the native part. Callers 346, 674, 840, and an in-memory equality at 1472. Blocks go to `request.messages` (lib.rs:17265-17266) or the attach-time sidecar (lib.rs:17358). |
| `opaque_block` | codec/json.rs:43 | SERVES (decode) | Constructor; decode callers opencode.rs:351, 367 and pi.rs:1049, 1053, 1130, 1134. |
| `decode_rows` | codec/pi.rs:201 | SERVES (decode) | Line 220 is a `starts_with` test; line 222 stores `line.len()`. See point 4. |
| `pi_tool_result_output`, `pi_media_from_part` | pi.rs:1708, 1854 | SERVES (decode) | Build blocks from `message.content`; callers 1153, 1045, 1750, equality at 1817. |
| `block_matches_meta_of` | pi.rs:636 | SIZE | Kind and id test plus `text.is_empty()`. |
| `part_decodes_to`, `assistant_part_decodes_to`, `is_text_block`, `tool_call_part_decodes_to`, `tool_result_decodes_to`, `tool_output_decodes_to`, `media_part_decodes_to` | pi.rs:791, 809, 842, 850, 886, 919, 976 | SIZE | Boolean equality of a served block with its native part. Callers `native_decodes_to` (425, which replays the row `Arc`) and `rewrite_parts_in_place` (550-554). |
| `rewrite_single_block`, `update_pi_message_content`, `update_tool_result_message`, `update_content_part`, `render_block_as_content_part`, `render_tool_result_content`, `render_tool_result_block`, `output_text`, `render_media_part` | pi.rs:463, 1323, 1418, 1459, 1578, 1782, 1800, 1836, 1873 | SERVES | Called only under `encode_pi_rows` (405; sites 428-437, 479-509, 591-601, 1239-1257, 1366-1412, 1454, 1514-1529, 1623, 1795). Sole production caller lib.rs:17345, then `response.native_messages`. |
| `matches` (`DecodedContent::matches`), `holds_float_zero`, `media`, `opaque` | codec/sidecar.rs:307, 365, 372, 376 | SIZE | Booleans. `matches` compares served text with the native part's text, else `canonical_text` strings in memory (234, 315, 351). The only block digest, `decoded_block_fingerprint`, is `cfg(test / test-support)` (247). |

## Point 1: where rendered rows go

They go only to `response.native_messages` (lib.rs:17384), which is taken at lib.rs:12383 and used three ways:

- **Boolean:** `native_carries_user_hint` (12384-12389).
- **In-memory keep source:** `NativeOutputStore` (lib.rs:3024-3108) is a `HashMap` of each session's last served output, used as the next pass's `previous` source for the edit recipe. Its two log lines carry session id and byte counts (3071, 3093).
- **The response:** `NativeOutput::measure` and `respond_transform` (12418, 12514; passthrough 12531-12552) write the recipe segments.

I found no store row, file, log line or model request on this path. `edit_recipe.rs` has no log or file call. The codec files have none either, except one debug-build assertion that prints call ids (opencode.rs:591-599).

Source capture is offered the request's rows (`parsed.native_messages`, lib.rs:11193), cut by `cut_from` and `without_results` (source_capture.rs:525-534). It never sees the rendered rows.

## Point 2: the sidecar

`DecodeSidecar` (sidecar.rs:50) holds, per message: `mid`, ordinal, role, `raw` (an `Arc` of the request's native row), `stable_key`, block metas, and for OpenCode the decoded blocks. It is memory only.

- **OpenCode:** built as a temporary inside the attach call and dropped with it (lib.rs:17356-17361). In that mode text blocks hold empty text (opencode.rs:306).
- **Pi:** `decode_rows` builds one and `derive_pi_window` drops it (pi.rs:189). `encode_pi_rows` uses none.

The type derives `Serialize`, but no production code outside `codec/` names it. Transient content sits in it (raw rows, decoded results) for the length of the attach. A digest enters only as the `mid`/`stable_key` of an id-less OpenCode message (point 3).

## Point 3: `without_results` at opencode.rs:159

`message_key` (opencode.rs:154-166) is the decoder's message id: `info.id`, else `id`, else `opencode-hash-` plus 24 hex of SHA-256 over the row. The call removes listed tools' results from the hash input, because the id becomes `IngressMessage.mid` (280, 398) and so a key of store rows. Callers: opencode.rs:188-190, 280 and transient.rs:538.

**Fields the OpenCode decoder reads result content from:**
- `state.output`, `state.error`, then `part.output`, `part.error` (668-670).
- `state.metadata.output` of an interrupted call (603-606) and `state.error` (616).
- `state.attachments`, `part.attachments` (804-806): each attachment whole as `rawAttachment` (831), plus its `mime`, `mimeType`, `type`, `filename`, `name`, `data`, `url` (774-799, 832-846).

Not result content: `state.status`/`status` (1548), `tool`/`toolName`/`name` (1541), `callID`/`callId`/`id` (636), `state.input`/`input`/`args` (630-633), `metadata.providerExecuted` (644).

**Fields the Pi decoder reads from a `toolResult` message:** `content[]` only. Each part is kept whole as `rawResultPart` (1744), plus its `type`, `text`, `mimeType`, `mime`, `data`, `url`, `filename` (1708-1780, 1854-1871). It also reads `isError`, `toolCallId`, `toolName` (1141-1153). `details` is not read.

**No finding.** Every result field lies under `output`, `error`, `attachments` or `content`, or under `metadata`, which `without_results` replaces with `{interrupted}` inside a result part (transient.rs:122-149, at any depth).

Three asymmetries, none with a sink found:
- **Name used.** `holds_a_result` names a Pi `toolResult` with OpenCode's `tool_name` (`tool`, then `toolName`, then `name`; transient.rs:169). The Pi decoder marks by `toolName` alone (pi.rs:1148). A Pi row with a string `tool` beside `toolName` is marked by one name and cut by the other. Pi's source adapter gates on `toolName` itself (harness_sources.rs:688-690).
- **Call input.** For a transient answer `cut_from` nulls `/state/input` only (transient.rs:379), while the decoder also accepts `part.input` and `part.args` (opencode.rs:632-633). In the OpenCode adapter's tool branch I saw only `state.input.questions` read (harness_sources.rs:355); I did not read the whole adapter.
- **Answer text in the hash.** `message_key` still hashes an id-less assistant row's text, reasoning and `state.input`. If that row is a transient answer, a 96-bit digest of it becomes its mid. I did not establish that the plugin can send a row without `info.id`.

## Point 4: `decode_rows` and `rewrite_single_block`

`decode_rows` (pi.rs:201-267) reads, per row: `id` and `message.role` (312), the content by role (270: `content`, `summary`, the bash fields), the adapter marks `userTyped` and `typedLine` (209-222), `api`/`provider`/`model`, `stopReason`, `timestamp`. It returns messages plus a sidecar. `derive_pi_window` keeps the messages, which reach `request.messages` through lib.rs:17279 and 17266. The mark is set later in `MessageProjection::project`. Nothing is written.

`rewrite_single_block` (pi.rs:463-520) handles the one served block of an edited row:
- A tool result writes `toolCallId`, `toolName`, `isError`, `content`.
- String content takes the block's text (482).
- A lone part is updated or re-rendered.

It returns `{id, message}` to `encode_pi_rows` (428), which goes to the response.

## Other observations

1. Result content is duplicated in `ResultBlock.provider_extras` (`rawAttachment`, opencode.rs:831; `rawResultPart`, pi.rs:1744). Part `metadata` and `cache_control` are copied into `WireBlock.provider_extras` (opencode.rs:740). A census keyed on content fields misses `provider_extras` readers. The ones I found outside codec and wire are chunk_text.rs:444 and transform.rs:14432 (booleans) and retained_size.rs (sizes).
2. `synth_tool_id` (json.rs:72) puts 12 hex of SHA-256 of a call's input into the call id when a part carries none (opencode.rs:636-641, pi.rs:1110). For a call in a transient answer that is a digest of withheld arguments in `FlatBlock.tool_call_id` (wire.rs:149). I did not trace that field to a row write.
3. `encode_new_row` (pi.rs:1565) ids each synthetic served Pi row by 24 hex of SHA-256 of its rendered message. The id goes to the response.
4. Pi `bashExecution` rows decode to a user-role Text block (pi.rs:283, 345-375). Neither `marks` nor `holds_a_result` applies, so their output is kept even with `bash` listed.
5. A running OpenCode tool part yields no ToolResult block (opencode.rs:660). Partial output under `state.metadata.output` stays in the raw row, and `without_results` still drops it.
6. Decode refusals carry no block content (pi.rs:138-164; opencode.rs:105).
