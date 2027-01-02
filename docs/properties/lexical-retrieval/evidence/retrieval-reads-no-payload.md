# retrieval-reads-no-payload

## Discovery trigger

Ticket #391, acceptance criterion AC7: "Authorization precedes payload
loading; denied requests load no payload", together with AC2's "Probe results
contain IDs, raw rank, and tie identity, never payload bytes." The RP2.3
property bundle is unavailable in this repository, so the catalog
reconstructs the record from the ticket and verifies it against the #391
branch. PR #967 lists AC7 as met by an existing test and mapped in the
catalog.

## Evidence trail

Contract:

- `crates/retrieval/AGENTS.md:15` through `:21`: `lexical::retrieve` reads
  `lexical`, the rowid and occurrence identifier columns of its FTS5 content
  shadow table `lexical_content`, `occurrences`, and `occurrence_tombstones`
  only; the caller loads bytes after its own authorization step. This is the
  documented obligation, a claim under test, and the code below is the
  evidence for it.

Production code, `crates/retrieval/src/lexical/retrieve.rs`:

- Every statement the lane runs is one of the five constants at `:287`
  `COUNT_SQL`, `:290` `RANKED_SQL`, `:294` `COMMON_SQL`, `:299` `IDS_FROM_SQL`,
  and `:306` `DETAILS_SQL`. Their `FROM` and `JOIN` clauses name `lexical`,
  `lexical_content`, `occurrences`, `occurrence_tombstones`, and `json_each`.
  The selected columns are `rank`, `rowid`, the content table's `c2`
  occurrence identifier, `class`, `source_object_id`, `revision`,
  `source_artifact_digest`, and the tombstone predicate. No statement names
  `payloads`, `payload_id`, or `bytes`, and none selects the FTS5 `original`
  or `parts` text columns or their content-table columns `c0` and `c1`.
- `:65` `Contribution` carries `occurrence_id`, `class`, `rank`, `ordinal`,
  and the kernel `candidate`. `:139` `Retrieval` carries contributions,
  completion, reasons, snapshot, incarnation, and `consumed`. Neither type
  has a byte field.
- `:359` `retrieve` is the lane entry; the daemon's `lexical_read`
  (`crates/daemon/src/query_route.rs:1093`) calls `scan` (`:1116`) and
  `admit_lexical` (`query_route.rs:1260`) calls `admit` (`:1276`).

Schema, `crates/retrieval/baseline.sql`:

- `:31` `payloads(payload_id, bytes, byte_length, created_at)` holds the
  bytes; `:50` `occurrences.payload_id` references it. `:94` `lexical` is the
  FTS5 table with `occurrence_id UNINDEXED`.

Payload loading after authorization, `crates/daemon/src/packing/mod.rs`:

- `:269` `fetch_payload` is the one read keyed by a `PayloadRef`. In
  `prepare_required` (`:351`) the kernel judges the selected occurrences at
  `:397` through `judge_occurrences_within_budget`, `admit_required` filters
  on the verdicts, and only then `:421` fetches bytes for admitted items.
  The module doc of `crates/daemon/src/query_route.rs` states the route reads no payload bytes
  of the projection and packing materializes them under its own bounds.

Test, `crates/retrieval/tests/lexical_retrieval.rs:1325`
`retrieval_reads_no_payload_bytes`:

- `Fixture::all_admitted` (`:332`) opens a kernel and a projection store,
  installs an identity, and projects the corpus through `apply_batch` with
  `Payload::Whole` rows, so the `payloads` table is populated.
- The test retrieves `parse fetch io` with `bounds()` (`:153`: `scan_rows`
  64, `max_accepted` 64, `batch_rows` 2) and an unbounded budget, then opens a
  raw connection (`raw`, `:541`) and runs
  `ALTER TABLE payloads RENAME TO payloads_hidden`. It asserts
  `SELECT count(*) FROM payloads` now errors, so any payload read would fail
  rather than return zeroed bytes.
- It retrieves again and asserts `after == before` on the whole `Retrieval`
  value, with six contributions.

## Failure scenario

A lexical statement that joins `payloads`, or a contribution that carries
bytes, loads payload content before the kernel judges the occurrence. A
request the kernel denies, or one whose claims fail final revalidation, has
already read the bytes it must not see, and the data leaves the authorization
boundary through the retrieval result.

## Timing windows and dependencies

None. The guarantee is structural: the lane's statements name no payload
table and its result type has no byte field, so no interleaving changes the
outcome. The ordering dependency sits in packing, where judgment at
`packing/mod.rs:397` precedes `fetch_payload` at `:421` in straight-line code.

## What a test must construct

A projection with populated `lexical`, `occurrences`, and `payloads` tables; a
request with several matching probes; a fault that makes any payload read
fail loudly, here the `payloads` table renamed away; a baseline retrieval
before the fault and an equality assertion on the full result afterward.

## Investigation log

### Q: Is the test exercised against a real projection schema?

- Sources examined: `crates/retrieval/tests/lexical_retrieval.rs:258`
  through `:330` (`Fixture`, `Fixture::new`), `:378` (`Fixture::project`),
  `:109` (`open_store`).
- Findings: the fixture opens a `SqliteStore` through `open_sqlite`, installs
  a `ProjectionIdentity`, and writes rows with `apply_batch`, the production
  batch path. The `ALTER TABLE payloads` statement succeeds, which proves the
  table exists in the fixture's schema.
- Missing evidence: none for this question.
- Conclusion: resolved with answer - a real projection, populated through the
  production batch path.

### Q: Does the route read payload bytes anywhere before packing?

- Sources examined: the module doc of `crates/daemon/src/query_route.rs`;
  `crates/daemon/src/query_route.rs#CLAIM_CAUSAL_PAYLOAD_BYTES` and
  `crates/daemon/src/query_route.rs#validate_claims`;
  `crates/retrieval/src/claims.rs#read_selected_claims` and
  `crates/retrieval/src/claims.rs#judge_selected_for_surface`;
  `crates/kernel/src/claim_facts.rs#decision_summary` and
  `crates/kernel/src/claim_causality.rs#causal_class_at`.
- Findings: the route's module doc states that it reads no payload bytes of the
  projection. A fused answer passes `Phase::Revalidation` first and a direct
  answer the final use of its exact proof; both then reach claim validation.
  There `read_selected_claims` reads projection rows and the kernel's commit
  target, and
  `judge_selected_for_surface` passes the kernel a bound of 1 MiB for a claim's
  stored causal record (`observations.observation_payload`). The kernel also
  reads, under `crates/kernel/src/claim_facts.rs#MAX_DECISION_PAYLOAD_BYTES`, the
  stored decision payload of a rejected approach that the judgement permits, for
  its expiry, and so does each lane's judgement of such an approach's descriptor
  (`crates/kernel/src/eligibility.rs#has_expired`), where it permits the approach
  itself. To learn which decision a claim descriptor names, that judgement first
  reads the descriptor's own `observations.observation_payload`, for every one
  that it would permit and under no bound but the writer's. The facts are
  read for permitted claims and for rows whose stored fields fail the shape
  check. The projection `payloads` table is untouched on the route.
- Missing evidence: a test that denies a claim and asserts the causal
  record read does not run for it.
- Conclusion: resolved with answer for the lexical lane; the claim facts' reads
  of the causal record and of a rejected approach's text, and the lanes' reads of
  a claim's descriptor and of that text, are kernel-side reads outside this record.
