# model_execution-payload-hook-owns-the-generation-controls

## Discovery trigger

`crates/host-runtime/src/model_execution/pi.rs:44-45` compiles `assets/pi-model_execution-extension.mjs`
into the runtime with `include_bytes!`, and the hook's own header
(`pi-model_execution-extension.mjs:1-33`) states the contract: loaded last, it replaces the
provider-native output-token and temperature fields with the values ModelExecution
admitted, sends no temperature to a model Pi's registry marks as refusing it or
to a request with thinking on, and
throws on payload shapes it does not recognize. At Pi 0.80.2 the runner logs a handler's throw and sends the payload it had. The hook is the
only place where the admitted generation controls become provider bytes, and
it is JavaScript inside a Rust crate, so the Rust catalog records did not
reach it. The audit traced the controls from the admitted request to the
payload the hook returns.

## Evidence trail

All references are at the tree this record was last revised with.

Admission. `SendRequest` carries `max_output_tokens: u64` and
`temperature: Option<f64>` (`model_execution/protocol.rs:43-45`). The wire form's
generation object carries those two fields and refuses any other (`:104-110`);
`parse_send` rejects a zero or over-bound token count (`:259-261`) and bounds any
present temperature (`:263-269`). A request may omit temperature to keep the
model's native decoding policy, so the hook can receive a bound with no
temperature.


Delivery. `run_pi` writes `PI_MODEL_EXECUTION_EXTENSION_BYTES` to a 0600 file in the
per-run 0700 directory through `PrivateDir::write_private_async` (`pi.rs:430-433`;
`subprocess.rs:1453-1466`, `create_new` refuses an existing path or symlink), so
no installed hook can be swapped under the daemon. The argv disables
extension discovery with `--no-approve --no-extensions` (`pi.rs:502-503`),
pushes each trusted closure extension (`:505-508`), and pushes the hook last
(`:509-510`). The admitted bound reaches the child as
`EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS` (`:523-526`); `EIDNARA_MODEL_EXECUTION_TEMPERATURE` is
set only when the request admitted a temperature (`:527-532`).

The hook. `requiredNumber` (`pi-model_execution-extension.mjs:39`) throws when a
variable is present but empty or not finite; the bound is always required
(`:153`), while temperature is read only when its variable exists (`:154-155`).
After the payload check, `omitTemperature` holds for a model whose registry
entry refuses temperature or for a request with thinking on, and the admitted
temperature is dropped then (`:164-165`). `thinkingOn` (`:70-78`) reads the
payload's top-level `thinking` and, when `additionalModelRequestFields` is an
object, its `thinking`; it returns true when either is an object typed
`enabled` or `adaptive`. A `thinking` typed `disabled` or any other way, or no
`thinking`, keeps the admitted temperature.
The handler throws on a non-object payload, collects every present spelling
from `max_output_tokens`, `max_completion_tokens`, `max_tokens`, and
`maxOutputTokens`, reads Gemini-style `generationConfig` and Bedrock-style
`inferenceConfig` objects and rejects either when present but not an object
(`:182-186`), throws when none is present (`:193-197`), rewrites every collected
spelling, sets `temperature` only when a spelling was present and a temperature
was admitted and kept (`:205-207`), and rewrites `generationConfig` and
`inferenceConfig` with the bound and, when kept, the temperature, preserving
their other keys (`:211-216`, `:221-226`). When `omitTemperature` holds it also
removes any `temperature` already present in those three places (`:208-210`,
`:217-219`, `:227-229`). With no admitted temperature for any other payload the
hook neither writes nor removes a `temperature` field, so an earlier handler's
value or the provider default survives.

Cache markers. A run sends one user message and ends: the argv passes
`--print`, `--no-session`, and `--no-tools` (`pi.rs:492-500`). The handler passes a
payload's `messages` array through `withoutConversationCacheMarkers`
(`pi-model_execution-extension.mjs:199-201`). That function
(`pi-model_execution-extension.mjs:92-110`) removes the Bedrock Converse
`cachePoint` member and the Anthropic `cache_control` member from each content
block of every message whose role is `user`. A block's other members stay, and
a block that held only a `cachePoint` is dropped. The function reads a block's
own members only. A `system` or `developer` message and the payload's
`system` field pass through with their markers, so only the system prompt can
carry cache markers in a run. `withoutConversationCacheMarkers` in
`packages/pi-plugin/src/memory-capture-native.ts:46-66` applies the same rule
to the plugin's capture call through `onPayload` (`:110`).

