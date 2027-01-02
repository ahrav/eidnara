# cf-visible-memory-recovery

Repository: `eidnara`.
Inspected revision: `99f68bd37516ca5351f8aadb8b0b51cb0f13dcc8`.
Date: 2026-09-19. Exercise: not yet. Existing checks are unaudited.

## Discovery trigger

The [settled contract](https://github.com/ahrav/eidnara/issues/707), "Materiality
and minimum meaning by tier", "Implementation Decisions" KTD4, and "Milestone
boundaries and dependencies" U3 (historical plan lines 78-87, 156, 225),
requires discoverability from the actual invocation and allows explicit
memory search to recover a decision/rationale, not an exact transcript.
Architecture, resource, protocol, and product lenses identify the missing
join between a visible cue, the registered call, and its delivered result.

Share the source/admission/invocation fixture with delivery's
[cf-memory-credit-requires-admitted-visible-content](../../delivery/catalog.md#cf-memory-credit-requires-admitted-visible-content).
Delivery owns admission, automatic inclusion, and pressure setup. Recovery
adds visible-argument provenance and explicit search delivery, then consumes
[the canonical disposition predicate](cf-unavailable-evidence-no-credit.md).
Do not build a second fixture or a second three-way disposition oracle.

## Evidence trail

- [Configuration, line 385](../../../../../packages/opencode-plugin/src/config/schema/eidnara.ts#L401)
  defaults the plugin to enabled. The
  [registry, lines 34-59](../../../../../packages/opencode-plugin/src/plugin/tool-registry.ts#L34)
  registers search with a kernel client and session/project resolvers when
  enabled; search is not removed by the compaction-off branch.
- The search schema and wrapper,
  `packages/opencode-plugin/src/tools/eidnara-search/tools.ts#createEidnaraSearchTool`,
  exposes `query`, `limit`, and `sources` of memory and session, then invokes
  `executeEidnaraSearch` and returns its text.
- The execution,
  `packages/opencode-plugin/src/tools/eidnara-search/execute.ts#executeEidnaraSearch`,
  resolves the session/project and creates the kernel client. In
  `packages/opencode-plugin/src/tools/eidnara-search/execute.ts#searchPass`
  object IDs use chunked filtered reads, text queries use `explicit_search`,
  and nonavailable states remain explicit unless the stale or no-consumer
  fallback succeeds with its freshness note.
  Since #2070, which is later than the inspected revision,
  `packages/opencode-plugin/src/tools/eidnara-search/execute.ts#withNewestVersions`
  asks `kernel.chain` once for the newest versions of the object IDs that a pass
  found no row for. Where the lookup names any, `searchPass` runs again with
  them. A pass that leaves one out is followed by a pass with the served ones
  alone. The answer names a newest version only where a pass serves its row.
- [KernelClient, lines 589-624](../../../../../packages/opencode-plugin/src/shared/kernel-client/client.ts#L589)
  serializes these reads as `kernel.read`, preserving surface and optional
  object IDs. This completes the registered-tool transport trace.
- [Daemon read, lines 772-855](../../../../../crates/daemon/src/kernel_routes/read.rs#L772-L855)
  binds the request, applies the requested freshness gate, reads project-visible
  rows, and bounds serialized output. This is not native artifact expansion.
- [Memory ranking](../../../../../packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts#searchKernelMemoryRows)
  uses memory decision summaries/rationales. Exact object-id matching is a
  lookup mode. Since #2110, which is later than the inspected revision, the
  plugin's own scan ranks a memory that capture wrote by its summary without the
  one attribution label it opens with, and by the `lead` and `quote` of its
  record. A rationale that is no such record ranks whole. A query with at least
  one ranking term that equals the session or message id the record names matches
  as `exact` too, which proves no origin. A ranked answer of the daemon's route
  ends the search ahead of the scan. The result still carries the label and the
  whole rationale, and its rendered field cuts the two texts together at 1,024
  bytes. [Its results](../../../../../packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts#memoryResultFromRow)
  render rejected approaches distinctly and carry their rationale. Since #2144, also later than the inspected revision, a finding's nonempty rationale is a field of its own behind its text, cut at 1,024 bytes by itself. Since #2184, later as well, the search tool's own `… [truncated]` stands behind the stored text of a memory other than a rejected approach, and behind the separate rationale of a finding or a rejected approach, where it is longer than 1,024 bytes. Where the plugin offers the read and the id as it is shown leads to the memory, words that name the `get` of that id stand behind it, if they fit in 1,024 bytes. At first both stood inside the field; since #1324 they stand outside it, and the field shows the longest prefix of whole characters in at most 1,024 bytes, as stored, between two marks of the tool's own. A rationale that is cut in the field it shares with stored text that fits has no such words behind it, and no other field has them.
- The delivery, in the same `executeEidnaraSearch`,
  separates pre-pack ranking from delivered results. The
  [search tests, lines 354-391, 705-726](../../../../../packages/opencode-plugin/src/tools/eidnara-search/tools.test.ts#L354)
  assert memory text, rationale, and packing behavior using a fake kernel.
- [Hint rendering, lines 8609-8634](../../../../../crates/daemon/src/transform.rs#L8610)
  compresses snippets and offers a project-memory search for their topic.
  That wording is a lead to test, not evidence that the registered tool
  supplies the source.

Reachability is `default-production`: the enabled plugin registers this path
without an experimental flag, as the configuration and registry show.
The claim is not that every query recovers every memory. The selected
discoverable scenario must construct a usable visible cue and returned result.

## Failure scenario

An evaluator passes a private `mem_...` ID to a helper and calls the obligation
discoverable. The ID never appeared in the consumer's context. Or a lexical
query finds the intended row before packing but its supporting text never
reaches the consumer. Both can pass an isolated search test while leaving
the actual omission scenario unrecoverable.

The competing explanation is a valid user-visible query. Retain a provenance
trail for each query operand or ID to captured context or earlier visible
tool output. A fixture may seed data privately; it may not supply hidden
retrieval arguments on the consumer's behalf.

## Timing windows and dependencies

Capture the invocation lacking the obligation, the registered tool call,
the kernel method, the returned tool text, and its consumer-visible delivery.
The case declares finite call and output limits before replay. Count fallback
and chunked reads separately from model-tool calls; do not silently enlarge
either budget to obtain a hit. Recovery is a bounded situation witness, not
an eventual-liveness promise.

## What a test must construct

1. Qualify the shared OpenCode invocation fixture. Use delivery's omission
   setup while retaining a legitimate visible query cue.
2. Reuse its independently admitted, project-visible memory whose authored
   text carries the obligation. Do not auto-promote session facts to pass.
3. Invoke the registered tool with visible-derived arguments and capture the
   actual `kernel.read` transport and final delivered text within limits.
4. Require at least one complete recovery situation, not merely search entry.
   A correct system must also produce this positive witness.
5. Keep the result labeled decision/rationale recovery. Pair it with a no-hit
   or undelivered control and the unavailable-credit property.

## Investigation log

### Q: Is the full invocation fixture qualified for this join?

- Sources examined: the route above, registry/search tests, and the plan's
  U3 qualification and capture requirements at lines 218-227.
- Findings: the registered memory path exists. Its unit witnesses do not
  capture an omission scenario, visible argument provenance, or provider
  delivery. The plan treats nonempty fold publication as a prerequisite.
- Missing evidence: a revision-bound, qualified invocation and tool-result
  capture for the declared scenario. No such replay ran in this task.
- Conclusion: unresolved, needs fixture qualification and captured delivery;
  lower-level helper success cannot close the reachability gap.
