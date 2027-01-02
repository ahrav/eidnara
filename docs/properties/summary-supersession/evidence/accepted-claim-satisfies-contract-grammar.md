# accepted-claim-satisfies-contract-grammar

## Discovery trigger

Specification #835 Property Catalog record
`accepted-claim-satisfies-contract-grammar`, derived at `265df096`, with its
authority in D-4: `check_claim_set` checks key grammar, value bound,
citation and value substring, anchor, then last-wins dedup, the cap of 8,
and `idx` as array position. D-2 fixes the grammar and bounds. Milestone
ticket #838 names the faults: uppercase and dotless keys, a 129-byte value
after unescaping, a value not in its cited span, and duplicate keys.

## Evidence trail

`crates/daemon/src/history_summarizer_citations.rs::is_claim_key` accepts a
key of at most `CLAIM_KEY_MAX_BYTES` that contains a dot and whose
dot-separated parts are non-empty runs of `[a-z0-9_-]`, which is the D-2
grammar.

`crates/daemon/src/history_summarizer_citations.rs::check_claim_set` drops a
candidate, in order, for a bad key or a value over `CLAIM_VALUE_MAX_BYTES`;
a cite that does not split into exactly one citation with no trailing text;
an alias the frozen table does not resolve; a cited range that is not a span
of the presented bytes containing the value; and an alias ordinal outside
every accepted segment. It keeps the anchor only when it is non-empty,
within `CLAIM_ANCHOR_MAX_BYTES`, and contained in the segment's trimmed
`p1`. An anchor that reads as a `Lifted` status line
(`crates/daemon/src/history_open_items.rs::is_lifted_line`) is kept only
when the value is non-empty, the value lies inside the cited span within one
of the alias's `user_text` ranges, and the anchor is a whole `Lifted` line of
that `p1` (`lifted_line_of`); otherwise the claim is dropped, as is a claim
whose anchor reads as such a line and fails the bound or the containment, or is
the line of another key than the claim's, also where the claim's value is right. A
claim on the whole line of another key whose value a line of that `p1` that is no
`Lifted` line holds too, not within a longer word, is kept and stores no anchor. A
claim under the key of a `Lifted` line of that `p1` is dropped too unless its
kept anchor reads as the `Lifted` line of its key, whatever anchor it offers
or none, so the claim of a refused lift stores no value for its key. Of two
claims that lift one key, the one that cites the later message stays, and of
two that cite one message the one on the earlier `Lifted` line. Any other later
claim for a key removes the earlier one, then each
segment is truncated to `CLAIMS_PER_SEGMENT`. The position in the vector is
the index.

`crates/daemon/src/chunk_text.rs::user_text_ranges` computes the ranges for
`crates/daemon/src/history_summarizer_chunk.rs::message_part`: the byte
ranges the presented part gives the prose of each text block of a user-role
message outside the reserved `eidnara:` id space whose cleaned text passes
`is_user_written`. Attachment placeholders and tool-result digests lie
outside every range. `text_parts` gives no native text, and so no range, for
a block that carries the mark `WireBlock::not_typed` or that
`chunk_text::is_typed_text` rejects; the block's presented text stays, and
`crates/daemon/src/history_summarizer_chunk.rs#not_typed_range` names what of it
stands in a text mark, `[not typed: "…"]`. Of a block with the mark
`WireBlock::not_typed` that also holds a typed line (`WireBlock::typed_line_bytes`),
`text_parts` gives the native text and that line's length: `is_typed_text`,
`is_user_written`, and the prose reading then judge the line's bytes as if
nothing stood behind them, so the text behind the line has no range and closes
no tag or fence the line opens. Of a user's text that holds a transient given file
(`WireBlock::given_file`) it gives the text with the file's size in the file's place,
and counts the typed line by that text. Where such a file of Pi's is kept and holds more than blanks, the presented text has the mark around it and the
native text has none: `text_parts` says where the words behind the file begin, the ranges are laid along the part's end,
and none lies ahead of those words.
`is_typed_text` rejects two forms of native text. The
first is the form `crates/daemon/src/codec/pi.rs#bash_execution`
writes, read by
`crates/daemon/src/memory_capture.rs::is_pi_bash_execution_text`; a Pi
`bashExecution` row decodes to one such text block, so it has no range. The
second is text that opens with a marker
`crates/daemon/src/transform.rs::is_system_injected_text` reads as injected
by a plugin. The chunk builder holds no harness name, so both forms are
left out for every harness, where memory capture leaves the first out for
`pi` sources. A text block that holds a plugin's marker after the user's
own words keeps its range. `is_typed_text` also leaves out a block whose
`opencode` namespace holds a non-null `metadata.marker.kind`:
`crates/daemon/src/codec/opencode.rs::block_with_extras` copies a native
part's `metadata` into that namespace, and the plugin's
`isMachineAuthoredPart`
(`packages/opencode-plugin/src/hooks/context/read-session-formatting.ts`)
reads such a part as machine-authored.

