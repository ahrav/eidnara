# model_execution-payload-hook-owns-the-generation-controls

## Discovery trigger

`crates/host-runtime/src/model_execution/pi.rs#PI_MODEL_EXECUTION_EXTENSION_BYTES`
compiles `assets/pi-model_execution-extension.mjs`
into the runtime with `include_bytes!`, and the hook's own header
(`crates/host-runtime/assets/pi-model_execution-extension.mjs:1-29`) states the contract: loaded last, it replaces the
provider-native output-token fields with the bound ModelExecution
admitted, writes no temperature, and
ends the process on payload shapes it does not recognize. Pi's runner reports a handler's throw and sends the payload it had. The hook is the
only place where the admitted output bound becomes provider bytes, and
it is JavaScript inside a Rust crate, so the Rust catalog records did not
reach it. The audit traced the controls from the admitted request to the
payload the hook returns.

## Evidence trail

All references are at the tree this record was last revised with.

Admission. `SendRequest` carries `max_output_tokens: u64`
(`crates/host-runtime/src/model_execution/protocol.rs#SendRequest`). The wire form's
generation object carries that field and refuses any other
(`crates/host-runtime/src/model_execution/protocol.rs#GenerationParams`), a
`temperature` included; `parse_send` rejects a zero or over-bound token count
(`crates/host-runtime/src/model_execution/protocol.rs:248-250`).

Delivery. `run_pi` writes `PI_MODEL_EXECUTION_EXTENSION_BYTES` to a 0600 file in the
per-run 0700 directory through `PrivateDir::write_private_at`
(`crates/host-runtime/src/model_execution/pi.rs:486-490`;
`crates/host-runtime/src/model_execution/subprocess.rs#write_private_at`, where `create_new` refuses an existing path or symlink), so
no installed hook can be swapped under the daemon. The argv disables
extension discovery with `--no-approve --no-extensions`,
pushes each trusted closure extension, and pushes the hook last
(`crates/host-runtime/src/model_execution/pi.rs:560-568`). The admitted bound reaches the child as
`EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS`
(`crates/host-runtime/src/model_execution/pi.rs:592-595`).

The hook. Every refusal writes a reason to standard error and ends the process,
also where that write fails
(`crates/host-runtime/assets/pi-model_execution-extension.mjs#refuse`), with
status 86 for another model than the named one and 1 for every other reason,
and so does an exception inside the handler
(`crates/host-runtime/assets/pi-model_execution-extension.mjs:278-284`). `requiredNumber`
(`crates/host-runtime/assets/pi-model_execution-extension.mjs#requiredNumber`) refuses a variable that
is absent, empty, or not finite.
The handler (`crates/host-runtime/assets/pi-model_execution-extension.mjs#ownGeneration`)
always requires the bound, refuses a non-object payload, collects every place of
`GENERATION_PLACES` that the payload carries, refuses a nested
generation object that is not an object, and refuses a payload without
the place that the request's model API reads. A generation object is a place also
without a bound in it. The handler rewrites every
collected place with the bound and preserves the other keys. It neither
writes nor removes a `temperature` field, so an earlier handler's value or the
provider default survives.

The log. Where the child ended with a failing status, `run_pi` reads the
last line with the hook's prefix in the child's bounded standard error through
`crates/host-runtime/src/model_execution/pi.rs#hook_refusal` and reports
`eidnara-host: run <run id>: the Pi payload hook refused the request: <reason>`.
The reason is an entry of
`crates/host-runtime/src/model_execution/pi.rs#HOOK_REFUSALS`, or
`another model` without the id. A line whose reason the host does not know
reports nothing, so this report holds no byte of the child's output. The line is
known by its text alone, so the report does not prove that the hook wrote it.

Pi's own Responses requests. For the `openai` models that they list, Pi 1.10.0
and 1.11.0 name a bound, except at the provider's own address under a credential
that does not begin with `sk-`; a model whose settings hold
`supportsMaxOutputTokens: false` gets none under any credential. Pi takes the
credential without `sk-` for a Sign in with ChatGPT
token, for which, by a comment in its source, the provider rejects the field.
In runs of both releases behind a local stand-in on 2026-12-27 the hook
refused the request under such a credential, and with an `sk-` key the request
left with the run's bound.

Cache markers. A run sends one user message and ends: the argv passes
`--print`, `--no-session`, and `--no-tools`
(`crates/host-runtime/src/model_execution/pi.rs:550-558`). The handler passes a
payload's `messages` array through `withoutConversationCacheMarkers`
(`crates/host-runtime/assets/pi-model_execution-extension.mjs#withoutConversationCacheMarkers`). That function
removes the Bedrock Converse
`cachePoint` member and the Anthropic `cache_control` member from each content
block of every message whose role is `user`. A block's other members stay, and
a block that held only a `cachePoint` is dropped. The function reads a block's
own members only. A `system` or `developer` message and the payload's
`system` field pass through with their markers, so only the system prompt can
carry cache markers in a run.
`packages/pi-plugin/src/memory-capture-native.ts#withoutConversationCacheMarkers` applies the same rule
to the plugin's capture call through `onPayload`
(`packages/pi-plugin/src/memory-capture-native.ts:225`).

