# p5dep-daemon-bounds-rows-after-the-scope-filter

HEAD `3a3b916b7`; the `read.rs`, `admission.rs`, and `kernel_routes.rs`
references are re-verified at the #1209 branch tip, and the `read.rs` and
`admission.rs` references again at the #1513 branch tip, which adds the
matching page, and once more at `d9dbad4ac` of the #1531 branch, which
moves lines of both files. The references are resolved again for #1601, which
ranks a matching page's rows. Surface S2.

## Discovery trigger

Plan U1 "Patterns to follow: `crates/daemon/src/kernel_routes/read.rs:1061-1062`
for the scope-filtered decision read." (the plan cited line 185).
In the daemon read, `read_visible_page` is the only consumer
of the unbounded Kernel API that bounds its rows; `newest_page` reads
`visible_chunk_as_of_in_scope`, which ends a chunk by its row and payload
arguments. Lens: resource boundaries; C6.

## Evidence trail

- `read.rs:30-31` `MAX_READ_ROWS: usize = 8192`, doc: rows encode to ~500 bytes
  before payload; memory surfaces render at most ~100 rows per query.
- `read.rs:33-34` `MAX_READ_ROW_BYTES = MAX_WIRE_BODY_BYTES / 8`; doc: a page keeps its
  first row whatever it weighs and cuts at the first later row past the budget;
  a row encodes to under 31 MiB for texts without redaction placeholders.
- `read.rs:217-245` `ServingOrderLast` ordering: older `created_commit_seq`
  ranks greater; among equal commits, greater `object_id` ranks greater; the
  heap's max is the row a sort-then-truncate drops first.
- `read.rs:247-281` `NewestRows`: `push` pops when `len > cap` and sets
  `dropped`; `finish` returns `into_sorted_vec` and `dropped`.
- `read.rs:952-967` `read_visible`, which delegates through
  `read_visible_within` (`:1003-1015`) to `read_visible_page` (`:1087-1203`), the
  path of the capture read of the `memory` domain, of the classifier's
  named-id read, and of a `kernel.read` request with `object_ids`
  (`:1467-1483`). Each of these callers passes `MAX_READ_ROWS` and
  `MAX_READ_ROW_BYTES` as the caps. A `kernel.read` request with `matching`
  reaches it through `matching_page` (`:812-950`), which reads the candidates
  of the Kernel's walk by id, a batch to a call, under the rows and the
  payload bytes its page has left (`:918-931`), so the page keeps at most
  `max_rows` rows, itself at most `MAX_READ_ROWS`, and is cut by the same
  payload budget with its first row kept. A page asked with `top` that
  answers a count (`ranked_rows`, `:699-786`) chooses the ids of each such
  call itself, best rows first, asks for rows that together weigh within
  that budget, and so holds the best rows of its walk and no prefix of them.
  Where it counts, it asks `selected_rows` alone, at most 1,024 ids and the
  byte budget of their stored text to a
  statement, with no row cap. In `selected_rows` (`:1017-1079`), which
  `read_visible_page` calls:
  - `:1029-1063` Kernel read with `project.scope_term()`.
  - `:1035` and `:1064-1074` build `ScopeFilter` and keep each row that passes
    `selection.keeps`, the `before` cursor (`ServingPosition::precedes`,
    `admission.rs:234-238`, reached through `ReadCursor::position`,
    `read.rs:159-165`; set by `kernel.read` alone), and
    `ScopeFilter::matches`, in that order.

  In `read_visible_page`:
  - `:1106-1111` `NewestRows::new(max_rows)` takes each of those rows; the
    comment explains the bound cannot be a SQL `LIMIT`.
  - `:1112-1127` payload sizes read via `decision_payload_sizes_as_of` for the
    kept decision ids before any payload; comment: "a project can retain
    `MAX_READ_ROWS` decisions of ~1 MiB each, and materializing them all
    would allocate gigabytes".
  - `:1128-1137` a kept decision without a size entry is
    `CorruptCanonicalRow`.
  - `:1138-1173` cumulative cut where payload bytes pass
    `max_row_bytes`, from the second row on where `kernel.read` keeps its
    first row; `truncated = true` on cut. Keeping the first row is an
    exception to the page's budget and not to the frame: a kept first row
    whose payload passes the frame is `CorruptCanonicalRow`. For a matching
    page's row alone, the frame holds the payload and the row's other stored
    texts together, by the walk's measure: such a row is
    `CorruptCanonicalRow` where it would be the page's first row and is cut
    behind another row.
  - `:1174-1195` `decisions_for_objects_as_of` for the retained ids; a missing
    row is `CorruptCanonicalRow`.
