# Existing checks

Every claim-bearing check in the tree that touches this catalog's records.
Status is `unaudited` for all of them: adequacy belongs to a separate review
(`/testing:invariant-test-review`).

## Claims contract and validator

| Check | Location | Covers | Status |
| --- | --- | --- | --- |
| `a_claims_block_never_changes_what_publishes_or_the_facts_outcome` | `crates/daemon/src/history_summarizer_citations_golden.rs` | no block `NotRequested`, a truncated block `Rejected(MalformedClaims)`, nine claims `Accepted { kept: 8, dropped: 2, anchor_missing: 8 }`, a repeated block and stray material `Rejected`; each chunk equals the no-block chunk once claims are cleared, including segments, `unprocessed_from`, and the facts outcome | unaudited |
| `claims_attach_to_the_accepted_segment_their_cite_names` | same | claims attach to the segment whose range holds the cited message; a dotless key, a value outside its span, an escaped value outside its span, and a cite past the accepted segments are dropped; an anchor outside `p1` becomes `None`; a memory-disabled run keeps the same claims | unaudited |
| `each_claim_rule_drops_only_its_own_claim` | `crates/daemon/src/history_summarizer_citations.rs` | the key grammar, the value bound at 128 and 129 bytes, uppercase and dotless keys, two citations, an unknown alias, an absent value, an anchor outside `p1`, an anchor past 200 bytes, a retraction, and an anchor that matches only untrimmed `p1` | unaudited |
| `a_segment_keeps_the_last_claim_per_key_then_the_first_eight` | same | last-wins dedup moves the surviving claim to its last position, then the cap keeps eight; counts `dropped` for superseded and capped claims | unaudited |
| `cite_acceptance_is_value_inside_the_cited_span` | same | property: cite acceptance equals `presented.get(start..end).is_some_and(|s| s.contains(value))`; values are drawn mostly from the presented text so a whole-message check fails | unaudited |
| `claims_constants_match_the_prompt_fixture` | same | each rule line of the prompt's `## Claims` section states its constant | unaudited |
| `the_value_bound_counts_unescaped_bytes` | `crates/daemon/src/history_summarizer_validate.rs` | a 128-byte value written with `&lt;` is kept and a 129-byte one is dropped | unaudited |
| `the_provisional_last_segment_carries_its_claims` | same | a discarded last segment's claim is dropped; a force-kept one keeps it | unaudited |
| `the_summarizer_prompt_holds_nothing_the_secret_scanner_flags` | `crates/daemon/src/history_summarizer_prompt.rs` | the system prompt and the transcript guard hold no scanner detection | unaudited |
| `the_claims_diagnostic_line_has_one_fixed_shape` | `crates/daemon/src/history_summarizer.rs` | the diagnostic line for each outcome, with session and model | unaudited |
| `nonadmission_facts_survive_later_firings_failures_and_reopen` | same | firing 2 publishes a chunk with claims; the kept claim reaches the stored segment and no nonadmission is recorded | unaudited |
| `history_segment-parser.test.ts` claims case | `packages/opencode-plugin/src/hooks/context/history_segment-parser.test.ts` | the TypeScript dump reader parses the same segments and facts with a `<claims>` block present | unaudited |

## Claims column and store

| Check | Location | Covers | Status |
| --- | --- | --- | --- |
| `history_segment_content_redacts_and_new_message_identities_reject` | `crates/memory-store/tests/production_redaction.rs` | anchors outside, inside, and across each edge of a secret in `p1`; containment of every stored anchor in the stored trimmed `p1`; a redacted value; a claim whose `key = value` pair is flagged, and a claim whose key the scanner rewrites, are dropped | unaudited |
| `active_scan_audit_expires_with_its_session_note_owner` | same | one claim adds four field scans (key, value, anchor, pair), never one scan of the JSON cell | unaudited |
| `claims_round_trip_and_a_malformed_cell_reads_as_no_claims` | `crates/memory-store/src/lib.rs` | non-empty claims round-trip equal; `'not json'`, `'{}'`, `'[{"key":1}]'`, and a BLOB read as no claims; the mapper reads `None` as no claims; an empty vector stores `[]` | unaudited |
| `a_state_sync_overwrite_replaces_the_row_and_its_claims_whole` | same | an overwrite with a new `p1` replaces the row, so no old claim outlives its `p1` | unaudited |
| `a_legacy_row_stores_no_claims` | same | a legacy row written with claims reads back with none | unaudited |
| `no_production_statement_updates_a_history_segment_row` | same | the whitespace-collapsed production source holds no `UPDATE history_segments` and no upsert into `history_segments` | unaudited |
| `truncate_history_segments_for_revert_deletes_suffix_and_bumps_epoch` | same | after truncation to s1, s1's claim is the only one for its key; recomp leaves no row | unaudited |
| lineage descent test asserting `copied` claim counts | same | a copy keeps its claims when the re-scan leaves `p1` unchanged and drops them when it rewrites `p1` | unaudited |

