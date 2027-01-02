# p5dep-memory-tool-actions-are-closed-and-allowlisted

Authored at `3a3b916b7`; re-verified at the #1164 branch tip. Surface S8.

## Discovery trigger

Plan R6/U4: the `eidnara_memory` tool gains a `candidates` action (a read).
P4 #1159 D8 adds `dispute` (a mutation) and OQ4-11 names default allowlist
membership as the rollout lever; N3 records the prompt-injection risk. The
task names the claims: closed action list, read vs mutation classification,
allowlist semantics, context_researcher exclusion. Lens: security boundaries;
C14; D7.

## Evidence trail

References re-verified at the #1168 branch tip (base `cda655423`); #1168
added the `candidates` read. #1161 added the `dispute` action, `EIDNARA_MEMORY_DEFAULT_ACTIONS`, per-allowlist
schemas, and the pi `allowedActions` since `3a3b916b7`.

- `packages/opencode-plugin/src/tools/eidnara-memory/types.ts:6-14`
  `EIDNARA_MEMORY_ACTIONS = ["create", "get", "revise", "archive", "merge",
  "dispute", "candidates"] as const`; `:16` the action type; `:19-20`
  `EIDNARA_MEMORY_DEFAULT_ACTIONS` filters out `dispute` and `candidates`;
  `:23-31` `eidnaraMemoryActions(config)` adds `candidates` to them where
  `contradiction_candidates.enabled` or `memory_reviewer.enabled` is true;
  `:34` `EIDNARA_MEMORY_DISPUTE_EVENTS`; `:36-39` `EIDNARA_MEMORY_READ_ACTIONS = new
  Set(["get", "candidates"])`; `:42-44` `isEidnaraMemoryMutation(action) =
  !READ_ACTIONS.has(action)`; `EidnaraMemoryToolDeps` with
  `allowedActions?: EidnaraMemoryAction[]` (`:75-83`).
- `packages/opencode-plugin/src/tools/eidnara-memory/tools.ts#actionField`: the `action` enum lists exactly the admitted
  actions; `disputeArgsShape` the dispute-only fields and `candidatesArgsShape`
  the `candidates` paging fields; `eidnaraMemoryArgsSchema` the parse schema with
  `.passthrough()` (unknown keys are tolerated at schema level; the action
  gate is explicit code); in `createEidnaraMemoryTool` the exposed args include the paging
  and dispute fields only when the allowlist names `candidates` or
  `dispute`.
- `packages/opencode-plugin/src/tools/eidnara-memory/tools.ts#allowedActions`: `allowedActions(deps) = deps.allowedActions ??
  EIDNARA_MEMORY_DEFAULT_ACTIONS`; doc: omitted admits the default actions,
  which exclude `dispute` and `candidates`; explicit empty admits none.
- The tool's `execute`: parse; `unwrapImitatedReducedArgs`; `approve` or
  `enforce` -> "human-host-owned commands" error;
  `toolContext.agent === CONTEXT_RESEARCHER_AGENT` -> "not available to the
  context_researcher agent"; `typeof rawAction !== "string" ||
  !ACTIONS.includes(rawAction) || !primaryActions.includes(rawAction)` ->
  "Action '<a>' is not allowed in this context.". All three
  return before `deps.kernelClient` is called.
- `packages/opencode-plugin/src/tools/eidnara-memory/tools.ts#createEidnaraMemoryTool`: `!toolCallId && isEidnaraMemoryMutation(action)` ->
  "mutation requires a stable tool-call identity"; reads use
  `toolCallId ?? "read"`.
- `packages/opencode-plugin/src/agents/context-researcher.ts:1`
  `CONTEXT_RESEARCHER_AGENT = "context-researcher"`.
- `packages/opencode-plugin/src/plugin/tool-registry.ts#createToolRegistry`: `allowedActions:
  eidnaraMemoryActions(pluginConfig)` at registration, so `dispute` is off and
  `candidates` is on only where the loaded configuration turns it on.
- `packages/pi-plugin/src/tools/eidnara-memory.ts#paramsSchema`: the
  `action` enum lists the admitted actions, the paging fields appear only when
  `candidates` is admitted and the dispute fields only when `dispute`
  is; in `packages/pi-plugin/src/tools/eidnara-memory.ts#createEidnaraMemoryTool`
  `allowedActions` defaults to `EIDNARA_MEMORY_DEFAULT_ACTIONS`, with the
  approve/enforce and allowlist checks and the mutation identity check. No agent check: pi excludes the
  context_researcher by registration.
