# p5dep-daemon-bounds-rows-after-the-scope-filter

HEAD `3a3b916b7`; the `read.rs`, `admission.rs`, and `kernel_routes.rs`
references are re-verified at the #1209 branch tip, and the `read.rs` and
`admission.rs` references again at the #1513 branch tip, which adds the
matching page, and once more at `d9dbad4ac` of the #1531 branch, which
moves lines of both files. The references are resolved again for #1601, which
ranks a matching page's rows. Surface S2.

## Discovery trigger

Plan U1 "Patterns to follow: `crates/daemon/src/kernel_routes/read.rs#selected_rows`
for the scope-filtered decision read." (the plan cited line 185).
In the daemon read, `read_visible_page` is the only consumer
of the unbounded Kernel API that bounds its rows; `newest_page` reads
`visible_chunk_as_of_in_scope`, which ends a chunk by its row and payload
arguments. Lens: resource boundaries; C6.

## Evidence trail

- `read.rs:33-34` `MAX_READ_ROWS: usize = 8192`, doc: rows encode to ~500 bytes
  before payload; memory surfaces render at most ~100 rows per query.
- `read.rs:36-37` `MAX_READ_ROW_BYTES = MAX_WIRE_BODY_BYTES / 8`; doc: a page keeps its
  first row whatever it weighs and cuts at the first later row past the budget;
  a row encodes to under 31 MiB for texts without redaction placeholders.
- `read.rs:225-253` `ServingOrderLast` ordering: older `created_commit_seq`
  ranks greater; among equal commits, greater `object_id` ranks greater; the
  heap's max is the row a sort-then-truncate drops first.
- `read.rs:255-289` `NewestRows`: `push` pops when `len > cap` and sets
  `dropped`; `finish` returns `into_sorted_vec` and `dropped`.
- `read.rs:1092-1107` `read_visible`, which delegates through
  `read_visible_within` (`:1143-1155`) to `read_visible_page` (`:1231-1348`), the
  path of the capture read of the `memory` domain, of the classifier's
  named-id read, and of a `kernel.read` request with `object_ids`
  (`:1681-1698`). Each of these callers passes `MAX_READ_ROWS` and
  `MAX_READ_ROW_BYTES` as the caps. A `kernel.read` request with `matching`
  reaches it through `matching_page` (`:952-1090`). A page that does not rank
  its rows ahead of its reads takes the candidates
  of the Kernel's walk by id, a batch to a call, under the rows and the
  payload bytes it has left (`:1057-1071`), so it keeps at most
  `max_rows` rows, itself at most `MAX_READ_ROWS`, is cut by the same
  payload budget with its first row kept, and ends between two calls once the
  payloads and other stored texts of two rows or more pass that budget
  (`:1047-1051`;
  `a_matching_page_reads_on_at_its_text_budget_and_ends_one_byte_past_it`).
  A page asked with `top` that
  answers a count (`ranked_rows`, `:835-923`) holds at most
  `top` rows, whatever `max_rows` says: the best of the rows a scan of the
  portable gateway counts among the decisions the walk kept (Section 7.13 of
  the wire document), which need not be a prefix of them. It chooses the ids of each such
  call itself, best first, and gives it a cap of those ids and the whole
  budget; the rows it holds weigh within that budget together. Where it counts
  (`counted_ids`, `:784-811`), it asks `selected_rows` alone, with no row cap:
  at most 1,024 ids to a statement, a working value, and no more than the budget holds of their
  payloads, other stored texts and unserved ids, or a first id alone where the
  three together pass it. This read takes no payload. It gives way ahead of an id
  whose texts and unserved ids alone pass the budget. In `selected_rows`
  (`:1157-1222`), which `read_visible_page` calls:
  - `:1171-1206` Kernel read with `project.scope_term()`.
  - `:1177` and `:1207-1217` build `ScopeFilter` and keep each row that passes
    `selection.keeps`, the `before` cursor (`ServingPosition::precedes`,
    `admission.rs:234-238`, reached through `ReadCursor::position`,
    `read.rs:167-173`; set by `kernel.read` alone), and
    `ScopeFilter::matches`, in that order.

  Ahead of the caps `read_visible_page` takes out each row that an erase took by then, but for a
  host's reference (`crates/daemon/src/kernel_routes/read.rs#drop_erased`). A read at the tip selects none. Then
  `crates/daemon/src/kernel_routes/read.rs#capped_page`, which runs again where its own read of the decisions is the
  first to tell such a row:
  - `NewestRows::new(max_rows)` takes each of those rows; the
    comment explains the bound cannot be a SQL `LIMIT`.
  - payload sizes read via `decision_payload_sizes_as_of` for the
    kept decision ids before any payload; comment: "a project can retain
    `MAX_READ_ROWS` decisions of ~1 MiB each, and materializing them all
    would allocate gigabytes".
  - a kept decision without a size entry is
    `CorruptCanonicalRow`.
  - cumulative cut where payload bytes pass
    `max_row_bytes`, from the second row on where `kernel.read` keeps its
    first row; `truncated = true` on cut. Keeping the first row is an
    exception to the page's budget and not to the frame: a kept first row
    whose payload passes the frame is `CorruptCanonicalRow`. For a matching
    page's row alone, the frame holds the payload and the row's other stored
    texts together, by the walk's measure: such a row is
    `CorruptCanonicalRow` where it would be the page's first row and is cut
    behind another row.
  - `decisions_for_objects_as_of` for the retained ids; a missing
    row is `CorruptCanonicalRow`.