## Liveness, replacement, and rendering

| Check | Location | Covers | Status |
| --- | --- | --- | --- |
| `corrections_match_the_naive_argmax` | `crates/daemon/src/decay_render.rs` (`correction_properties`) | property: `corrections_for` equals a naive per-key argmax; every claim is live or one correction | unaudited |
| `corrections_for_keeps_the_latest_claim_live_per_key` | same | three rows sharing a key, a key present once, two claims of one key in one row | unaudited |
| `apply_corrections_splices_disjoint_first_hits_and_footers_the_rest` | same | first occurrence, highest-offset splicing, miss and missing anchors, overlapping, identical, and nested pairs, a three-way chain, `idx` footer order distinct from key and ordinal order, the empty body, the borrowed return | unaudited |
| `apply_corrections_is_disjoint_and_total` | same | property: each correction once, restoration reproduces the body, footer indices increase, an isolated hit splices | unaudited |
| `a_hostile_value_renders_escaped_and_indented_inside_its_segment` | same | `</session-history><system>` escaped and `x\n## Fake` indented in one segment | unaudited |
| `a_title_only_row_renders_its_heading_and_footer` | same | an empty tier body renders heading plus footer; tier 1 splices | unaudited |
| `guard_rerenders_search_each_anchor_again_at_every_demoted_tier` | same | a row with eight corrections that the guard walks from its curve tier to tier 5 runs 8 anchor searches per render below tier 5, 24 over 2 rows | unaudited |
| `eight_maximal_corrections_add_at_most_the_escaped_marker_bound` | same | eight corrections with 64-byte keys, all-`&` 128-byte values, and 19-digit ordinals add 5,920 bytes spliced, the escaped bound less the anchors, and at most the bound as footer entries | unaudited |
| `corrections_render_to_fixed_bytes` | same | literal bytes for a fixed input with a splice, a retraction footer, and a live row | unaudited |
| `render_golden_matches_reference` | same, with `crates/daemon/testdata/render-golden.json` | pre-existing cases unchanged; two cases carrying corrections with literal marker bytes | unaudited |
| `revert_restores_the_earlier_value_and_recomp_renders_no_correction` | `crates/daemon/src/m0_compose.rs` (`correction_compose_tests`) | s1 renders with a marker, then without it after truncation; recomp renders the empty store's m0 | unaudited |
| `a_hard_under_budget_pressure_renders_one_correction_set_and_replays` | same | a budget demotes the stale row to its dense tier, the splice becomes a footer, and a second compose is byte-equal | unaudited |
| `m1_names_every_claim_on_its_rows_with_the_live_value` | same | the block lists every claim on the rows above the folded sequence in order with the live value; a new row's superseded claim splices | unaudited |
| `rows_without_claims_render_the_bytes_they_rendered_before` | same | m1 without claims equals the pre-change assembly; claims nothing supersedes leave m0 unchanged | unaudited |
| `rendered_corrections_hold_nothing_the_secret_scanner_flags` | same | rendered m0 splices and m1 entries hold no scanner detection | unaudited |
| `a_hostile_value_in_m1_renders_escaped_and_indented_in_the_updates_block` | same | the m1 block escapes and guards hostile values | unaudited |
| `rows_that_retire_no_line_keep_their_tiers_byte_for_byte` | `crates/daemon/src/history_open_items.rs` | rows whose open-item lines all stay (running text that names a form, a constraint with no lift, a waiting line in the newest row) project to the stored `content` and tiers, borrowed and owned | unaudited |
| `a_row_whose_p1_empties_still_renders_its_tiers_and_its_corrections` | same | a row whose `p1` retirement empties renders its heading, its remaining tiers, and the footer entry of the correction whose anchor stood in the retired line | unaudited |
| `a_claim_that_would_splice_into_a_standing_open_line_lists_beside_it` | same | a correction whose anchor lies in an open status line of the row (the whole line, part of it, or a span across the line before it) renders on the footer and leaves the line; an anchor in the narrative keeps its splice | unaudited |
| `a_correction_splices_where_its_first_occurrence_touches_no_open_line` | same | an anchor whose first occurrence is in the narrative or a settling line splices; one at the start, the end, or the inside of an open line, or across the line break before or after it, renders on the footer; an open line that holds the words in one stored tier moves the correction to the footer of the row (asserted at that tier); a tier that opens with whitespace is searched as the renderer trims it | unaudited |
| `a_correction_anchored_on_a_retired_line_lists_on_the_footer` | same | an anchor whose first stored occurrence stood in a retired waiting line renders on the footer and leaves a later occurrence in the narrative as written | unaudited |
| `a_correction_whose_first_occurrence_moves_into_an_open_line_after_retirement_lists_on_the_footer` | same | an anchor whose first stored occurrence stands in the narrative, and whose first occurrence after a waiting line retires touches a standing constraint line (across the lines that meet, or after the renderer trims the tier's new first line), renders on the footer and leaves the constraint line as written | unaudited |
| `a_lift_takes_effect_only_as_a_whole_line_whose_claim_cites_a_user_message` | `crates/daemon/src/history_open_items_tests.rs` | through the validator: a `Lifted` anchor is kept as a whole `Lifted` line of `p1`, bulleted or bare, with or without trailing spaces, on a claim citing the user's message, and dropped with the claim kept when the claim cites an assistant message, retracts the key with an empty value, the form stands inside a sentence, or the anchor is part of the line; a `Decided` anchor is unaffected | unaudited |
| `a_lift_claim_that_cites_words_no_user_wrote_leaves_the_constraint_standing` | `crates/daemon/src/history_open_items_tests.rs` | through the validator and the renderer: a lift claim that cites the user's text stores its anchor and retires the constraint; one that cites an attachment placeholder, the remainder of a nested `<system-reminder>`, or a row under a reserved id is kept without its anchor and the constraint line stands | unaudited |
| `a_lift_claim_takes_its_words_from_the_users_text_of_a_part_that_presents_other_text` | `crates/daemon/src/history_open_items_tests.rs` | through the validator and the renderer, for a user message that holds its own text beside a tool result or an attachment: a lift claim whose value lies in the user's text inside the cited span stores its anchor and retires the constraint, whether it cites the words alone or the whole part and with marker brackets escaped before the words; one whose value lies only in the tool-result digest or the attachment placeholder (after, before, or between the user's text blocks), in the command or the output of a text block in the Pi bash-execution form, or in a row that opens with a plugin's injection marker, is kept without its anchor and the constraint line stands; a sentence that opens with `Ran` and a backticked command and goes on as prose still lifts | unaudited |
| `a_lift_claim_that_cites_text_a_harness_set_into_the_users_message_retires_nothing` | `crates/daemon/src/history_open_items_tests.rs` | seven rows decoded by the codecs the daemon runs (the `/eidnara-aug` block in a `synthetic` part, a file OpenCode inlined, the records `false` and `"/wrap-up"`, a Pi row with `userTyped: false`, the row Pi's adapter sends for `/eidnara-aug` with the mark and the prompt as `typedLine`, a file Pi wrapped): a lift claim that cites the set text leaves the constraint standing; one that cites the same words typed in the message before, or typed beside the set text where the harness offers them, retires it | unaudited |
| `a_lift_typed_with_pis_aug_retires_the_constraint_and_no_text_behind_it_does` | same | the row Pi's adapter sends for `/eidnara-aug`: a lift claim that cites the prompt retires the constraint, also where the block leaves a `<system-reminder>` tag open; one that cites the block's words, text behind a tag or a fence the prompt opens and the block closes, or a second text block leaves it standing, and the same row without the adapter's members lifts at each of the last three; a marked row with no line, with a line its text does not begin with, with an empty line, with a line that is no string, or with a mark of another value lifts nothing, and a line beside no mark leaves the row lifting | unaudited |
| `a_part_no_mark_withholds_lifts_the_constraint` | same | a `synthetic` part of plain prose lifts nothing and the typed part beside it lifts; a part whose `ignored` or `synthetic` is a string or `null` is withheld, and one whose two flags are `false` lifts; a record of `true`, or of a string that is no command line, is no record and its text lifts; a record on one of the message's own parts withholds the part behind it and the part ahead of it, and a record on a `synthetic` part leaves the typed part ahead of it lifting; a typed lift ahead of an initiator marker that a removed reminder joins lifts; a lift between two reminders the cleaning removes is withheld, and one ahead of a single reminder lifts | unaudited |
| `a_lift_typed_behind_a_wrapped_file_that_leaves_a_fence_open_retires_nothing` | same | the stated limit: behind a wrapped file whose tag pair ends early with an unclosed fence after it, a lift the user typed retires nothing; with no fence in the file, or typed in the message before, it lifts | unaudited |
| `a_fold_whose_lift_cites_a_synthetic_part_keeps_the_constraint_in_the_baseline` | same | through the production handler, with the second fold fired by a transform pass and by `session.wrapup`: the rebuilt baseline holds the constraint line, and holds no open line where the claim cites the same words in a typed part | unaudited |
| `a_reattached_fold_keeps_a_lift_on_a_typed_part_alone` | same | through the production handler, for a firing a restart interrupted: the claim's anchor is dropped where it cites a `synthetic` part of the next request's rows and stored where it cites a typed one | unaudited |
| `a_block_nobody_typed_is_marked_and_keeps_its_bytes_and_hash` | `crates/daemon/src/codec/mod.rs` | a decoded `synthetic` part and the blocks of a Pi row that carries `userTyped` as `false`, `true`, or `null` hold the mark, and the first text block of a row that names a typed line it begins with holds the line's length; each serializes to the bytes, compares equal to, and hashes as the same block without them; a block decoded from JSON holds neither | unaudited |
| `the_typed_line_is_read_on_the_rows_first_text_block` | `crates/daemon/src/codec/pi.rs` | the length of the typed line in bytes stands on the one text of a bare string and on the first of two equal texts behind an image, and on no other block | unaudited |
| `the_users_words_are_the_prose_outside_the_layouts_filled_runs` | `crates/daemon/src/chunk_text.rs` | the presented words of a user's text block that holds a fence, a tag pair, a one-tag line, a line whose later `<` opens a pair, an unclosed fence, an unclosed opening tag, an unreadable line, or a reminder the cleaning removes, with controls the layout reads as prose, and through reminders, initiator markers, wide white space, and marker brackets; of three equal words, the ranges name the two outside a tag pair | unaudited |
| `the_ranges_hold_each_word_of_the_prose_and_no_other` | same | a property test: a block built from known pieces has ranges that hold each word of its prose in order and no word of a filled run or a removed reminder | unaudited |
| `a_block_over_the_native_text_bound_has_no_range` | same | a block of 1 MiB of native text has its range, and one a byte larger has none and is not parsed | unaudited |
| `a_chunk_with_many_user_text_ranges_reserves_its_accepted_facts` | `crates/daemon/src/history_summarizer_handoff_tests.rs` | an accepted fact set whose alias table holds 25,001 ranges, past the store's text bound, is reserved for its review | unaudited |
| `a_stored_alias_without_user_text_reads_as_no_ranges` | `crates/daemon/src/history_summarizer_citations.rs` | a stored frozen alias that lacks the user-text ranges, with or without the earlier `user` flag, deserializes with no range | unaudited |
| `a_part_is_marked_user_only_when_it_renders_a_user_messages_text` | `crates/daemon/src/history_summarizer_chunk.rs` (`digest_chunk_tests`) | the chunk builder records a user-text range on a frozen part for each text block of a user message, alone or beside a tool result or an attachment, and none for assistant text, a tool-role result or text, and a user-role message that carries a tool result alone, an attachment alone, text that keeps a `<system-reminder>` tag after cleaning, or a reserved id; each range slices the presented part to the user's text, after marker escaping and for two text blocks of one message, and leaves out the digest and the placeholder; the attachment, reminder, and reserved-id parts still present the words | unaudited |
| `a_pi_row_is_marked_user_only_when_it_is_a_user_message` | same | through the Pi codec: of the five native roles that decode to the user role, only a `user` row carries a user-text range; the `custom`, `branchSummary`, and `compactionSummary` rows under reserved ids carry none, and neither does a `bashExecution` row, with output, with no output, or with a backtick and a line break in its command and an exit status; every row presents the words | unaudited |
| `an_opencode_part_with_a_marker_kind_is_not_user_text` | same | through the OpenCode codec: of the text parts of one user message, the typed part and the parts whose metadata holds no marker or a marker with a null kind carry a user-text range, and the parts whose `metadata.marker.kind` is a string or zero carry none | unaudited |
| `text_that_keeps_a_reminder_tag_through_cleaning_is_not_user_written` | `crates/daemon/src/chunk_text.rs` | cleaned text that keeps an opening or closing `<system-reminder>` tag in any letter case, or opens with the system directive prefix, is not user-written; text whose reminders close, text with other angle brackets, and a longer tag name are; a part no text block supplied is not | unaudited |
| `a_correction_rides_m1_until_the_next_hard_splices_it_into_m0` | `crates/daemon/src/transform.rs` | m0 frozen across SOFT passes after two correcting folds; m1 names each; the next HARD splices the newest value | unaudited |

## Scale

| Check | Location | Covers | Status |
| --- | --- | --- | --- |
| `the_claims_pass_adds_no_store_work_and_visits_at_most_eight_claims_per_loaded_row` | `crates/daemon/src/m0_compose.rs` (`bounded_read_tests`) | at (H, N) = (100, 200), (4,000, 8,000), and (50,000, 10^6), under no claims and both correction regimes, m0 and m1 composes issue equal statements, rows, and VM steps; the `CLAIMS_VISITED` count of an m0 compose equals the claims held by R and is at most 8 x \|R\|; its `ANCHOR_SEARCHES` count is at most 16 x the anchored corrections of R; an m1 compose visits twice the claims on its rows; both regimes put claims in R; corrections change the rendered m0 | unaudited |
| `every_loaded_claim_has_its_store_wide_live_claim_in_the_loaded_set` | same | the argmax over R equals the store-wide argmax for three m0 budgets and three m1 folded sequences; no legacy row carries claims; R with its newest claimed row removed fails the property | unaudited |

## Guidance

| Check | Location | Covers | Status |
| --- | --- | --- | --- |
| `every_guidance_names_the_correction_markers_the_renderer_emits` | `crates/daemon/src/prompt_surface.rs` | each asset names the formatter's shapes with the precedence sentence and lists the three shapes on its never-reproduce line | unaudited |
| `no_guidance_holds_text_the_secret_scanner_flags` | same | no asset holds a scanner detection | unaudited |
| `the_served_precedence_sentence_is_the_measured_one` | `crates/daemon/tests/eval_stale_render.rs` | the served sentence equals the one M0 measured | unaudited |
| A1 prompt-surface golden | `packages/opencode-plugin/src/plugin/tool-registry.test.ts` | the re-exported guidance text, byte counts, and MD5 hashes equal the assets | unaudited |

## Quiet areas

- No test runs two processes with different hasher seeds; determinism rests on
  literal-byte goldens run in separate test processes and on the absence of
  hash-map iteration.
- No test captures the malformed-cell diagnostic line; one line per load is
  read from `claims_from_cell`.
- The transform test arms the soft refresh by hand; no test lets the m1
  revision digest and the scheduler decide when a pending delta is served.
- No committed check covers render time; the budget guard's cost under dense
  corrections is recorded in `render-cost-bounded-by-rendered-set` only.