An answer that a person typed into OpenCode's `question` tool has ranges too,
though its message is the assistant's.
`crates/daemon/src/history_summarizer_chunk.rs#answers_parts` presents each
answer of a message on a part of its own, behind the tool's line, and gives
`user_text_ranges` the answer as a typed text, so the prose reading judges it
as it judges a typed block, by the shape of its words too. `crates/daemon/src/history_summarizer_chunk.rs#typed_answers`
reads the answers by the places that the OpenCode codec names on the result's
block (`WireBlock::typed_answers`), which
`crates/daemon/src/harness_sources.rs#question_answers` proves from the call's
record and never from a search of the output. An option that the user chose
stays in the result's digest, which has no range, and a result of a tool that
the route's list names gives no such part.

The codec that derives the window sets `not_typed` on a decoded block whose
native part or row carries one of the marks memory capture's source adapters
read, through the helpers of `crates/daemon/src/harness_sources.rs` those
adapters call: `own_text` and `opencode_not_typed` for OpenCode,
`pi_not_typed` for Pi. The OpenCode record on one of a user message's own text
parts marks each of its text parts; a part with `ignored: true` decodes to an
opaque block, which has no range. A Pi row without `userTyped` is unmarked;
that holds for an `{id, message}` row too, which gives capture no source for
want of a `type`, so its text may lift. The codec sets `typed_line_bytes` on
the first text block of a Pi row whose `typedLine` `pi_typed_line` admits,
which needs `"userTyped": false` beside it, and only where that block begins
with the line; a `typedLine` it refuses changes nothing of how the row reads.
Both members are `#[serde(skip)]` and
the block's equality leaves them out, so its JSON, hashes, and stored
fingerprints stay, and a block decoded from JSON is unmarked.

`crates/daemon/src/memory_capture.rs::Prose::user_prose` gives the prose
ranges of the native text, and capture's `quotes_user_written_text` reads
the same function. `chunk_text::presented_prose` maps them through the
cleaning, the normalization, and the marker escape in one pass, and gives no
range for a text whose presented length it does not reproduce. The pass counts
the marker escape's width alone, since the other two replacements of
`crates/daemon/src/history_summarizer_chunk.rs#escape_native` put one byte in the
place of one: a space for a control character, and a `[` for the `<` of a tag of
the transcript's block. A block of more
than 1 MiB of native text is not parsed and has no range, since the layout
asks for scratch by the line; of a marked block the typed line alone is parsed
and counted. The fold
applies none of capture's rules for a statement. The reading has two limits of
the layout, and capture's `quotes_user_written_text` reads the layout the same
way. Set text can still lift: in the one text Pi stores for `/eidnara-aug`, where
its row reaches the daemon with no mark, as an `{id, message}` row does, a
code fence the typed prompt never closes ends at a line inside the block that
is nothing but a run of the same character at least as long, and a tag pair the
prompt opens runs to the last line that closes its name, also where that line
stands inside the block; a lift's words behind that line read as prose. And
typed text can be withheld: a file Pi wrapped whose tag pair ends early at a
closing line that joins another opening, with an unclosed fence behind it,
withholds the prompt typed behind the wrapper.

`crates/daemon/src/history_summarizer_validate.rs::parse_claims` unescapes
each child element before the checks, so the bounds count unescaped bytes.

