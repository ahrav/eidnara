# model_execution-payload-hook-owns-the-generation-controls

## Discovery trigger

`crates/host-runtime/src/model_execution/pi.rs:42-43` compiles `assets/pi-model_execution-extension.mjs`
into the runtime with `include_bytes!`, and the hook's own header
(`pi-model_execution-extension.mjs:1-28`) states the contract: loaded last, it replaces the
provider-native output-token fields with the bound ModelExecution
admitted, writes no temperature, and
throws on payload shapes it does not recognize. At Pi 0.80.2 the runner logs a handler's throw and sends the payload it had. The hook is the
only place where the admitted output bound becomes provider bytes, and
it is JavaScript inside a Rust crate, so the Rust catalog records did not
reach it. The audit traced the controls from the admitted request to the
payload the hook returns.

## Evidence trail

All references are at the tree this record was last revised with.

Admission. `SendRequest` carries `max_output_tokens: u64`
(`model_execution/protocol.rs:43`). The wire form's
generation object carries that field and refuses any other (`:101-105`), a
`temperature` included; `parse_send` rejects a zero or over-bound token count
(`:248-250`).

Delivery. `run_pi` writes `PI_MODEL_EXECUTION_EXTENSION_BYTES` to a 0600 file in the
per-run 0700 directory through `PrivateDir::write_private_async` (`pi.rs:430-433`;
`subprocess.rs:1453-1466`, `create_new` refuses an existing path or symlink), so
no installed hook can be swapped under the daemon. The argv disables
extension discovery with `--no-approve --no-extensions` (`pi.rs:460-461`),
pushes each trusted closure extension (`:463-466`), and pushes the hook last
(`:467-468`). The admitted bound reaches the child as
`EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS` (`:481-484`).

The hook. Every refusal writes a reason to standard error and ends the process
with status 1 (`pi-model_execution-extension.mjs:53-59`), and so does an exception
inside the handler (`:228-232`). `requiredNumber` (`:61-68`) refuses a variable that
is absent, empty, or not finite, and the bound is always required (`:187`).
The handler refuses a non-object payload (`:188`), collects every place of
`GENERATION_PLACES` that the payload carries (`:41-49`, `:193-195`), refuses a nested
generation object that is not an object (`:198-202`), and refuses a payload without
the place that the request's model API reads (`:207-211`). It rewrites every
collected place with the bound and preserves the other keys (`:212-225`). It neither
writes nor removes a `temperature` field, so an earlier handler's value or the
provider default survives.

Cache markers. A run sends one user message and ends: the argv passes
`--print`, `--no-session`, and `--no-tools` (`pi.rs:492-500`). The handler passes a
payload's `messages` array through `withoutConversationCacheMarkers`
(`pi-model_execution-extension.mjs:173-175`). That function
(`pi-model_execution-extension.mjs:68-86`) removes the Bedrock Converse
`cachePoint` member and the Anthropic `cache_control` member from each content
block of every message whose role is `user`. A block's other members stay, and
a block that held only a `cachePoint` is dropped. The function reads a block's
own members only. A `system` or `developer` message and the payload's
`system` field pass through with their markers, so only the system prompt can
carry cache markers in a run. `withoutConversationCacheMarkers` in
`packages/pi-plugin/src/memory-capture-native.ts:46-66` applies the same rule
to the plugin's capture call through `onPayload` (`:110`).

Check. `pi_model_execution_hook_owns_generation_controls`
(`tests/model_execution_subprocess.rs:2283`) writes the compiled-in bytes to a
scratch file, registers a handler ahead of the hook that sets `temperature: 9`
and adds `providerTouched`, and drives the payloads under Node or Bun with the
output-token variable set to `32000`. It asserts the OpenAI-style
payload carries `max_tokens == 32000`, the earlier handler's `temperature == 9`, and its unrelated
fields; the Gemini-style payload carries the rewritten `generationConfig` with
`topK` preserved; the Bedrock-style payload carries `inferenceConfig.maxTokens ==
32000`, with its own `temperature == 1.9` and `topP` preserved, and a non-object
`inferenceConfig` is rejected; a payload with both `max_completion_tokens` and
`max_tokens` has both rewritten; and `{ foo: "bar" }` is rejected. It then
drops the tampering handler: an OpenAI-style, a Bedrock-style, and a Google-style
payload without a temperature come back with the rewritten bound and none
(`tests/model_execution_subprocess.rs:2334-2338`, `:2436-2455`). The binary is `harness = false`.

`pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt`
(`tests/model_execution_subprocess.rs:2153`) drives the hook with a Bedrock
Converse payload, an Anthropic Messages payload, and OpenAI-completions
payloads that carry the system prompt as a `system` and as a `developer`
message. It asserts each user message comes back with its other blocks and no
marker, each system prompt and an assistant message keep their markers, and a
user message whose content is a string is unchanged. A last payload carries
user blocks that an earlier handler could leave: a `cachePoint` beside a
`text` member, a block with both markers beside its text, a block with both
markers and nothing else, standalone `cachePoint` blocks whose value is `null`
and a string, a block whose `cachePoint` sits on its prototype, and an array
entry. The test asserts the text members and the array entry come back and no
marker does.

## Reachability

The hook is on the path of every Pi run, but the runs themselves are test-only
at this tree: `PiBackend::new`, `PiBackend::with_limits`, and `run_pi` have no
caller outside `tests/model_execution_subprocess.rs`, the same fact
`model_execution-child-environment-carries-only-the-provider-row` records for the spawn
path. The label moves with the other ModelExecution records when the daemon wires a
real backend.

## Failure scenario

An earlier extension in the load chain, or a provider's default, sets a larger
output-token limit in a spelling the hook does not rewrite, or a new provider
wire family arrives with no recognized field. The request runs with a budget
the caller never admitted, and the byte charge ModelExecution accounted for the run is
wrong. A Pi release that marks a user message in a third spelling leaves that
marker in place, and each run then pays the provider's cache-write premium for
an entry only a Pi retry reads.

A check in the hook throws inside Pi: the output-token variable is missing, a
generation-control variable is empty or not finite, the payload is not an
object, `generationConfig` or `inferenceConfig` is present but not an object,
or the payload carries no recognized output-token field
(`pi-model_execution-extension.mjs:32-39`, `:135-139`, `:156-160`, `:167-171`).
Pi 0.80.2 catches the throw, reports it, and sends the payload it had
(`pi-coding-agent/dist/core/extensions/runner.js:714-744`), so the request runs
with the limit Pi or an earlier handler set. Current code reaches this when a
Pi run meets one of those conditions. The adapter sets the output-token
variable from the admitted request on every run (`pi.rs:523-526`), so the
variable conditions need a fault outside the adapter; the payload conditions
need a provider payload in a shape the hook does not recognize.

## Timing windows and dependencies

None. The hook runs synchronously inside Pi's handler chain on every request;
the property depends on Pi invoking `before_provider_request` handlers in
registration order, which the runner's argv order and the test's handler
array both assume. The cache-marker clause depends on the run staying
single-turn, which the argv fixes. Pi's retry of a failed attempt sends the
same user message again (`auto_retry_start`, up to three retries by default); a
marker on that message would be read only by such a retry, when the provider
had processed the failed attempt, and would cost the write premium on every
run.

## What a test must construct

- Present: a tampering handler ahead of the hook; OpenAI-style, Gemini-style,
  Bedrock-style, and two-spelling payloads; one unrecognized shape; a
  non-object `inferenceConfig`; a payload that carries a `temperature` and one
  that carries none in each
  owned place; user messages and system prompts that carry a cache marker in
  the Bedrock Converse, Anthropic Messages, and OpenAI-completions shapes; a
  user block that carries a marker beside other members.
- Missing: the hook running inside a real Pi process rather than the driver's
  handler array; a non-numeric environment value; a payload whose
  `generationConfig` is present but not an object; the hook under a runner
  that catches a handler's throw and sends the payload it had, as Pi 0.80.2
  does, with an assertion that the run fails and no provider request is sent.

## Investigation log

### Q: Can a project-owned extension run after the hook?

- Sources examined: `pi.rs:498-510`; `tests/model_execution_subprocess.rs:1877-1927`.
- Findings: `--no-extensions` disables discovery, only closure extensions and
  the hook are passed with `--extension`, and the hook is pushed last;
  `pi_project_pi_resources_ignored` asserts exactly one `--extension` ending in
  `PI_MODEL_EXECUTION_EXTENSION_FILE` when no closure extension is configured.
- Missing evidence: none for the argv contract.
- Conclusion: resolved; the hook is the final handler under the runner's argv.

### Q: Does the hook trust the environment values?

