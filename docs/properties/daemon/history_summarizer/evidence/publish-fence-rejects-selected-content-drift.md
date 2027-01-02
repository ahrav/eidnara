# publish-fence-rejects-selected-content-drift

## Discovery trigger

The task asked what token or version guards the publish. The module header calls
it "a pinned ordinal-range chunk snapshot with fail-loud fingerprint
verification" (`history_summarizer.rs:1-6`), which suggests the fingerprint is the guard.
Reading the fingerprint's own doc showed it deliberately cannot detect a
same-length content edit, so something else must be doing the work. It is the
block-identity vector, and it is checked in a different crate from the one whose
header advertises the fingerprint.

## Evidence trail

### The fingerprint is structural only

`crates/daemon/src/history_summarizer.rs`:

- `:140-143` the doc: "The fingerprint intentionally records byte lengths rather
  than content bytes: insertion/removal and type/id changes alter the
  fingerprint, while unrelated metadata drift and same-length content edits do
  not stale a snapshot."
- `:151-160` `compute_chunk_fingerprint` joins `id:kind:byte-length` pieces with
  `|`, no hashing, "so mismatches are readable in diagnostics". At
  `0ff62b29a` this no longer holds: `bdf564e3a` (#859 PR C) returns the
  SHA-256 hex digest of that join (`crates/daemon/src/history_summarizer.rs:166-173`),
  so a mismatch names two digests, not item fields. The inputs, and so the
  blindness to same-length edits, are unchanged (doc at `:155-158`).
- `:363-372` `verify_chunk_fingerprint` is an equality check.
- `:1260-1263` it runs before each fire attempt.
- `:448-460` it runs again at the top of `publish_validated_chunk`, abandoning the
  matching firing before returning the mismatch.

So the fingerprint catches insertion, removal, and id or kind change, and nothing
else.

### The content guard

`crates/daemon/src/history_summarizer_chunk.rs#measured` pins one
`HistorySummarizerSelectedMessageIdentity` per non-synthetic message in the chunk range,
each carrying that message's `block_identities` from
`projection.identity_by_mid`. A message with no known identity aborts the fire
(`MissingBlockIdentity` in `crates/daemon/src/history_summarizer_chunk.rs#assemble_history_summarizer_firing`), so the
vector is either complete over the range or absent entirely.

`crates/memory-store/src/lib.rs`, inside the publish transaction:

- `:12074` the predicate comparison includes
  `meta.history_summarizer.selected_range_identities == predicate.selected_range_identities`,
  which proves the durable row still describes this firing.
- `:12081-12084` the comment that separates the two roles: "`chunk_fingerprint`
  remains a readable structural diagnostic; exact content freshness is verified
  using the durable block identities. An empty vector means the firing predates
  selected-range identity persistence, so it cannot establish that the selected
  content is still current." `bdf564e3a` removed this comment; at
  `0ff62b29a` the predicate comparison, the empty rejection, and the per-mid
  comparison are in `crates/memory-store/src/lib.rs#publish_history_summarizer_chunk`.
- `:12085-12089` rejects outright when `predicate.selected_range_identities` is
  empty. This is a separate, earlier rejection from the per-mid comparison.
- `:12090-12113` for each selected entry, reads the session's `block_identities`
  row for that mid (the durable form of `meta.block_identity_by_mid`, written by
  `sync_block_identities` at `:9611`), compares its `identities` against
  `entry.block_identities`, and rejects with the offending mid named.

Both rejections are `PublishTxnOutcome::FenceRejected`, which the module maps to
`HistorySummarizerPublishError::FenceRejected` (`:9525-9527`) and then abandons **without**
arming the failure cooldown (`history_summarizer.rs:533-547`), so a retry on a fresh
snapshot is admitted immediately.

### What the fence does not cover

The vector covers only mids inside the pinned range. `history_summarizer.rs:2422`
`tail_identity_extension_during_await_still_publishes` establishes that a tail
extension past the range is deliberately permitted and still publishes. The
counterpart, `:2323`
`selected_range_identity_drift_during_await_rejects_without_cooldown`, and
`:2942` `reattach_equal_length_identity_drift_rejects_before_publish`, establish
that an in-range change rejects. `:2942`'s name states the sharpest case: the
change was equal-length, so the fingerprint matched and only the identity vector
caught it.

## Failure scenario

Without the identity fence, this sequence publishes a summary of text the user has
since changed:

1. A firing pins ordinals 1 to 40 and their byte lengths.
2. The producer takes several minutes.
3. The harness rewrites message 17 in place with a same-length edit, for example a
   redaction that replaces characters rather than removing them. The block
   identity changes; the fingerprint does not.
4. The publish commits. The history_segment covering 17 now summarizes the old text,
   and the fold hides the new text behind coverage.

When this was written a publication stored the raw messages too, as they stood at assembly time. Since D98
(`docs/DECISIONS.md`) it stores its summaries alone, so nothing recovers the replaced text. The summary would describe
content the session no longer contains.

The empty-vector rejection covers a different case: a durable row written by an
older build that did not persist identities. Admitting it would publish with no
content freshness proof at all.

## Timing windows and dependencies

The window is the entire producer run, which is bounded per attempt by
`DEFAULT_AWAIT_TIMEOUT` (600 s, `history_summarizer_producer.rs:30`) plus
`RECOVERY_REDRAIN_TIMEOUT` (60 s, `:31`). Minutes, in other words, during which the
harness is free to mutate any message.

Dependencies:

- `meta.block_identity_by_mid` must be maintained by the transform path on every
  pass, and must change when content changes. That is `codec/sidecar.rs`'s
  `stamp_block_identity`, which the scope map records as having zero tests of its
  own (`scope-map-and-risk-ranking.md:358-364`). The fence is exactly as strong as
  that stamping.
- The comparison is by value on `Vec<BlockIdentity>`, so ordering matters. Whether
  the projection guarantees a stable order per mid is not established here.

## What a test must construct

1. Reject case: a configured model chain, a fired run, and a store mutation to
   `meta.block_identity_by_mid` for one selected mid during the await. The existing
   tests use a commit hook on the producer double to do this; reuse that seam.
   Assert `FenceRejected`, no history_segment appended, and no failure cooldown armed.
2. Empty-vector case: construct a durable `AwaitingProducer` row with
   `selected_range_identities: vec![]` and drive a publish. Assert the rejection
   fires at `memory-store:12085-12089` before the per-mid loop.
3. Permitted case: extend the tail past the pinned range and assert the publish
   still commits, pinning the deliberate carve-out so a future tightening is a
   conscious change.
4. Coverage marker for the vulnerable window: assert the two independent
   preconditions, that a firing reached `AwaitingProducer` and that at least one
   in-range mid was mutated during the await, rather than asserting a wrong publish.

## Investigation log

### Q: The fence covers only mids inside the pinned chunk range. Is permitting a tail extension safe?

- Sources examined: `crates/memory-store/src/lib.rs#publish_history_summarizer_chunk`;
  `crates/daemon/src/history_summarizer_chunk.rs#measured`;
  `crates/daemon/src/history_summarizer.rs:2422-2462` (the permitting test) and
  `:2995-3063` (the rejecting test);
  `crates/daemon/src/history_summarizer_validate.rs:525-556` (terminal boundary and
  discard-last healing).
- Findings: an extension past `chunk.end_index` cannot change any pinned identity,
  so the fence is silent by construction. Whether the extension matters depends on
  the validated terminal boundary: `history_summarizer_validate.rs:529-534` refuses a
  terminal boundary that splits a completed tool arc, and the discard-last healing
  at `:539-556` pops the last history_segment when the lookahead is within
  `BOUNDARY_HEALING_SLACK` (`:19`, `:554`). Those are the mechanisms that would
  have to be wrong for an extension to cause a bad fold.
- Missing evidence: whether `BOUNDARY_HEALING_SLACK = 2` is sufficient when the
  tail extended during the await, and whether the reattach path's
  `force_keep_last_history_segment: false` (`lib.rs:4767`) interacts badly with an
  extension. Both are validation-semantics questions.
- Conclusion: unresolved, needs cross-lens reconciliation with the sibling
  validation lens. This lens establishes that the fence is silent on extensions and
  that the silence is deliberate; whether the validator covers the gap is not this
  lens's call.

### Q: Does #859 PR C's digest fingerprint change this record?

- Sources examined: `git show bdf564e3a -- crates/daemon/src/history_summarizer.rs
  crates/memory-store/src/lib.rs`; `crates/daemon/src/history_summarizer.rs:155-173`
  and `crates/memory-store/src/lib.rs#publish_history_summarizer_chunk` at `0ff62b29a`.
- Findings: The fingerprint is now a SHA-256 hex digest of the same
  `id:kind:byte-length` join, compared by equality, so it is no longer a
  readable diagnostic and still cannot see a same-length edit. The
  block-identity fence and the empty-vector rejection are unchanged.
- Missing evidence: None.
- Conclusion: resolved with answer: the guarantee holds; only the
  "readable diagnostic" evidence is superseded.

### Q: What does the fence see of a transient tool's result (#2054)?

- Sources examined: `crates/daemon/src/wire.rs#kept_digest`,
  `crates/daemon/src/tool_outcome.rs#shown_outcome`, and
  `crates/daemon/src/transient_tests.rs#a_listed_tools_result_is_stored_in_no_row`.
- Findings: The identity entry of a transient result is the fixed word
  `transient`. The selected range copies the entry, so the comparison is equal
  whatever the result says by then, also where a completed result has become a
  failed one: `kind_tag` is `tool_result` for both. The chunk fingerprint counts
  no byte of such a block. The summary holds none of the result's text: the
  summarizer is shown the call, the status, the size and the fixed words
  `output withheld` (#2491), which an edit cannot make stale. Where a pass
  between the fire and the commit changes the entry between a digest and the word, as under a list that newly takes a
  result that was kept, the entries differ and the commit is rejected. A result that already has the
  word keeps it when its tool is named, and since #2423 whatever the list names, but for a word that has the mark of an
  unreadable list, whose repair changes the word or the mark and so rejects the commit; a shell line that the user ran in
  Pi, and what was read of a file that they gave with a message, go by the list alone. A pass
  that meets the message with a late blank stores the entries of the new list
  too, without the blank
  (`crates/daemon/src/transform.rs#a_strip_of_a_message_stays_beside_a_transient_result`).
  An earlier build has no rule for the word: over a store of this one it takes
  each live message with such a result for edited once, lets go of what it froze
  of that block and of a fold over it that no request has held, and stores the
  digest from then on.
- Missing evidence: no test fires a run between two lists, so what the fence does there is read from the code.
- Conclusion: resolved with answer: the fence is silent on such an edit by
  design, since the daemon keeps nothing to compare it with. The summary can hold
  a stale status or size, or name the result with the call that it answered
  before. The call's own block keeps its digest, so an edit of that is seen. Since
  #2073 the same holds of a transient answer: its text, its reasoning and its calls
  have the fixed word, and the chunk fingerprint counts no byte of them
  (`crates/daemon/src/history_summarizer_chunk.rs#the_fingerprint_of_a_chunk_counts_nothing_of_a_transient_result`).
  Since #2361 it holds of a summary that the harness made itself, while a tool is
  listed (`crates/daemon/src/transient.rs#is_a_summary`): the summarizer is shown
  the size of its text. A block more, or one of another kind, is seen.
  Since #2362 it holds of a shell line that the user ran in Pi while the list takes `bash`
  (`crates/daemon/src/wire.rs#kept_digest` and `crates/daemon/src/wire.rs#kept`). There the summary can also hold a
  stale command or end of the line, which the summarizer is shown beside the output's size
  (`crates/daemon/src/transient_tests.rs#a_shell_line_of_the_persons_own_is_kept_as_a_result_of_bash_is`).
  Since #2667 it holds of a user's text that holds a file given with the message, and of the image or `data:` file part
  of one, while the list takes `read` (`crates/daemon/src/transient.rs#marks`). In Pi that text holds the typed words too,
  so the summary can also hold words that an edit has replaced since.

### Q: What does the fence see of an answer that a person typed into a result (#1324)?

- Sources examined: `crates/daemon/src/wire.rs#typed_digest`, `crates/daemon/src/transform.rs#shows_no_change`,
  `crates/daemon/src/transform.rs#relisted`,
  `crates/daemon/src/history_summarizer_typed_answers_tests.rs#the_identity_of_a_result_tells_a_typed_answer_from_the_same_words_chosen`,
  `crates/daemon/src/transient_tests.rs#a_fold_publishes_nothing_once_what_was_typed_into_its_result_changes`,
  `crates/daemon/src/transform.rs#what_was_typed_and_is_chosen_now_takes_a_fold_that_no_request_has_held` and
  `crates/daemon/src/transform.rs#a_strip_of_a_message_stays_beside_a_transient_result`.
- Findings: The summarizer is shown what a person typed into OpenCode's `question` on a line of the user's, by places
  that stand in no byte of the result's block. The identity entry holds a digest of those places in a member of its own
  (`typed`), and of the answers' words too where the entry's digest is the fixed word though no list names the tool,
  since such an answer is shown. Two options chosen and the same words typed as one answer are the same bytes of
  output and two entries, and an answer that changes at its length inside a withheld result is another entry. The pass
  that meets either stores the new entry, beside a late blank that a frozen decision strips too, and the commit of a
  fold that was shown the old one is rejected. The entry of a result of `question` holds the member with nothing in it
  where nobody typed, so a change in either direction is an edit of the message, and a fold that no request has held
  goes as well. An entry that an earlier build stored has no such member, and the pass counts no edit over it; a tool
  that comes to be listed shows no change of what was typed either, since listing removes nothing stored before. Of a
  listed tool's
  answer the entry holds nothing, and the summarizer was shown nothing of it. A firing of an earlier build is not taken
  up again over a result with a typed answer: the chunk's fingerprint counts such a result
  (`crates/daemon/src/history_summarizer_typed_answers_tests.rs#the_fingerprint_of_a_chunk_counts_a_typed_answer`).
- Missing evidence: no test fires a run in one build and takes it up in another; the fingerprint's word is read from
  the code and its test.
- Conclusion: resolved with answer: the guarantee holds of what was typed too; of a listed tool's answer the fence is
  silent by design, as of the result that holds it.

### Q: What does the fence see of who wrote a text under the user's role (#2737, #1324)?

- Sources examined: `crates/daemon/src/wire.rs#marks`, `crates/memory-store/src/lib.rs#selects`,
  `crates/daemon/src/transform.rs#shows_no_change`,
  `crates/daemon/src/history_summarizer_not_typed_tests.rs#the_identity_of_a_users_text_holds_what_the_codec_knows_of_it`,
  `crates/daemon/src/transient_tests.rs#a_fold_publishes_nothing_once_a_text_comes_to_be_marked_as_added`,
  `crates/daemon/src/transient_tests.rs#a_row_of_an_earlier_build_takes_its_marks_up_and_the_fold_over_it_publishes`,
  `crates/memory-store/src/lib.rs#publish_takes_a_selection_without_marks_for_the_row_that_gained_them` and
  `crates/daemon/src/transform.rs#a_change_of_who_wrote_a_text_takes_a_fold_that_no_request_has_held`.
- Findings: The summarizer is shown which text of a user's message nobody typed by what the codec knows of the block,
  which stands in none of its bytes: that it was added, which part of a marked text is the typed line, and where a
  shell line's output or a given file's text stands. The identity entry of each text under the user's role that is not
  withheld holds that
  in a member of its own (`marks`), as letters and lengths, and the entry of no other block holds it. The same bytes
  typed and added are two entries. The pass that meets the other one stores it and counts an edit, so the commit of a
  fold that was shown the first reading is rejected and a fold that no request has held goes. An entry without the
  member is of an earlier build, which showed the marks by the same rules: the pass gives the row the member as the
  text stands, counts no edit and adopts nothing anew, and the fence takes a selection that holds no such member for
  the row that gained it, so the fold that an update finds under way publishes. The fence takes the member that says
  that nobody typed into a result of `question` in the same way, and rejects a selection without it where an answer
  was typed. The entry of a withheld text holds the fixed word and no mark, so the fence sees no change of it, as
  before (`crates/daemon/src/transient_tests.rs#a_change_of_a_transient_shell_line_under_a_fold_is_not_seen`).
- Missing evidence: the entry of an earlier build is made in the tests by taking the members out of the rows and the
  selection of this build; no test runs an earlier build.
- Conclusion: resolved with answer: the guarantee holds of who wrote a text too.