- `read.rs:382-516` `newest_page`, the path of a `kernel.read` request with
  neither `object_ids` nor `matching` (`:1491-1492`):
  - `:406-424` each chunk is one `visible_chunk_as_of_in_scope` call with
    `project.scope_term()` and the cursor position, asking for at least
    `MIN_CHUNK_ROWS` (1,024, `:369`) rows and `MIN_CHUNK_TEXT_BYTES`
    (1 MiB, `:374`) of row text.
  - `:450-455` each chunk row passes `ScopeFilter::matches` before it counts
    toward the cap; the page stops with `truncated` when a row passes the
    filter after `MAX_READ_ROWS` rows are kept. The comment at `:398`
    explains the bound cannot be a SQL `LIMIT`.
  - `:456-477` a decision object whose chunk row carries no decision is
    `CorruptCanonicalRow`; the page stops with `truncated` where the rows'
    cumulative `text_bytes` pass `MAX_READ_ROW_BYTES` after its first row; a
    kept row whose stored text passes the frame is `CorruptCanonicalRow`; a
    decision whose stored payload the page cannot serve as stored is queued
    for a read by id.
  - `:479-489` the next chunk follows the last row of the current one until
    a chunk reports `exhausted`.
  - `:491-509` `decisions_for_objects_as_of` for the queued ids; a missing
    row is `CorruptCanonicalRow`.
- `admission.rs:3333-3383` `visible_chunk_as_of_in_scope` and `:4374-4486`
  `served_chunk`: a chunk walks commits newest first from the cursor's
  commit and ends at the first commit boundary that holds `min_rows` rows or
  passes `text_budget` bytes of row text (`:4446-4456`). Each decision object carries
  its payload size and, within the budget and up to 64 KiB
  (`PAGE_PAYLOAD_INLINE_BYTES`, `:3062`), its kind and stored payload
  (`chunk_decision`, `:4493-4529`).
- `read.rs:176-186` `ReadResponse.truncated` doc: byte-budget truncation also
  happens at serialization (`encode_page`, `:1293-1295`, whose `encode` cuts the
  rows it writes in `write_rows`, `:1314-1403`), so the wire flag can
  be `true` while this one is `false`.
- Tests: `crates/daemon/tests/kernel_routes.rs:2131`
  `a_read_over_the_row_cap_serves_the_newest_rows_and_flags_truncation`;
  `:2253` `bounded_selection_matches_a_full_sort_and_truncate`; `:2285`
  `a_read_over_the_byte_budget_serves_the_newest_rows_that_fit`; `:7191`
  `paging_with_before_serves_every_row_of_a_surface_over_the_row_cap_once`
  (the row bound with a `before` cursor); `:7327`
  `a_read_continues_past_the_rows_its_scope_filter_drops`; `:8115`
  `a_page_serves_the_decisions_its_chunk_carried_by_size_alone`; `:8166`
  `the_row_cap_serves_a_surface_of_its_size_whole_and_flags_one_row_more`;
  `:8214`
  `a_read_fails_closed_for_a_decision_object_without_a_live_decision_row`;
  `:8358` `a_full_page_reads_later_chunks_to_decide_truncation`.
  The route tests' over-cap and over-budget reads carry no `object_ids` and
  no `matching`, and so run `newest_page`;
  `:2253` checks the `NewestRows` heap that `read_visible_page` uses, and
  `crates/daemon/src/kernel_routes/read.rs:2101`
  `a_domain_selection_over_the_row_cap_keeps_the_newest_rows` puts one row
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
`known_as_of` (`visible.known_as_of`, `read.rs:1121`, `:1182`), so the size map
and the decision rows describe the same snapshot. The decision rows are read
after the cut, so a decision retired between the two reads at a later commit
is still read at the earlier snapshot. `newest_page` reads one chunk or more
at one `requested` snapshot (`read.rs:390-393`, `:413`), each chunk in its
own read transaction, and then reads by id at the same `requested`
(`read.rs:499`) the decisions whose stored payload it cannot serve as stored.
A decision retired at a later commit between two of those reads is still
read at `requested`.

## What a test must construct

- > 8192 same-project visible rows with interleaved commit sequences; assert
  the kept set equals sort-then-truncate (existing for `newest_page` through
  the route tests, for `NewestRows` alone, and for `read_visible_page`
  through `read_visible` at
  `crates/daemon/src/kernel_routes/read.rs:2101`).
- Decisions whose sizes sum past `MAX_READ_ROW_BYTES`; assert the cut index
  and that `decisions_for_objects_as_of` was called with exactly the retained
  ids on `read_visible_page`, and with only the retained decisions the page
  cannot serve as stored on `newest_page` (an instrumented store or a count
  of ids in the call).
- A decision row deleted via raw SQL; assert `CorruptCanonicalRow` (existing
  for `newest_page`: `crates/daemon/tests/kernel_routes.rs:8228` ends the
  decision row at the tip).

## Investigation log

### Q: Is `MAX_READ_ROWS` the right bound for a P5 pass?

- Sources examined: `read.rs:30` doc; plan OQ5-1.
- Findings: the bound was sized for wire responses and client rendering, not
  for a background scorer. The plan's cap is an open question.
- Missing evidence: the P5 author's choice.
- Conclusion: outside this record; see
  `p5dep-kernel-domain-read-has-no-row-bound`.
