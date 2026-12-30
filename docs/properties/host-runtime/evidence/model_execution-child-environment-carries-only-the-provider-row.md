# model_execution-child-environment-carries-only-the-provider-row

## Discovery trigger

`HOST_LAUNCH_IDENTITY_VARS` at `subprocess.rs:32-37` carries the reason for
this record: a harness child that inherited `EIDNARA_MODULE_ID` and
`EIDNARA_LAUNCH_NONCE` "could reconnect to the daemon as the supervised
module". The second half of the guarantee is about ambient credentials: an
`AWS_ACCESS_KEY_ID` or `LD_PRELOAD` in the daemon's environment must not reach
a harness the user did not choose. The audit traced what the child actually
receives from snapshot capture through `env_clear` at spawn.

## Evidence trail

All references are at the tree this record was last revised with.

Capture. `EnvSnapshot::from_vars` at `subprocess.rs:189-203` filters the
launch-identity names out of every snapshot regardless of construction path.
`capture_from` at `:164-185` wraps it and charges each entry its string bytes
plus two plus `ENV_ENTRY_OVERHEAD_BYTES` (128, `config.rs:120`), rejecting the
snapshot when the sum exceeds `MAX_ENV_SNAPSHOT_BYTES` (1536 KiB,
`config.rs:116`).

Selection. `provider_row` at `subprocess.rs:222-254` maps the canonical
provider to a row specification (`provider_row_spec`, `:124-155`): one
variable for `anthropic`, `google`, and `openai`, and for `amazon-bedrock` the
access key, the secret key, the region, and an optional session token. It
looks up each named variable (`:229-244`), treats an empty value as absent
(`:237-239`), rejects a value over `CREDENTIAL_VALUE_CAP_BYTES` (16 KiB,
`:53`, check at `:240-242`), fails with `CredentialMissing` when a required
variable is absent (`:250`), and returns the row in specification order
(`:245-253`). Nothing else from the snapshot is returned. The doc at `:221`
states the intended effect: no loader, proxy, cloud-chain, `PATH`, `HOME`, or
unrelated provider variable survives.

Composition. Both adapters start `child_env` from the row
`aws_refresh::child_credentials` returns (`aws_refresh.rs:576-614`):
`provider_row`'s row, or, for `amazon-bedrock` under an AWS profile source, the
leased access key, secret key, session token, and region. They append
only adapter-owned variables. OpenCode
(`crates/host-runtime/src/model_execution/opencode.rs:257-268`, `:314-353`)
adds `OPENCODE_DB`, `OPENCODE_CONFIG_CONTENT`,
`OPENCODE_DISABLE_PROJECT_CONFIG`, `OPENCODE_DISABLE_SHARE`,
`OPENCODE_DISABLE_MODELS_FETCH`, `npm_config_offline`,
`EIDNARA_MODEL_EXECUTION_CHILD`, `HOME`, and, for a run whose row is `google`'s,
`GOOGLE_GENERATIVE_AI_API_KEY`: the row's `GEMINI_API_KEY` value again, under the
name that the Google client of OpenCode 1.19.6 reads. That name is measured for
a release: no test asks a real OpenCode for it. Pi adds to the row
(`crates/host-runtime/src/model_execution/pi.rs:443-454`) `EIDNARA_PI_SUBAGENT`,
`EIDNARA_MODEL_EXECUTION_MODEL`, `EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS`, `HOME`,
`PI_CODING_AGENT_DIR`, and the switches of
`crates/host-runtime/src/model_execution/pi.rs#PI_CHILD_RUNTIME_ENV`, which are
`AWS_MAX_ATTEMPTS`, `JITI_FS_CACHE`, `NODE_DISABLE_COMPILE_CACHE`, and `WS_NO_BUFFER_UTIL`
(`crates/host-runtime/src/model_execution/pi.rs:587-611`). For a run of `amazon-bedrock`,
`crates/host-runtime/src/model_execution/pi.rs#run_pi` also adds what
`crates/host-runtime/src/model_execution/bedrock.rs#child_env` gives of the user's Bedrock settings:
`AWS_ENDPOINT_URL_BEDROCK_RUNTIME` where an address is set and `AWS_BEDROCK_FORCE_HTTP1` where HTTP/1.1 is forced.
For a request that asks for its system text as written, it adds `EIDNARA_MODEL_EXECUTION_PLAIN_SYSTEM` (`crates/host-runtime/src/model_execution/pi.rs:596-601`).
The `OPENCODE_CONFIG_CONTENT` value is bounded before spawn by
`MAX_OPENCODE_CONFIG_BYTES`
(`crates/host-runtime/src/model_execution/opencode.rs:219-231`).