Check. `pi_model_execution_hook_owns_generation_controls`
(`tests/model_execution_subprocess.rs:2322`) writes the compiled-in bytes to a
scratch file, registers a handler ahead of the hook that sets `temperature: 9`
and adds `providerTouched`, and drives the payloads under Node or Bun with the
two environment variables set to `32000` and `0.25`. It asserts the OpenAI-style
payload carries `max_tokens == 32000`, `temperature == 0.25`, and its unrelated
fields; the Gemini-style payload carries the rewritten `generationConfig` with
`topK` preserved; the Bedrock-style payload carries `inferenceConfig.maxTokens ==
32000`, `temperature == 0.25`, and `topP` preserved, and a non-object
`inferenceConfig` is rejected; a payload with both `max_completion_tokens` and
`max_tokens` has both rewritten; and `{ foo: "bar" }` is rejected. It then
deletes `EIDNARA_MODEL_EXECUTION_TEMPERATURE` and drops the tampering handler
(`tests/model_execution_subprocess.rs:2347-2348`) to model revision 2: an OpenAI-style payload gains
`max_output_tokens == 32000` and no `temperature` (`:2413-2414`), and a Bedrock-style
payload keeps its own `inferenceConfig.temperature == 1` beside the rewritten
bound (`:2417-2418`). The binary is `harness = false`.

`pi_model_execution_hook_omits_temperature_when_thinking_is_on`
(`tests/model_execution_subprocess.rs:3457`) drives the hook with the two
variables set to `4096` and `0.1` and a context whose model carries an empty
`compat`. Bedrock Converse payloads whose `additionalModelRequestFields.thinking`
is typed `enabled` or `adaptive`, one of them carrying
`inferenceConfig.temperature == 0.7`, come back with `inferenceConfig.maxTokens
== 4096`, their `thinking` object, and no `temperature` on the payload or in
`inferenceConfig` (`:3500-3515`). Anthropic Messages payloads whose top-level
`thinking` is typed `enabled` or `adaptive` come back with `max_tokens == 4096`,
their `thinking` object, and no `temperature` (`:3516-3520`). Both shapes with
`thinking` typed `disabled` or absent carry `temperature == 0.1`
(`:3522-3527`).

`pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt`
(`tests/model_execution_subprocess.rs:2198`) drives the hook with a Bedrock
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
(`pi-model_execution-extension.mjs:39-46`, `:157-161`, `:182-186`, `:193-197`).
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
  non-object `inferenceConfig`; the revision 2 path with the temperature
  variable absent; refusing contexts with a preexisting `temperature` in each
  owned place; Bedrock Converse and Anthropic Messages payloads whose
  `thinking` is typed `enabled`, `adaptive`, or `disabled`, or absent, among
  them a thinking-on Converse payload with a preexisting `temperature`; user
  messages and system prompts that carry a cache marker in
  the Bedrock Converse, Anthropic Messages, and OpenAI-completions shapes; a
  user block that carries a marker beside other members.
- Missing: the hook running inside a real Pi process rather than the driver's
  handler array; a non-numeric environment value; a payload whose
  `generationConfig` is present but not an object; a thinking-on Anthropic
  Messages payload with a preexisting top-level `temperature`; a thinking-on
  payload with the temperature variable absent; the hook under a runner
  that catches a handler's throw and sends the payload it had, as Pi 0.80.2
  does, with an assertion that the run fails and no provider request is sent.

## Investigation log

### Q: Can a project-owned extension run after the hook?

- Sources examined: `pi.rs:498-510`; `tests/model_execution_subprocess.rs:1939-1989`.
- Findings: `--no-extensions` disables discovery, only closure extensions and
  the hook are passed with `--extension`, and the hook is pushed last;
  `pi_project_pi_resources_ignored` asserts exactly one `--extension` ending in
  `PI_MODEL_EXECUTION_EXTENSION_FILE` when no closure extension is configured.
- Missing evidence: none for the argv contract.
- Conclusion: resolved; the hook is the final handler under the runner's argv.

### Q: Does the hook trust the environment values?

- Sources examined: `pi-model_execution-extension.mjs:39-46`; `pi.rs:523-532`;
  `model_execution/protocol.rs:265-280`; Pi 0.80.2
  `pi-coding-agent/dist/core/extensions/runner.js:714-744`.
- Findings: the values are formatted from the admitted request. The hook throws
  rather than defaulting when the bound is absent or either value is
  present but not finite; at Pi 0.80.2 that throw is logged and the request goes out as it stood. An absent temperature variable is the revision 2
  contract, not a fault: the hook then leaves temperature to the provider.
- Missing evidence: no test drives the absent-bound or non-numeric path, and
  no test runs the hook under a runner that catches its throw.
- Conclusion: unresolved, needs the hook to end the child on these checks. The
  hook's throw does not fail the request at Pi 0.80.2, so a missing or
  non-finite value sends the request without the admitted bound. The
  plain-system check ends the child with a failing exit status instead
  (`pi-model_execution-extension.mjs:142-152`).

### Q: Does the hook write a temperature for a model whose API refuses it?

- Sources examined: `crates/host-runtime/assets/pi-model_execution-extension.mjs:52-61`, `:141-165`, and `:205-229`;
  Pi 0.80.2 `pi-ai/dist/api/anthropic-messages.js:115` and `:698`, which read
  `model.compat.supportsTemperature` and send no temperature when it is false;
  `pi-coding-agent/dist/core/extensions/runner.js:411-441`, where the handler
  context's `model` getter returns the session model.