After acceptance, the store drops a claim whose key the secret scanner
rewrites (`crates/memory-store/src/lib.rs::prepare_claims`, commit
`0231f2f4`), so a stored key is never a redacted placeholder. The
rewritten-key case in
`crates/memory-store/tests/production_redaction.rs::history_segment_content_redacts_and_new_message_identities_reject`
exercises this.

Tests for the `Lifted` anchor rule:
`crates/daemon/src/history_open_items_tests.rs::{a_lift_takes_effect_only_as_a_whole_line_whose_claim_cites_a_user_message,
a_lift_claim_that_cites_words_no_user_wrote_leaves_the_constraint_standing,
a_lift_claim_takes_its_words_from_the_users_text_of_a_part_that_presents_other_text,
a_lift_claim_that_cites_text_a_harness_set_into_the_users_message_retires_nothing,
a_part_no_mark_withholds_lifts_the_constraint,
a_lift_typed_behind_a_wrapped_file_that_leaves_a_fence_open_retires_nothing,
a_fold_whose_lift_cites_a_synthetic_part_keeps_the_constraint_in_the_baseline,
a_reattached_fold_keeps_a_lift_on_a_typed_part_alone}`,
`crates/daemon/src/history_open_items_tests.rs#a_lift_typed_with_pis_aug_retires_the_constraint_and_no_text_behind_it_does`,
`crates/daemon/src/history_open_items_tests.rs#a_claim_on_the_lifted_line_of_another_key_takes_the_place_of_no_claim`,
`crates/daemon/src/codec/mod.rs::tests::a_block_nobody_typed_is_marked_and_keeps_its_bytes_and_hash`,
`crates/daemon/src/codec/pi.rs#the_typed_line_is_read_on_the_rows_first_text_block`,
`crates/daemon/src/chunk_text.rs::tests::{the_users_words_are_the_prose_outside_the_layouts_filled_runs,
the_ranges_hold_each_word_of_the_prose_and_no_other,
a_block_over_the_native_text_bound_has_no_range}`,
`crates/daemon/src/chunk_text.rs#a_typed_line_keeps_its_range_ahead_of_text_the_cleaning_changes`,
`crates/daemon/src/history_summarizer_not_typed_tests.rs#the_users_ranges_cover_the_typed_words_behind_a_mark`,
which checks the ranges that the rule reads and no claim,
`crates/daemon/src/history_open_items_tests.rs#a_lift_typed_as_an_answer_retires_the_constraint_and_a_chosen_option_does_not`,
`crates/daemon/src/history_summarizer_typed_answers_tests.rs#a_typed_answer_stands_on_a_line_of_the_users_behind_its_tools_line`,
which checks the ranges of an answer's part and of its tool's line, and `crates/daemon/src/history_summarizer_chunk.rs::digest_chunk_tests::{a_part_is_marked_user_only_when_it_renders_a_user_messages_text,
a_pi_row_is_marked_user_only_when_it_is_a_user_message,
an_opencode_part_with_a_marker_kind_is_not_user_text,
words_beside_a_withheld_file_are_the_users_as_ever}`.

Tests: `crates/daemon/src/history_summarizer_citations.rs::tests::each_claim_rule_drops_only_its_own_claim`
checks eleven candidates and asserts five kept with the exact anchors and
`Accepted { kept: 5, dropped: 6, anchor_missing: 3 }`.
`tests::a_segment_keeps_the_last_claim_per_key_then_the_first_eight` asserts
keys `k.1` through `k.8`, that the later `k.8` wins, and counts
`kept: 8, dropped: 3`. `tests::cite_acceptance_is_value_inside_the_cited_span`
is a proptest asserting acceptance equals
`presented.get(start..end).is_some_and(|span| span.contains(value))`.
`crates/daemon/src/history_summarizer_citations_golden.rs::claims_attach_to_the_accepted_segment_their_cite_names`
checks attachment by cite ordinal, an escaped value, a retraction, the
memory-disabled path, and a cite past the accepted segments.
`crates/daemon/src/history_summarizer_validate.rs::tests::the_value_bound_counts_unescaped_bytes`
keeps a 128-byte unescaped value and drops a 129-byte one.
`tests::the_provisional_last_segment_carries_its_claims` shows a claim citing
a discarded segment leaves with it and returns when the segment is
force-kept.