Check. `pi_model_execution_hook_owns_generation_controls`
(`crates/host-runtime/tests/model_execution_subprocess.rs#pi_model_execution_hook_owns_generation_controls`) writes the compiled-in bytes to a
scratch file, registers a handler ahead of the hook that sets `temperature: 9`
and adds `providerTouched`, and drives the payloads under Node or Bun with the
output-token variable set to `32000`. It asserts the OpenAI-style
payload carries `max_tokens == 32000`, the earlier handler's `temperature == 9`, and its unrelated
fields; the Gemini-style payload carries the rewritten `config` with
`topK` preserved; the Bedrock-style payload carries `inferenceConfig.maxTokens ==
32000`, with its own `temperature == 1.9` and `topP` preserved; and a payload with both `max_completion_tokens` and
`max_tokens` has both rewritten. It then
drops the tampering handler: an OpenAI-style, a Bedrock-style, and a Google-style
payload without a temperature come back with the rewritten bound and none
(`crates/host-runtime/tests/model_execution_subprocess.rs:3354-3373`). A Bedrock-style
payload whose `inferenceConfig` is empty comes back with the bound in it. Pi's
Responses payload with a bound of its own, under `openai-responses`, comes back
whole with the admitted bound. An `openai-completions` payload with `max_tokens`
and a larger bound in `max_output_tokens` and in `maxOutputTokens`, which that API
does not read, has all three rewritten. The binary is `harness = false`.

`crates/host-runtime/tests/model_execution_subprocess.rs#pi_model_execution_hook_refuses_before_any_request`
drives each refusal under a driver that catches a handler's throw as Pi's
runner does. Each ends the process with a failing status and its line alone on
standard error, nothing is sent, and `hook_refusal` names the reason, so a
driven reason that the host's list lacks fails there; a new one needs a case.
An absent, an empty, a non-numeric and an infinite output-token variable are
refused among them, and so is a Responses payload whose bound stands in
`max_tokens`.
`crates/host-runtime/tests/model_execution_subprocess.rs#pi_run_that_the_hook_refused_leaves_the_reason_in_the_log`
reads the whole standard error of a process that makes six runs with a
fixture child, and each run's error: a missing bound, among other lines, and another model leave
their lines, each behind the time of a report, and a
secret-shaped text, alone and behind the hook's prefix, a refusal's line
behind a clean exit, and one in the output of a child that the host stopped at
the bound of its standard error leave none. The test also gives `hook_refusal`
lines that only resemble a reason (one with more text behind it, one behind a
second blank, one with a blank behind it, one cut short, and the head of another
model without its colon), and it names none.
`crates/host-runtime/tests/harness_closure.rs#pi_closure_hook_holds_the_admitted_generation_at_a_provider_peer`
runs the hook inside a real Pi process. It is ignored by default and CI runs it
by name. An extension of the test moves the address of `anthropic`, `google`, and
`openai` to a local peer, so its Responses requests carry a bound of Pi's own. The two
`amazon-bedrock` runs reach the peer by the endpoint that `with_bedrock` sets. The runs stand in a
child of the test binary, whose standard error the test reads: each of the four
refused runs leaves its reason line there, and no other run leaves one.

`pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt`
(`crates/host-runtime/tests/model_execution_subprocess.rs#pi_model_execution_hook_keeps_cache_writes_to_the_system_prompt`) drives the hook with a Bedrock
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

The hook is on the path of every Pi run, and the daemon's host binary
constructs `PiBackend::new`
(`crates/daemon/src/bin/eidnara_host/serve.rs:1602-1624`), so the runs are on a
production path. The catalog's label moves with the other ModelExecution
records when they are reclassified together.

## Failure scenario

An earlier extension in the load chain, or a provider's default, sets a larger
output-token limit in a spelling the hook does not rewrite, or a new provider
wire family arrives with no recognized field. The request runs with a budget
the caller never admitted, and the byte charge ModelExecution accounted for the run is
wrong. A Pi release that marks a user message in a third spelling leaves that
marker in place, and each run then pays the provider's cache-write premium for
an entry that no later request of the run reads.

A check in the hook throws instead of ending the process: the output-token
variable is missing, empty, or not finite, the payload is not an
object, a generation object is present but not an object,
or the payload lacks the place that its request's model API reads. Pi's runner
catches the throw, reports it, and sends the payload it had
(`emitBeforeProviderRequest` in Pi 1.10.0's
`dist/core/extensions/runner.js`), so the request runs
with the limit Pi or an earlier handler set. Current code does not reach this:
each check goes through `refuse`, and the handler turns any other exception into
a refusal. The adapter sets the output-token
variable from the admitted request on every run, so the
variable conditions need a fault outside the adapter; the payload conditions
need a provider payload in a shape the hook does not recognize, such as Pi's
Responses request at the provider's own address under a credential that does
not begin with `sk-`.