- Findings: `modelRefusesTemperature` (`:55`) reads
  `ctx.model.compat.supportsTemperature` and returns true only for `false`; a
  context that throws or carries no model counts as accepting. The handler
  still validates a present temperature variable (`:154-155`), drops it for a
  refusing model (`:164-165`), and deletes a `temperature` an earlier handler left
  on the payload, in `generationConfig`, or in `inferenceConfig` (`:208-210`,
  `:217-219`, `:227-229`), so such a model keeps its native decoding and the
  provider sees no refused field whatever ran before the hook. Every other model keeps the admitted
  temperature while thinking is off, and the host's refusal retry in
  `crates/host-runtime/src/model_execution/pi.rs` still covers models the
  registry does not mark.
  `pi_model_execution_hook_omits_temperature_for_registry_refusing_models`
  (`tests/model_execution_subprocess.rs:2422`) drives refusing, accepting,
  unmarked, throwing, and absent contexts, and refusing contexts whose payloads
  already carry a `temperature` in each of the three places.
- Missing evidence: the driver passes a context object; no test runs the hook
  inside a real Pi process.
- Conclusion: resolved; the guarantee names the registry exception.

### Q: Does the hook send a temperature beside thinking?

- Sources examined: `crates/host-runtime/assets/pi-model_execution-extension.mjs:63-78`
  and `:162-165`; `crates/host-runtime/src/model_execution/pi.rs:97-105` and
  `:517-520`; `crates/daemon/src/bin/eidnara_host/serve.rs:992`; Pi 1.10.0, the
  version `packages/pi-plugin/package.json:31-33` pins for development,
  `pi-coding-agent/dist/core/sdk.js:128-144`, `core/defaults.js:1`,
  `pi-ai/dist/api/bedrock-converse-stream.js:169-174` and `:1059-1120`, and
  `pi-ai/dist/api/anthropic-messages.js:1063-1068` and `:1084-1121`.
- Findings: `PiBackend::new` passes no thinking level, so `run_pi` adds no
  `--thinking` argument. Pi then takes the level from a per-model or default
  setting, falls back to `medium`, and clamps the level to the model's
  capabilities. For a reasoning Claude model Pi's Bedrock Converse
  adapter writes `additionalModelRequestFields.thinking` typed `adaptive` or
  `enabled` with `budget_tokens`; its Anthropic Messages adapter writes a
  top-level `thinking` typed `disabled`, `adaptive`, or `enabled`, and sends no
  temperature while thinking is on. The hook's comment (`:63-69`) records the
  provider's refusal of any temperature but 1 beside thinking, with the text
  `temperature may only be set to 1 when thinking is enabled`, and that Pi
  0.80.2 turns thinking on this way for Opus 5.5.
  `thinkingOn` reads both spellings and the handler omits the temperature
  beside either (`:162-165`), deleting one an earlier handler left in each
  owned place. A payload with `thinking` disabled or absent keeps the admitted
  temperature. The hook reads these two `thinking` spellings; a reasoning
  control spelled another way, such as OpenAI's `reasoning.effort` or Gemini's
  `thinkingConfig`, keeps the admitted temperature. `rejects_temperature`
  (`crates/host-runtime/src/model_execution/pi.rs:815-827`) also matches
  `when thinking is enabled` within the clause that names `temperature`
  (`:821`, `:824-826`), so Pi's error text maps to
  `PI_TEMPERATURE_REJECTED_MESSAGE` (`:910-911`). The fallback then records the
  model ref and runs once more without a temperature (`:297-299`), so a run
  that meets this refusal recovers, and later runs for that ref send none.
  `a_refused_temperature_is_its_own_pi_failure` (`:1212`) asserts both forms of
  the refusal text match (`:1219-1220`) and a text that names thinking and
  temperature in separate clauses does not (`:1244`).
  `pi_model_execution_hook_omits_temperature_when_thinking_is_on`
  (`tests/model_execution_subprocess.rs:3457`) drives both spellings.
  `pi_temperature_refused_beside_thinking_retries_without_temperature`
  (`tests/model_execution_subprocess.rs:3429`) runs a fake Pi (`:933-938`,
  `:703-714`) whose provider answers a request that carries a temperature with
  that refusal and answers one without it; the run completes with the second
  answer, and the marker file shows the first attempt carried the temperature.
- Missing evidence: no test runs the hook inside a real Pi process or against
  Bedrock, and the Pi version inside a deployed harness closure is the one its
  owner installed, which this record does not pin.
- Conclusion: resolved; the guarantee names the thinking exception.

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
`PiBackend::new` (`crates/daemon/src/bin/eidnara_host/serve.rs:992`), so Pi runs
and this hook are on a production path at this head. The Reachability section
above and the catalog's `test-only` label describe the tree before that
wiring, and every clause that says the Pi runs are test-only is invalidated.
The label stays `test-only` until the reclassification of all ModelExecution
records. A Pi run starts in the state root's shared `cwd/` directory
(`subprocess.rs:2496-2500`) and keeps its hook file in the per-run private
directory.