Spawn. `run` calls `.env_clear()` at `subprocess.rs:431` and then sets exactly
the entries of `spec.env` at `:566-568`. The daemon's own environment is never
inherited.

Existing checks, verified. Three are unit-level against `EnvSnapshot`:

- `env_snapshot_strips_launch_identity`
  (`crates/host-runtime/tests/model_execution_subprocess.rs#env_snapshot_strips_launch_identity`): both identity names are removed
  and `KEEP_ME` survives.
- `env_snapshot_admission_charges_per_entry_overhead`
  (`crates/host-runtime/tests/model_execution_subprocess.rs#env_snapshot_admission_charges_per_entry_overhead`): 16,384
  one-byte variables are under the cap on string bytes alone
  (`crates/host-runtime/tests/model_execution_subprocess.rs:5911-5921`)
  yet rejected (`:5922-5926`); 100 ordinary variables admit (`:5928-5932`).
- `provider_rows_exclude_ambient_credentials_and_enforce_caps`
  (`crates/host-runtime/tests/model_execution_subprocess.rs#provider_rows_exclude_ambient_credentials_and_enforce_caps`): from a snapshot holding two credentials plus `AWS`, proxy,
  `PATH`, and `LD_PRELOAD` entries, the OpenCode anthropic row is exactly one
  pair, the Pi `openai-codex` alias selects the OpenAI row, `custom` is
  `provider_unsupported`, a 16 KiB + 1 value is
  `credential_value_too_large`, and the source claim equals the pinned
  `anthropic env` vector.

Five more exercise a real spawn. The fixture design is itself evidence: the
fixture binary receives its test controls only through the credential value
(`crates/host-runtime/tests/model_execution_subprocess.rs#fixture_snapshot` encodes them as JSON inside all three
credential variables; `crates/host-runtime/tests/model_execution_subprocess.rs#install_fixture_controls` decodes the
first one present and panics if none arrived). A fixture run that completes
therefore proves that a usable credential row reached the child, and not that no
other credential did.

- `opencode_argv_env_stdin_contract` (`crates/host-runtime/tests/model_execution_subprocess.rs#opencode_argv_env_stdin_contract`) reads the child's
  `env.json` and asserts the adapter variables, `ANTHROPIC_API_KEY`
  equal to the sentinel, and the absence of both identity names.
- `pi_argv_privacy_contract` (`crates/host-runtime/tests/model_execution_subprocess.rs#pi_argv_privacy_contract`) does the same for Pi.
- `opencode_google_child_gets_the_key_by_its_clients_name` (`crates/host-runtime/tests/model_execution_subprocess.rs#opencode_google_child_gets_the_key_by_its_clients_name`)
  asserts for a `google` run that `GEMINI_API_KEY` reads as the fixture records
  it and that `GOOGLE_GENERATIVE_AI_API_KEY` holds the snapshot's value.
  `opencode_argv_env_stdin_contract` asserts that an `anthropic` run has no
  variable of that name, and `pi_provider_alias_mapping` that a Pi run of `google`
  has none.
- `profile_rows_reach_each_child_alone_and_rotate_through_one_owner` (`crates/host-runtime/tests/model_execution_subprocess.rs#profile_rows_reach_each_child_alone_and_rotate_through_one_owner`)
  asserts that a Bedrock child of each harness has the leased row, no other
  `AWS_` name but the `AWS_MAX_ATTEMPTS` of Pi's adapter in Pi's child, and no
  `ANTHROPIC_API_KEY`.

`crates/host-runtime/tests/model_execution_protocol.rs#credential_snapshot_must_match_before_backend_spawn`
covers the send-time check in
`CredentialVerifier::verify` (`crates/host-runtime/src/model_execution/mod.rs#verify`): a route without a fingerprint
gets `credential_unavailable` and `backend.starts() == 0`, and so does one with
the claim of another key; a route with the correct fingerprint that also states
`not_moved` for the provider refuses a provider the host has no row for
in the same way, and then admits and starts one backend.

## Failure scenario

Two distinct leaks, both closed by `env_clear` plus single-row selection:

1. The daemon runs with `EIDNARA_MODULE_ID` set. A forwarded environment lets
   the harness child open the daemon's socket as the module and issue
   privileged control operations.