- `crates/daemon/src/kernel_routes/read.rs#newest_page_at`, which `newest_page` runs until it gives a page, the path of a `kernel.read` request with
  neither `object_ids` nor `matching`:
  - each chunk is one `visible_chunk_as_of_in_scope` call with
    `project.scope_term()` and the cursor position, asking for at least
    `MIN_CHUNK_ROWS` (1,024) rows and `MIN_CHUNK_TEXT_BYTES`
    (1 MiB) of row text.
  - each chunk row passes `ScopeFilter::matches`, and is no erased one but a host's
    reference, before it counts
    toward the cap; the page stops with `truncated` when one more such row
    follows after `MAX_READ_ROWS` rows are kept. A comment
    explains the bound cannot be a SQL `LIMIT`.
  - a decision object whose chunk row carries no decision is
    `CorruptCanonicalRow`; the page stops with `truncated` where the rows'
    cumulative `text_bytes` pass `MAX_READ_ROW_BYTES` after its first row; a
    kept row whose stored text passes the frame is `CorruptCanonicalRow`; a
    decision whose stored payload the page cannot serve as stored is queued
    for a read by id.
  - the next chunk follows the last row of the current one until
    a chunk reports `exhausted`.
  - `decisions_for_objects_as_of` for the queued ids; a missing
    row is `CorruptCanonicalRow`.
- `crates/kernel/src/admission.rs#visible_chunk_as_of_in_scope` and
  `crates/kernel/src/admission.rs#served_chunk`: a chunk walks commits newest first from the cursor's
  commit and ends at the first commit boundary that holds `min_rows` rows or
  passes `text_budget` bytes of row text. Each decision object carries
  its payload size and, within the budget and up to 64 KiB
  (`PAGE_PAYLOAD_INLINE_BYTES`), its kind and stored payload
  (`chunk_decision`), and says whether an erase took it.
- `read.rs:184-194` `ReadResponse.truncated` doc: byte-budget truncation also
  happens at serialization (`encode_page`, `:1479-1481`, whose `encode` cuts the
  rows it writes in `write_rows`, `:1500-1589`), so the wire flag can
  be `true` while this one is `false`.