## Failure scenario

The model emits `postgres.port = 5433` citing a message that says 5432, or
cites a message whose whole text contains the value but whose cited span
does not. A whole-message containment check would keep it, and M2 would
render the invented value as the correction.

## Timing windows and dependencies

None. The check is pure over the candidates, the frozen alias table, and the
accepted segment ranges after discard-last.

## What a test must construct

One candidate per rule, each violating only that rule, in one call, so a
kept set that differs names the broken rule. A value lying inside the
presented text but outside the cited range. Duplicate keys and more than
eight distinct keys in one segment. A value whose escaped form exceeds 128
bytes but whose unescaped form does not.

## Investigation log

### Q: Should the codec carry OpenCode's per-part `synthetic` flag?

- Sources examined: `codec/opencode.rs::decode_rows`, `codec/pi.rs::decode_rows`,
  `harness_sources.rs::{own_text, untyped_mark, pi_units_within}`,
  `lib.rs::TransformRequest::ready_snapshot`, ticket #1528.
- Findings: at `42fe8162` a lift claim that cites the `/eidnara-aug` block, a
  file the harness inlined or wrapped, a command's body, or a row marked as
  typed by nobody retires the constraint. The snapshot `session.wrapup` folds
  from drops the native rows and keeps the decoded messages, which it shares,
  so the mark is still on them.
- Missing evidence: no live run in which a model wrote such a claim (0 of 16).
- Conclusion: resolved with answer: no for the CK form. The codec carries no
  per-block flag in the serialized CK block; it sets a mark on the daemon's
  decoded block, from capture's own test of a part, that is never serialized
  and takes no part in equality, and the chunk builder leaves such a part out.
  The CK bytes, the plugins' encoders and the stored block fingerprints are
  unchanged.

### Q: Does the implemented order match D-4?

- Sources examined: `check_claim_set`, D-4 in `/tmp/goal/835.md`.
- Findings: the order is key, value bound, citation and span, segment
  membership, anchor, dedup, cap, index. D-4 lists segment membership inside
  the citation rule; the code checks it after the span, which yields the
  same kept set because both drop the claim.
- Missing evidence: none.
- Conclusion: resolved with answer.

### Q: Does the element shape match the D-2 contract?

- Sources examined: D-2, `parse_claims`, the `## Claims` section of
  `crates/daemon/testdata/history_summarizer-system-prompt.txt`.
- Findings: D-2 writes the key as an attribute, `<claim key="...">`. The
  implemented prompt and parser both use a `<key>` child element. They
  agree with each other, so the model is judged by the rule it is given.
- Missing evidence: no recorded decision amending D-2 was found.
- Conclusion: unresolved, needs the spec text updated or the difference
  recorded as intended.

### Q: Do the named tests pass at HEAD?

- Sources examined: nextest run at `c38af85a` filtering the six tests.
- Findings: all pass.
  A mutation run replaced the span check in `check_claim_set` with
  `frozen.presented.contains(value)`. With that change
  `cite_acceptance_is_value_inside_the_cited_span` failed, and the file was
  restored.
- Missing evidence: none.
- Conclusion: resolved with answer: the tests pass, and the proptest fails
  against a whole-message containment check.

### Q: Is the store's rewritten-key guard load-bearing?

- Sources examined: `crates/memory-store/src/lib.rs::prepare_claims` at
  `a75ff925`; a mutation run that removed the `key != claim.key` guard.
- Findings: with the guard removed,
  `history_segment_content_redacts_and_new_message_identities_reject` failed
  because it stored 5 claims where it expects 4. The later pair check does not
  drop a claim whose key the scanner rewrote, so the guard is what drops it.
  The file was restored, and the test passes at `a75ff925`.
- Missing evidence: the test key does not match the key grammar, so whether a
  grammar-valid key can be rewritten stays open; the property is queued in
  `fault-map.md`.
- Conclusion: resolved with answer: the guard is load-bearing.
