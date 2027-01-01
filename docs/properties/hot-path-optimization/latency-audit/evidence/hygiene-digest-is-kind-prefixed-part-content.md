# hygiene-digest-is-kind-prefixed-part-content

Baseline: `913234433ae36a80a6e22c6aac14c7f9aab74386`, 2026-09-10.
The [scope and provenance](../catalog.md#scope-and-provenance) apply here.

## Discovery trigger

Every `FlatBlock` already carries a SHA-256 `content_hash`, and the hygiene
measurement computes a second SHA-256 per part. The audit treats the second
hash as a candidate for removal. The two digests hash different inputs: the
projection hashes the full serialized `WireBlock`; hygiene hashes the part
kind name, a NUL, and a derived content string. The hygiene digest is both the
reported `content_hash` on each part and the token cache key, so substituting
the projection digest changes every reported hash and mixes cache entries.

## Evidence trail

- [`part_measurement`][part-measure] maps the kind to `text`, `toolInput`,
  `toolOutput`, `file`, or `excluded`, builds `kind_name ++ "\0" ++ content`,
  hashes it with SHA-256, reports `content_hash` as the lowercase hex of the first
  128 bits of that digest, and for `PartTokens::Bpe` calls
  [`count_with_digest(digest, content)`][th-cwd].
- [`count_with_digest`][count-digest] looks up the digest in the current and
  previous generations before tokenizing; its doc says callers must hash a
  domain-separated injective encoding and names the hygiene encoding.
- [`measure_tail_hygiene`][hygiene] derives the content per block kind: for
  `Text` the terse_text_compression-substituted and reminder-stripped text
  ([text branch][hyg-text]); for `ToolCall` `serde_json::to_string(input)`
  ([input branch][hyg-input]); for `ToolResult` the reminder-stripped
  [`tool_output_content`][hyg-output] ([result branch][hyg-result]); for `Media`
  the media content ([media branch][hyg-media]).
- Exclusion inputs differ by branch. Blocks excluded before the kind match
  (synthetic, system, covered, reduced or sentinel arcs, red targets) hash
  `block.bytes` ([context exclusions][hyg-excluded]), as do reasoning, opaque,
  and system text blocks ([kind exclusions][hyg-excluded-kind]). A text, tool result,
  or media part whose derived content is empty or a drop sentinel is excluded
  with that derived content, not `block.bytes` ([text][hyg-text-empty],
  [result][hyg-result-empty], [media][hyg-media-empty]).
  [`excluded_part`][excluded-part] passes the string to `part_measurement`
  under `Excluded` with `PartTokens::Zero`.
- The projection digest is `sha256(to_string(block))` in
  [`canonical_block_receipt`][flatten]; it keys the boundary
  [`token_count`][token-count] cache, which counts `block.bytes`, a different
  input and a different cache.
- The existing checks are [`measurement_is_identical_with_cold_and_warm_token_cache`][t-hyg-cold]
  and [`parity_golden_matches_ts_reference_across_full_corpus`][t-hyg-golden],
  The TypeScript golden fixes U, T, and band, not per-part hashes. The Rust
  characterization below pins reported pre-memo full measurement output. Its
  execution provenance is agent-witnessed and transcript-only.

## Failure scenario

A shortcut reports `FlatBlock.content_hash` as the part's `content_hash`. Every
reported hash changes because the input is the serialized block rather than
the kind-prefixed derived text; the exact characterization fails. If the shortcut also
keys `count_with_digest` on the projection digest, a cached count of the
serialized block is returned for its text, and the cold and warm measurements
diverge because the first run tokenizes the text while the second returns the
other count.

## Timing windows and dependencies

The process pool keeps at most sixteen `(store namespace, session ID)` entries
behind one table mutex. Each memo has its own lock inside a shared `Arc`, and
that lock spans the measurement. Calls sharing one memo allocation serialize.
Distinct-session walks can overlap, but share the table mutex and the global
token-cache mutex on cold memo paths. Eviction or removal can let calls for
the same identity use separate allocations. A seventeenth session evicts the
least recently used entry, causing cold misses on its next lookup without
changing measurement semantics. An in-flight walk keeps its evicted memo alive
through the `Arc` until it returns; the table no longer charges it.

Namespace-aware removal drops the entry matching both identity fields. Route
invalidation, whose caller names only a session, removes that ID across
namespaces. Full reset clears the table. These operations take the table lock
once and never wait on a walk. Every hit still checks the caller's source and
terse_text_compression state, so repopulation does not authorize stale results.

A poisoned session memo is replaced with an empty memo while its guard is
held, its charge is zeroed, then `clear_poison` runs. A poisoned table is
cleared the same way. Recovery never trusts accounting that a panic may have
interrupted. This recovers cache reuse after unwinding; it does not recover an
aborted process or turn a panicking measurement into a successful response.
W3 owns token-cache key-domain non-aliasing. The TypeScript golden fixes
aggregate behavior, while the independent digest formula and pre-memo Rust
characterization fix the hash input and exact measurement output.

## What a test must construct

A tail with a text block, a tool call, tool results in text and content
variants, a media block, an excluded reduced block, a terse_text_compression-substituted text
block, and an empty or sentinel text part; measure the same input twice with a
cold and a warm token cache. For each part assert
`content_hash == hex(sha256(kind_name ++ "\0" ++ content))` with `content`
taken from the branch above, assert the cache lookup uses that digest, and
assert the two measurements are identical. The
[shared-input checks](../existing-checks.md#shared-input-equivalence) include
the cold-versus-warm identity, parity golden, digest-domain assertions, and
memo invalidation and retention cases.

For the excluded parts, the expected `content` is `block.bytes` on the
pre-match branch and the kind-level branch, and the derived empty or
drop-sentinel content on the text, tool-result, and media branches. The live
anchors above identify each branch.

## Investigation log

### Q: Is "excluded parts hash `block.bytes`" exact for every exclusion?

- Sources examined: [`measure_tail_hygiene`][hygiene] at
  [context exclusions][hyg-excluded], [text sentinel][hyg-text-empty],
  [result sentinel][hyg-result-empty], [media sentinel][hyg-media-empty],
  [kind exclusions][hyg-excluded-kind]; [`excluded_part`][excluded-part].
- Findings: The pre-match exclusions and the kind-level exclusions hash
  `block.bytes`. The empty-or-sentinel exclusions hash the derived content
  string. Both are `"excluded\0" ++ <string>` through `part_measurement`, so
  the kind-prefix clause holds; the `block.bytes` clause holds for the
  exclusion set the catalog's required faults name (reduced block) and needs
  the derived-content qualifier for the empty and sentinel branches.
- Missing evidence: None; this is a refinement of the check's wording, not a
  contract disagreement.
- Conclusion: resolved with answer - the digest input for an excluded part is
  `block.bytes` on the pre-match and kind-level branches and the derived
  content on the empty-or-sentinel branches; a test must cover both.

### Q: Does the reported hash follow the formula for a transient tool's result (#2054)?

- Sources examined: `crates/daemon/src/tail_hygiene.rs#measure_tail_hygiene`.
- Findings: No. The caller reports the fixed word `transient` and the token count
  of the result's tag row, or 0 where it has none, and `part_measurement` does
  not run for it: the reported hash and count reach the durable baseline, and
  none of the result may.
- Missing evidence: None.
- Conclusion: resolved with answer: a test of the formula leaves transient
  results out and expects the fixed word for them. Since #2073 it leaves out the
  blocks of a transient answer too: they have the fixed word, and a text counts
  what its tag row counts, a call nothing. Since #2362 it leaves out a shell line that
  the user ran in Pi where the list takes `bash`, which counts as such a text does. Since #2667 it leaves out a
  user's text that holds a file given with the message where the list takes `read`, which counts so too, and the image or
  `data:` file part of one, which counts nothing.
  Since #2361 it leaves out those of a summary that the harness made itself, while a tool is listed.

### Q: Does the bounded memo preserve measurements and account for retention?

- Sources examined: [memo storage and admission][memo], the
  [measurement caller][caller], [resource declaration][declaration], and
  the ownership of the benchmark `hot_path.rs`, which `9d9b97b9f` has removed
  since. Live anchors are checked on 2026-09-12.
- Findings: Each session memo maps block identity to its own kind-prefixed
  digest, kind, and tokens. The projection digest is only an invalidator.
  A length-prefixed SHA-256 fingerprint of the terse_text_compression unit, contextual
  exclusion, and text-role eligibility also gate reuse; one `is_text_role`
  predicate serves the memo and the measurement branch. Tag attribution,
  protection, coverage, reduced eligibility, full result parts, and the
  content signature are recomputed each call. A borrowed terse_text_compression map is built
  once per walk. The first duplicate key wins, matching the reference scan.
  Lookup does not repeatedly scan all frozen units. The renderer's
  `FrozenUnitIndex` also builds reduction and tail-message indexes, so hygiene
  uses only the map it needs.
- Retention: Each of at most sixteen sessions caps its accounted session key
  and memo heap at 1 MiB after operations. Admission charges the entry's key
  and digest capacities plus the bucket allocation the map will hold after the
  insert, using the same routine as the charge; an entry that would exceed the
  budget is refused and counted, and the admitted working set is kept. A
  refused block stays cold; the admitted prefix stays warm on later walks. The
  memo retains no terse_text_compression payload bytes. This is not a peak-allocation bound:
  the measurement also owns temporary data and result allocations. The
  declaration adds the per-session caps, each session's table row and shared
  memo allocation, and `size_of::<OnceLock<HygieneMemos>>()`. Charges include
  map buckets, control-group allowance, keys, and digest strings. Map charges
  retain their high-water allocation estimate across partial deletions. Empty
  projections release maps. Table lookup compares namespace and ID; returning
  to one namespace never selects another namespace's memo. No wire field or
  persisted schema changes. The resulting bound is 16 MiB plus fixed container
  and per-session allocation storage. The module status reports the table's
  charged bytes, session count, and refused-insert counter under
  `tail_hygiene_memo`. Test recomputation independently checks counters but
  uses the same capacity-to-bucket model as production. It does not measure
  actual allocator RSS or independently validate hashbrown internals.
- Characterization provenance: Commit
  `d487b5549458796df1820a3a799ffb4bfb7146fa` contains only the release-accessor
  prerequisite repair, not the memo or its characterization test patch. The
  implementer witnessed a test-only patch against that pre-memo source, then ran
  `cargo test --locked -p daemon --lib tail_hygiene::tests -- --test-threads=1`.
  The first run had nine passes and one deliberate `CHARACTERIZE` placeholder
  failure, reporting the corpus aggregate SHA-256
  `01a4b82d5f0ce2853388f8c5e4f81509ca4e8b0bef4cb98d964f24ffd3deb4bf`.
  Replacing the placeholder with that digest and rerunning the same command
  gave ten passes. Memo edits followed those runs. This is agent-witnessed,
  transcript-only provenance supplied by the implementation controller, not
  independently reexecuted evidence. The tool transcript holds the receipt;
  no separate pre-memo characterization log or binary was preserved. No
  artifact-hash verification is claimed for that characterization.
- Verification history: The initial memo implementation passed 13 hygiene
  tests, four unchanged `differential_goldens` tests, and the duplicate-tool-use
  belt and session-recomp reset tests. The session-table revision passes 19
  hygiene tests, the four unchanged goldens, and session-recomp reset. Its
  isolated production-transform test observes hit/miss counts of 0/3, then 3/0
  for unchanged input, then 2/1 after one block edit, and asserts that the
  child process ran exactly one test. A channel barrier proves sixteen
  distinct sessions hold their memos concurrently and stay warm afterwards.
  Namespace A/B/A, least-recently-used eviction at the limit, panic recovery
  through use/removal/reset, over-budget walks that keep a warm prefix, and
  payload-size-independent retention have explicit assertions. All sixteen
  sessions are filled past budget and checked against recomputed string
  capacities, modeled bucket charges, table storage, and the status metrics.
  Prune, reinsert, replacement, and refusal recompute counters in tests, under
  the accounting-model limitation above.
  Daemon all-target/all-feature clippy and rustfmt checks pass.
  Checks remain unaudited.
- Payoff evidence retirement: The benchmark cleanup removed both local payoff
  receipts, manifests, and raw samples. Their passing verdicts and numerical
  speedup claims are withdrawn. The correctness and retained-accounting
  observations above remain separate from performance evidence.
- Missing evidence: No retained, replayable payoff experiment remains. No
  independently replayable pre-memo characterization artifact, allocator/RSS
  validation, production workload, concurrent-session timing, or cold-call
  timing is established here.
- Conclusion: unresolved, needs new retained evidence before any payoff claim.
  Retirement does not invalidate the digest-correctness property or its tests.

### Q: Does the integrated decoded-ingress workload retain a local payoff?

- Sources examined: The benchmark cleanup's deleted-file inventory and the
  retained correctness record above.
- Findings: The integrated measurement receipt, compact manifest, and raw
  samples are removed. The earlier passing verdict is withdrawn rather than
  treated as verifiable evidence in this checkout.
- Missing evidence: A retained comparable before/after experiment with source
  identities, raw samples, and a noise rule declared before collection.
- Conclusion: unresolved, needs new retained evidence. No numerical speedup
  or closed payoff gap is claimed for the integrated workload.

[flatten]: ../../../../../crates/daemon/src/wire.rs#canonical_block_receipt
[token-count]: ../../../../../crates/daemon/src/lib.rs#block_entry
[hyg-output]: ../../../../../crates/daemon/src/tail_hygiene.rs#L574-L593
[part-measure]: ../../../../../crates/daemon/src/tail_hygiene.rs#L601-L626
[th-cwd]: ../../../../../crates/daemon/src/tail_hygiene.rs#L616
[excluded-part]: ../../../../../crates/daemon/src/tail_hygiene.rs#L628-L630
[hygiene]: ../../../../../crates/daemon/src/tail_hygiene.rs#L818-L1006
[hyg-excluded]: ../../../../../crates/daemon/src/tail_hygiene.rs#L866-L912
[hyg-text]: ../../../../../crates/daemon/src/tail_hygiene.rs#L915-L924
[hyg-text-empty]: ../../../../../crates/daemon/src/tail_hygiene.rs#L919-L920
[hyg-input]: ../../../../../crates/daemon/src/tail_hygiene.rs#L925-L928
[hyg-result]: ../../../../../crates/daemon/src/tail_hygiene.rs#L929-L941
[hyg-result-empty]: ../../../../../crates/daemon/src/tail_hygiene.rs#L932-L933
[hyg-media]: ../../../../../crates/daemon/src/tail_hygiene.rs#L942-L957
[hyg-media-empty]: ../../../../../crates/daemon/src/tail_hygiene.rs#L944-L945
[hyg-excluded-kind]: ../../../../../crates/daemon/src/tail_hygiene.rs#L958-L961
[t-hyg-cold]: ../../../../../crates/daemon/src/tail_hygiene.rs#L1293
[t-hyg-golden]: ../../../../../crates/daemon/src/tail_hygiene.rs#L2573
[count-digest]: ../../../../../crates/daemon/src/token_cache.rs#L171-L185
[memo]: ../../../../../crates/daemon/src/tail_hygiene.rs#L71-L419
[caller]: ../../../../../crates/daemon/src/transform.rs#apply_once
[declaration]: ../../../../../crates/daemon/src/lib.rs#DECLARED_RETAINED_RESIDENT_BYTES
