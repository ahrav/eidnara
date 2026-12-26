# route-query-embedding-completes-before-blocking-scan

## Discovery trigger

The RP2.7 specification requires query embedding in async context before the
bounded blocking scan, under the one budget derived at entry, and the U3c
ticket asks for a witness that no synchronous embedding runs on the blocking
scan thread (parent Q6).

Repository: `eidnara`; base `rp27/u3b-query-route` at
`41fb5258`; inspected 2026-09-16.

## Evidence trail

- `crates/daemon/src/query_route.rs` `handle_retrieval_query`: when
  `limits.dense` is set and the query carries prose outside its selector
  mentions, the handler awaits the embedder for at most half of what is left of
  the request's budget, checks `SharedBudget::is_exhausted` once the wait ends,
  and only then calls `run_unit` for the scan; a wait that the share ended is
  `slow`, and so is an answer first seen behind the share, which an embedder that
  does not yield can give; the scan closure receives `Embedded`. A request
  without prose skips the step and the scan runs with the dense lane undeclared.
- `QueryEmbedder for LocalEmbeddingsComponent` embeds in process:
  `preflight_embedding_for_lane` counts the tokens on the handler's task, outside
  the inference slot, and
  `crates/host-runtime/src/local_embeddings/mod.rs#embed_query` waits for the
  native call, which the lane's tracked worker runs
  (`crates/host-runtime/src/local_embeddings/mod.rs#spawn_query_worker`);
  `HandlerCore::query_embedder` returns the lifecycle owner's lane, or a test
  override.
- `crates/daemon/tests/query_route_handler.rs`
  `the_query_is_embedded_by_the_lane_before_the_scan_and_the_lane_degrades_typed`;
  `crates/daemon/tests/query_route_dense.rs`
  `dense_positions_follow_the_producer_and_the_fused_order_follows_the_oracle`.

## Failure scenario

The scan closure embeds while holding the projection connection, or the scan
is submitted after the budget lapsed during embedding. The wait has the whole
budget, so a call that returns later costs the request its exact and lexical
entries.

## Timing windows and dependencies

The embedding's share ends during the embedding step. The deadline lapses during
the step where the embedder does not yield; otherwise the share ends first.

## What a test must construct

- A converged family so the handler reaches the embedding step.
- A scripted embedder that sleeps past the share, with one scan unit counted.
- A scripted embedder that holds its thread within one poll: once past the share
  and not the deadline, once past the deadline.
- A test runner that counts `run_unit` submissions
  (`Handler::dispatch_value_for_test_observed`), so "no scan" is an observed
  zero rather than inferred from the `deadline` terminal, which `lifecycle.pin`
  would also produce inside a wrongly submitted scan; the same runner cancels
  the request when the handler first reads its cancellation, and
  `RequestBudget::derive` refuses it ahead of the embedding step, so the embedder
  stays uncalled; with a token of the test's own
  (`Handler::dispatch_value_for_test_cancellable`) it cancels inside the wait.
  Removing the handler's post-embedding
  exhaustion checks made the count read one behind the embedder that holds its
  thread, while the terminal still read `deadline`.
- Stored unit vectors under the fixture generation for the position oracle.

## Investigation log

### Q: Why embed through the lane in process rather than the host embedding route?

- Sources examined: `LocalEmbeddingsComponent` on the lifecycle owner; the
  host embedding route's job protocol.
- Findings: the family's identity is derived from the same lane, so an
  in-process vector is in the stored rows' space; routing would add a
  cross-process deadline conversion the specification asks to avoid when not
  needed.
- Missing evidence: none.
- Conclusion: resolved with answer - in process; recorded as the Q6 decision.