- Tests: `crates/daemon/tests/kernel_routes.rs:2175`
  `a_read_over_the_row_cap_serves_the_newest_rows_and_flags_truncation`;
  `:2297` `bounded_selection_matches_a_full_sort_and_truncate`; `:2329`
  `a_read_over_the_byte_budget_serves_the_newest_rows_that_fit`; `:7228`
  `paging_with_before_serves_every_row_of_a_surface_over_the_row_cap_once`
  (the row bound with a `before` cursor); `:7364`
  `a_read_continues_past_the_rows_its_scope_filter_drops`; `:8152`
  `a_page_serves_the_decisions_its_chunk_carried_by_size_alone`; `:8203`
  `the_row_cap_serves_a_surface_of_its_size_whole_and_flags_one_row_more`;
  `:8251`
  `a_read_fails_closed_for_a_decision_object_without_a_live_decision_row`;
  `:8395` `a_full_page_reads_later_chunks_to_decide_truncation`.
  The route tests' over-cap and over-budget reads carry no `object_ids` and
  no `matching`, and so run `newest_page`;
  `:2297` checks the `NewestRows` heap that `read_visible_page` uses, and
  `crates/daemon/src/kernel_routes/read.rs#a_domain_selection_over_the_row_cap_keeps_the_newest_rows` puts one row
  more than the cap through `read_visible`.

## Failure scenario

If the heap were applied before the scope filter, a project with many
other-project rows that the SQL prefilter keeps (uncertain scopes) could
evict same-project rows before the filter judged them, under-serving the
bound project. If payloads were loaded before sizes, a project with thousands
of large decisions would allocate gigabytes per read. A P5 pass that copies
`read_visible`'s shape but omits the size step would inherit the second
failure. On the `newest_page` path the first failure is a cap counted on
chunk rows before the filter judges them, and the second is a chunk that
holds every payload it reads instead of the payloads within its budget.

## Timing windows and dependencies

`read_visible_page` follows its row read with two Kernel reads at the same
`known_as_of` (`visible.known_as_of`, `read.rs:1266`, `:1327`), so the size map
and the decision rows describe the same snapshot. The decision rows are read
after the cut, so a decision retired between the two reads at a later commit
is still read at the earlier snapshot. One that was erased by then is read
as erased (`DecisionRow::erased`) and is on no page, but for a host's reference, which stays with the
marker and counts as any other row (`crates/daemon/src/kernel_routes/read.rs#is_left_out_once_erased`): `read_visible_page` takes the
erased rows out ahead of its caps, and reads the page again where its read of the decisions is the first to tell one,
so the rows behind it take its room. That
`decisions_for_objects_as_of` call has then named an id that the page does not
hold. An erase that lands between the two and behind the cut is not met, and `truncated` can then stand for it alone.
`newest_page` reads one chunk or more
at one `requested` snapshot (`read.rs:440-443`, `:463`), each chunk in its
own read transaction, and then reads by id at the same `requested`
(`read.rs:549`) the decisions whose stored payload it cannot serve as stored.
A decision retired at a later commit between two of those reads is still
read at `requested`. An erased one, but for a host's reference, is passed over in its chunk ahead of the
cap, and where the read by id is the first to tell it, the page is read again
from its cursor.

## What a test must construct

- > 8192 same-project visible rows with interleaved commit sequences; assert
  the kept set equals sort-then-truncate (existing for `newest_page` through
  the route tests, for `NewestRows` alone, and for `read_visible_page`
  through `read_visible` at
  `crates/daemon/src/kernel_routes/read.rs#a_domain_selection_over_the_row_cap_keeps_the_newest_rows`).
- Decisions whose sizes sum past `MAX_READ_ROW_BYTES`; assert the cut index
  and that each `decisions_for_objects_as_of` call named exactly the ids that its own turn
  retained on `read_visible_page`, and only those of them that its turn
  cannot serve as stored on `newest_page` (an instrumented store or a count
  of ids in the call). A turn that meets an erased row is thrown away, so its call is held to that turn and
  not to the page that is served.
- A decision row deleted via raw SQL; assert `CorruptCanonicalRow` (existing
  for `newest_page`: `crates/daemon/tests/kernel_routes.rs:8265` ends the
  decision row at the tip).

## Investigation log

### Q: Is `MAX_READ_ROWS` the right bound for a P5 pass?

- Sources examined: `read.rs:33` doc; plan OQ5-1.
- Findings: the bound was sized for wire responses and client rendering, not
  for a background scorer. The plan's cap is an open question.
- Missing evidence: the P5 author's choice.
- Conclusion: outside this record; see
  `p5dep-kernel-domain-read-has-no-row-bound`.