- `packages/pi-plugin/src/tools/index.ts#RegisterToolsOptions`
  `memoryToolEnabled` doc: "The context_researcher needs read-only
  `eidnara_search`; the main agent keeps `eidnara_memory` unless the user's own
  file turned memory off"; `packages/pi-plugin/src/tools/index.ts#registerEidnaraTools`
  `if (opts.memoryToolEnabled !== false)`
  registers it with `allowedActions: opts.memoryActions`, and the default
  applies where that option is left out;
  `packages/pi-plugin/src/subagent-entry.ts:84` `memoryToolEnabled: false`;
  `packages/pi-plugin/src/index.ts#startPiEidnaraRuntime`
  `memoryToolEnabled: !memoryLeftOut`, off where the user's own file turned memory
  off, and `memoryActions: eidnaraMemoryActions(bootProjectDeps.config)`.
- Tests (opencode, `tools.test.ts`):
  `packages/opencode-plugin/src/tools/eidnara-memory/tools.test.ts:1273-1282` approve, enforce, and
  `delete` refusals; `:1285-1363` allowlist suite (`:1308` empty list refuses
  every action with zero transport calls; `:1320` omitted list refuses
  `dispute` and `candidates`; `:1342` omitted list admits `get`; `:1352` partial list);
  `:1469-1485` `dispute` without a tool-call id, from the context-researcher
  agent, and under a `["get"]` allowlist, all with zero transport calls, and
  `EIDNARA_MEMORY_DEFAULT_ACTIONS` excludes `dispute`.
- Tests (pi): `packages/pi-plugin/src/tools/eidnara-memory.test.ts:304-327`
  `list`, `approve`, `enforce`, and a malformed create refused with zero
  transport calls; `:423-436` the default schema omits `dispute` and
  `candidates` and the default allowlist refuses both; `packages/pi-plugin/src/tools/index.test.ts:41-105`
  registration matrix (the context_researcher case registers
  `eidnara_search` and `todowrite` only).

## Failure scenario

If `candidates` were added to the enum but not to the read set, or
`dispute` were added to the read set, a `candidates` call without a
tool-call id would be refused as a mutation (over-strict) or a `dispute` without one would commit under the
`"read"` identity (under-strict, breaking P4's idempotency key). If either
plugin's default allowlist admitted `dispute`, the P4 rollout lever would be
spent at install (D7). If the opencode agent check were removed, a
context-researcher subagent (which receives untrusted retrieved text) could
file disputes (P4 N3).

## Timing windows and dependencies

None; synchronous guards before any network call.

## What a test must construct

- Each action under empty, partial (`["get"]`), and omitted allowlists with a
  fake transport counting calls.
- `toolContext.agent = "context-researcher"` with a valid action; assert the
  refusal text and zero calls (present for `dispute`, `tools.test.ts:1472`).
- Pi: `memoryToolEnabled: false` registration and a disallowed action string
  (both present).
- `get` without a tool-call id runs under the `"read"` identity (not found).
- After P5 U4: `isEidnaraMemoryMutation("candidates") === false`.

## Investigation log

### Q: D7. Should the pi tool gain `allowedActions`?

- Sources examined:
  `packages/pi-plugin/src/tools/eidnara-memory.ts#createEidnaraMemoryTool`,
  `packages/pi-plugin/src/tools/index.ts#RegisterToolsOptions`,
  `packages/pi-plugin/src/tools/index.ts#registerEidnaraTools`,
  `types.ts:18-20`.
- Findings: at `3a3b916b7` pi gated by registration only. #1161 added
  `allowedActions` to the pi tool with the opencode default
  (`EIDNARA_MEMORY_DEFAULT_ACTIONS`, which excluded `dispute` then and
  excludes `candidates` too now), so the P4 rollout lever exists in both
  plugins.
- Missing evidence: none for D7. At the #1164 tip the default list's
  `candidates` membership was undecided; #1168 placed `candidates` in
  `EIDNARA_MEMORY_DEFAULT_ACTIONS`, and #1854 took it out on 27 December
  2026, so an omitted allowlist withholds `dispute` and `candidates`
  (`types.ts:18-20`).
- Conclusion: resolved with answer: both plugins carry the allowlist.
  `candidates` is in the default list of neither, and both plugins add it
  where the configuration they loaded has `contradiction_candidates.enabled`
  or `memory_reviewer.enabled` true.