2. The daemon runs with both `ANTHROPIC_API_KEY` and `OPENAI_API_KEY`. A
   request names `anthropic`; a forwarded environment hands the OpenAI key to
   the OpenCode child, which could send it to any endpoint it chooses.

## Timing windows and dependencies

None. The environment is fixed before `spawn` at `subprocess.rs:1446`, and
`env_clear` makes the daemon's later environment changes irrelevant.

The record's `Check` line puts "the 16 KiB per-value credential cap" on the
values of the credential row: only a credential value is capped per-value
(`crates/host-runtime/src/model_execution/subprocess.rs:240-242`).
`OPENCODE_CONFIG_CONTENT` has its own cap at
`crates/host-runtime/src/model_execution/opencode.rs:220`; the
value of `GOOGLE_GENERATIVE_AI_API_KEY` is the row's, within the credential cap.
A row holds at most four
variables (`subprocess.rs:124-155`), each within the 16 KiB value cap.

## What a test must construct

The spawn tests assert presence of the selected credential but not the absence of
every unselected one. `install_fixture_controls` decodes the first credential name
present, in the order `ANTHROPIC_API_KEY`, `GEMINI_API_KEY`, `OPENAI_API_KEY`,
`AWS_SECRET_ACCESS_KEY`, and writes the sentinel over that name alone
(`crates/host-runtime/tests/model_execution_subprocess.rs#install_fixture_controls`). A
leaked name ahead of the selected one therefore fails a test that asserts the
sentinel under the selected name, as `pi_argv_privacy_contract` does for OpenAI.
A leaked name behind it passes: `OPENAI_API_KEY` in
`opencode_argv_env_stdin_contract` and in
`opencode_google_child_gets_the_key_by_its_clients_name`. An assertion that
`env.json` holds no name of an unselected row would pin "exactly one provider's
row" at the spawn boundary rather than at the `provider_row` unit boundary.

## Investigation log

### Q: Does the child receive the snapshot, or only the provider row?

- Sources examined: `subprocess.rs:221-254`, `:431`, `:566-568`;
  `crates/host-runtime/src/model_execution/opencode.rs:257-268`, `:314-353`;
  `crates/host-runtime/src/model_execution/pi.rs:443-454`, `:587-611`; the record's
  `Guarantee` line.
- Findings: only the provider row plus adapter-owned variables. The record's
  phrase "the admitted snapshot with the launch identity stripped and exactly
  one provider credential row" reads as though the rest of the snapshot is
  forwarded. It is not; the snapshot exists to be selected from, and
  `from_vars` stripping is defence in depth behind `provider_row`. The
  `Check` line ("exactly the variables of the selected provider's row") matches the
  code.
- Missing evidence: none for the mechanism.
- Conclusion: resolved with answer: the child environment is the provider row
  plus adapter-owned variables, and the record's `Guarantee` now says exactly
  that; the code and the record agree.

### Q: Is there an in-tree production caller that captures the real environment?

- Sources examined: `rg` for `capture_from`, `new_with_credentials`, and
  `EnvSnapshot` outside `src/model_execution` and `tests`, and for `ModelExecutionComponent::new`
  outside tests.
- Findings: none. Every `capture_from` and `new_with_credentials` call is in
  a test. `ModelExecutionComponent::new` at `crates/host-runtime/src/model_execution/mod.rs#new` sets `credential_verifier`
  to `None`, so a component built that way skips the fingerprint check at
  `crates/host-runtime/src/model_execution/mod.rs#handle`.
- Missing evidence: the daemon wiring that constructs the snapshot from the
  process environment and chooses between `new` and `new_with_credentials`.
- Conclusion: resolved with answer: the record is `test-only`. In this checkout
  the aggregate cap and the verifier are reached only from tests, and the daemon
  wiring that would decide the production path is scheduled for U4.

## Dated note (2026-11-25, #1240)

Dated note, 2026-11-25, #1240: at this head the daemon's host binary captures
its startup environment with `EnvSnapshot::capture_from`
(`crates/daemon/src/bin/eidnara_host/serve.rs:1241`) and constructs the
component with `new_with_credentials` when its startup envelope carries
credentials or an AWS source
(`crates/daemon/src/bin/eidnara_host/serve.rs:1055-1057`, `:1265-1274`). Every
clause in this record that says these calls have no caller outside tests, or
that the daemon is scheduled for U4, is invalidated. The catalog's `test-only`
label stays under the catalog's definition of `default-production` until the
ModelExecution records are reclassified together.