- Sources examined: `pi-model_execution-extension.mjs:32-39`; `pi.rs:523-532`;
  `model_execution/protocol.rs:246-258`; Pi 0.80.2
  `pi-coding-agent/dist/core/extensions/runner.js:714-744`.
- Findings: the bound is formatted from the admitted request. The hook throws
  rather than defaulting when it is absent or
  present but not finite; at Pi 0.80.2 that throw is logged and the request goes out as it stood.
- Missing evidence: no test drives the absent-bound or non-numeric path, and
  no test runs the hook under a runner that catches its throw.
- Conclusion: unresolved, needs the hook to end the child on these checks. The
  hook's throw does not fail the request at Pi 0.80.2, so a missing or
  non-finite value sends the request without the admitted bound. The
  plain-system check ends the child with a failing exit status instead
  (`pi-model_execution-extension.mjs:118-128`).

### Q: Does a request carry a temperature that the model's API refuses?

- Sources examined: `crates/host-runtime/assets/pi-model_execution-extension.mjs`;
  `crates/host-runtime/src/model_execution/protocol.rs`; one Converse request with a
  temperature of 0.1 to each of ten models on Bedrock (2026-12-24).
- Findings: all ten models refused the field and answered without it. The wire
  carries none and the hook writes none, so the daemon asks no model for one and
  the model decodes by its own policy. A temperature
  that an owner's provider extension writes is that extension's: the hook sends
  it as it stands, also to a model whose registry entry sets
  `compat.supportsTemperature: false`.
- Missing evidence: the driver passes a context object; no test runs the hook
  inside a real Pi process.
- Conclusion: resolved; the daemon asks for no temperature.

## Dated note (2026-10-12, #989)

Dated note, 2026-10-12, #989 (spec #988 amendment A1): the host wire has one
unversioned contract, so every clause here that names a protocol version,
numbered revision, version-skew refusal, or retired-field refusal is
invalidated. At the #989 head, routed envelope, context, memory-capture,
note-evaluation, discovery, and transform bodies carry no `v`; transform
ignores a field named `v` and the former carriers, strict bodies refuse them
as unknown fields, `transform_revision_unsupported` and
`transform_tail_delta_retired` no longer exist, `transform/revision_3.rs` is
`transform/window_admission.rs`, `transform/revision_goldens.rs` is
`transform/recorded_goldens.rs`, and the golden fixture `transform-revision-2-goldens.json` is now
`transform-recorded-goldens.json`; `serve_native` remains until #993; the
`session.send` generation object carries `max_output_tokens` and an optional
`temperature` with no `revision`; absence of `temperature` selects the
model-native decoding policy. Line anchors into files #989 changed are as of
their earlier recorded head.

## Dated note (2026-10-12, #993)

Dated note, 2026-10-12, #993 (spec #988 milestone U3): the transform request
carries no `serve_native`. The `pi` and `opencode-aisdk` profiles send
`native_messages` as their only window, the daemon derives the pass's CK from
it through the profile's codec before any projection and always serves native
recipes, and the `owned-llmrunner` and `claude-code-anthropic` profiles send
`messages`. Every clause here that names `serve_native`, a CK window sent
beside the native window, or the Pi check that aligned rows with `messages` is
invalidated; line anchors into files #993 changed are as of their earlier
recorded head.

## Dated note (2026-11-19, #1223)

Dated note, 2026-11-19, #1223: the daemon's host binary constructs
`PiBackend::new` (`crates/daemon/src/bin/eidnara_host/serve.rs:1004`), so Pi runs
and this hook are on a production path at this head. The Reachability section
above and the catalog's `test-only` label describe the tree before that
wiring, and every clause that says the Pi runs are test-only is invalidated.
The label stays `test-only` until the reclassification of all ModelExecution
records. A Pi run starts in the state root's shared `cwd/` directory
(`subprocess.rs:2496-2500`) and keeps its hook file in the per-run private
directory.

## Dated note (2026-12-24, no temperature is asked for)

Dated note, 2026-12-24: the `session.send` generation object carries
`max_output_tokens` alone, no variable of the hook holds a temperature, and the
hook reads no `compat.supportsTemperature`. The clauses of the notes above that
name an optional `temperature` are invalidated. The hook ends the process on
every refusal at this head, so the clauses that say it throws, and that Pi then
sends the payload as it stood, describe an earlier one;
`pi_model_execution_hook_refuses_before_any_request` drives the refusals,
with a missing output-token variable among them, under a driver that catches a
throw as Pi's runner does.