A refusal's reason stays on the child's standard error. That child then fails
with an exit status alone, and the log to which the status sends a person holds
no reason. A new reason of the hook that the host's list lacks has that effect,
and so has a line that never reaches the host: the hook exits right behind its
write, so a write that fails, or that Node still holds behind a full pipe, is lost.

## Timing windows and dependencies

None. The hook runs synchronously inside Pi's handler chain on every request;
the property depends on Pi invoking `before_provider_request` handlers in
registration order, which the runner's argv order and the test's handler
array both assume. The cache-marker clause depends on the run staying
single-turn, which the argv fixes. Pi's retry of a failed attempt, which the
adapter turns off in its child
(`crates/host-runtime/src/model_execution/pi.rs#PI_CHILD_SETTINGS`, and for the AWS client's further attempts
`crates/host-runtime/src/model_execution/pi.rs#PI_CHILD_RUNTIME_ENV`), would send the
same user message again (`auto_retry_start`, up to three retries by default); a
marker on that message would be read only by such a retry within the run, when the provider
had processed the failed attempt, and would cost the write premium on every
run.

## What a test must construct

- Present: a tampering handler ahead of the hook; OpenAI-style, Gemini-style,
  Bedrock-style, and two-spelling payloads; a generation object without a bound;
  Pi's Responses payload with a bound under `openai-responses`; top-level bounds
  in spellings that the request's API does not read beside the one it reads; one
  unrecognized shape; a bound in a
  place that the request's API does not read; Pi's Responses payload without a
  bound under both Responses APIs; a
  non-object `inferenceConfig`, `generationConfig`, and `config`; an absent, an
  empty, a non-numeric and an infinite environment value; a payload that carries a `temperature` and one
  that carries none in each
  owned place; user messages and system prompts that carry a cache marker in
  the Bedrock Converse, Anthropic Messages, and OpenAI-completions shapes; a
  user block that carries a marker beside other members; a driver that catches a
  handler's throw and sends the payload it had, as Pi's runner does; the hook
  inside a real Pi process at a moved provider address; a child's standard
  error with a refusal behind another one and among other lines, another model's
  id, and a text that the host does not know; a refusal's line behind a clean
  exit, and one in the output of a child that the host stopped.
- Missing: in the repository's
  tests, a real Pi process that sends an OpenAI Responses request to OpenAI's own
  address, with the bound under an `sk-` key and the refusal under another
  credential.

## Investigation log

### Q: Can a project-owned extension run after the hook?

- Sources examined: `crates/host-runtime/src/model_execution/pi.rs:560-568`;
  `crates/host-runtime/tests/model_execution_subprocess.rs#pi_project_pi_resources_ignored`.
- Findings: `--no-extensions` disables discovery, only closure extensions and
  the hook are passed with `--extension`, and the hook is pushed last;
  `pi_project_pi_resources_ignored` asserts exactly one `--extension` ending in
  `PI_MODEL_EXECUTION_EXTENSION_FILE` when no closure extension is configured.
- Missing evidence: none for the argv contract.
- Conclusion: resolved; the hook is the final handler under the runner's argv.

### Q: Does the hook trust the environment values?

- Sources examined:
  `crates/host-runtime/assets/pi-model_execution-extension.mjs#requiredNumber`;
  `crates/host-runtime/src/model_execution/pi.rs:592-595`;
  `crates/host-runtime/src/model_execution/protocol.rs:246-258`; Pi 1.10.0's
  `dist/core/extensions/runner.js`;
  `crates/host-runtime/tests/model_execution_subprocess.rs#pi_model_execution_hook_refuses_before_any_request`.
- Findings: the bound is formatted from the admitted request. The hook ends the
  process rather than defaulting when it is absent, empty, or
  not finite, so no request goes out.
- Missing evidence: none; `pi_model_execution_hook_refuses_before_any_request`
  drives an absent, an empty, a non-numeric and an infinite value.
- Conclusion: resolved; under a missing, empty, or non-finite value no request leaves.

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
- Missing evidence: none for the hook; the peer test inside a real Pi process
  reads the temperature of each request that it sends.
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
`PiBackend::new` (`crates/daemon/src/bin/eidnara_host/serve.rs:1610`), so Pi runs
and this hook are on a production path at this head. The catalog's
`test-only` label describes the tree before that
wiring, and every clause that says the Pi runs are test-only is invalidated.
The label stays `test-only` until the reclassification of all ModelExecution
records. A Pi run starts in the state root's shared `cwd/` directory
(`crates/host-runtime/src/model_execution/subprocess.rs#work_dir`) and keeps its hook file in the per-run private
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
