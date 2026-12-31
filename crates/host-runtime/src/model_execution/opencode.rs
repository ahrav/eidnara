//!
//! Each run uses a private per-run `OPENCODE_DB`, inline zero-tool-agent config, disabled project config, the ModelExecution-child guard, and a stdin prompt; it never accesses the user's database.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::sync::Arc;

use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use super::aws_refresh::{self, AwsDispatch};
use super::backend::{
    self, BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal,
    ContextCapabilities, ErrorClass, EventSink, FinishReason, Harness, LlmExecutionBackend,
    OPENCODE_CONTEXT_CAPABILITIES, OPENCODE_PROVIDER_ERROR_MESSAGE,
};
use super::config::MAX_OPENCODE_CONFIG_BYTES;
use super::subprocess::group_registry::StateRoot;
use super::subprocess::{
    self, EnvSnapshot, PrivateDir, StdoutFilter, SubprocessLimits, SubprocessSpec, commit_terminal,
};
use super::usage::TokenUsage;
use crate::harness_closure::ValidatedHarnessClosure;

/// `EIDNARA_MODEL_EXECUTION_CHILD_ENV` makes a ModelExecution child exit plugin initialization before migration, database access, hooks, timers, or RPC startup.
/// `packages/plugin/src/index.ts`.
pub const EIDNARA_MODEL_EXECUTION_CHILD_ENV: &str = "EIDNARA_MODEL_EXECUTION_CHILD";

/// `OPENCODE_MODEL_EXECUTION_AGENT` names the inline-config agent selected by `--agent`.
pub const OPENCODE_MODEL_EXECUTION_AGENT: &str = "model_execution";

#[derive(Clone, Debug)]
pub struct OpenCodeRuntime {
    pub closure: Arc<ValidatedHarnessClosure>,
    pub executable_node: String,
}

pub struct OpenCodeBackend {
    runtime: OpenCodeRuntime,
    limits: SubprocessLimits,
    env: EnvSnapshot,
    state_root: StateRoot,
    /// The base URL each named provider's requests go to, written into the inline config as that provider's `options.baseURL`; production backends name none, so every provider dials its own endpoint.
    provider_base_urls: BTreeMap<String, String>,
    aws: Option<AwsDispatch>,
}

impl OpenCodeBackend {
    pub fn new(runtime: OpenCodeRuntime, env: EnvSnapshot, state_root: StateRoot) -> Self {
        Self::with_limits(runtime, env, state_root, SubprocessLimits::default())
    }

    pub fn with_limits(
        runtime: OpenCodeRuntime,
        env: EnvSnapshot,
        state_root: StateRoot,
        limits: SubprocessLimits,
    ) -> Self {
        Self {
            runtime,
            limits,
            env,
            state_root,
            provider_base_urls: BTreeMap::new(),
            aws: None,
        }
    }

    /// Answers Bedrock runs from the selected AWS profile source, when there is one.
    #[must_use]
    pub fn with_aws_source(mut self, aws: Option<AwsDispatch>) -> Self {
        self.aws = aws;
        self
    }

    /// Sends `provider`'s requests to `base_url`, the way a scenario points a pinned OpenCode at a scripted provider peer through its own configuration. Compiled only for tests.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_provider_base_url(mut self, provider: &str, base_url: &str) -> Self {
        self.provider_base_urls
            .insert(provider.to_owned(), base_url.to_owned());
        self
    }
}

impl LlmExecutionBackend for OpenCodeBackend {
    fn execute(
        &self,
        request: BackendRequest,
        events: EventSink,
        cancel: CancellationToken,
    ) -> BackendFuture {
        // A harness mismatch must fail rather than run under OpenCode with OpenCode-specific provider aliases and credentials.
        if request.harness != Harness::OpenCode {
            let terminal = backend::harness_mismatch(Harness::OpenCode, request.harness);
            return Box::pin(async move { terminal });
        }
        if events.emit(BackendEvent::HarnessDispatch {
            harness: Harness::OpenCode,
        }) == backend::SinkStatus::Closed
        {
            let terminal = backend::dispatch_closed(Harness::OpenCode);
            return Box::pin(async move { terminal });
        }
        let launch = Launch {
            runtime: self.runtime.clone(),
            limits: self.limits.clone(),
            env: self.env.clone(),
            aws: self.aws.clone(),
            state_root: self.state_root.clone(),
            config_content: inline_config(
                &request,
                self.provider_base_urls
                    .get(&request.provider)
                    .map(String::as_str),
            ),
        };
        Box::pin(run_opencode(launch, request, events, cancel))
    }

    fn context_capabilities(&self, harness: Harness) -> ContextCapabilities {
        match harness {
            Harness::OpenCode => OPENCODE_CONTEXT_CAPABILITIES,
            Harness::Pi => ContextCapabilities::NONE,
        }
    }

    /// The probe re-verifies the whole closure and resolves the executable exactly as `run_opencode` does before launch, so a rejected send and a failed run report the same subreason.
    fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
        if harness != Harness::OpenCode {
            return None;
        }
        self.runtime
            .closure
            .revalidate_resolving(&[self.runtime.executable_node.as_str()])
            .is_err()
            .then_some("closure_incomplete")
    }

    fn standing_reason(&self, harness: Harness) -> Option<&'static str> {
        if harness == Harness::OpenCode && self.runtime.closure.stands() {
            return None;
        }
        self.unavailable_reason(harness)
    }
}

/// OpenCode's config schema requires `limit.context` beside `limit.output` on a model entry and
/// rejects the whole inline config without it, so the output cap alone could never be applied.
/// The child runs one zero-tool prompt the daemon has already bounded to the model's window; a
/// large declared context only keeps the child's own compaction out of that single run, while
/// the provider still enforces the model's real limit.
const OPENCODE_INLINE_CONTEXT_LIMIT: u64 = 1_000_000;

fn inline_config(request: &BackendRequest, base_url: Option<&str>) -> String {
    let mut agent = serde_json::json!({
        "mode": "primary",
        // zero-tool contract.
        "tools": { "*": false },
    });
    if let Some(system) = &request.system {
        // The agent prompt is the caller's text; a directive that opens it is addressed to the adapter and is left out. OpenCode appends its environment block, which names the working directory and the date, after the agent prompt, so the directive's promise holds on the Pi adapter.
        let system = super::backend::plain_system(system).1;
        agent["prompt"] = serde_json::Value::String(system.to_owned());
    }
    let mut provider = serde_json::json!({
        "models": {
            &request.model: {
                "limit": {
                    "context": OPENCODE_INLINE_CONTEXT_LIMIT,
                    "output": request.max_output_tokens,
                },
            },
        },
    });
    if let Some(base_url) = base_url {
        provider["options"] = serde_json::json!({ "baseURL": base_url });
    }
    let config = serde_json::json!({
        "agent": { OPENCODE_MODEL_EXECUTION_AGENT: agent },
        // The single run must never compact or prune its own prompt; the transcript parser
        // accepts only the zero-tool step, text, and finish events.
        "compaction": { "auto": false, "prune": false },
        "provider": { &request.provider: provider },
    });
    let serialized = serde_json::to_string(&config).expect("inline config serializes");
    // Neutralize OpenCode's `{env:..}`/`{file:..}` config substitution tokens in caller text.
    // `\u007b` decodes back to a literal `{`; structural `{` from serde is followed by `"` or `}`, never by these tokens.
    serialized
        .replace("{env:", "\\u007benv:")
        .replace("{file:", "\\u007bfile:")
}

/// What one OpenCode run launches with: the backend's runtime, limits, envelope, and state root, and the inline config built for its request.
struct Launch {
    runtime: OpenCodeRuntime,
    limits: SubprocessLimits,
    env: EnvSnapshot,
    aws: Option<AwsDispatch>,
    state_root: StateRoot,
    config_content: String,
}

async fn run_opencode(
    launch: Launch,
    request: BackendRequest,
    events: EventSink,
    cancel: CancellationToken,
) -> BackendTerminal {
    let Launch {
        runtime,
        mut limits,
        env,
        aws,
        state_root,
        config_content,
    } = launch;
    // This timeout is added to a clock ahead of `subprocess::run`, which refuses it past the same cap.
    if limits.run_timeout > crate::config::MAX_CONFIG_DURATION {
        let refused = std::io::ErrorKind::InvalidInput.into();
        return subprocess::spawn_failure(Harness::OpenCode, &refused);
    }
    // One deadline, anchored after the backend permit, covers credential acquisition,
    // setup, and execution.
    let setup_deadline = tokio::time::Instant::now() + limits.run_timeout;
    // Reject configurations over `MAX_OPENCODE_CONFIG_BYTES` before spawning because Linux limits one environment string to `MAX_ARG_STRLEN` (~128 KiB), and exceeding that limit makes `exec(2)` fail with `E2BIG`.
    if config_content.len() > MAX_OPENCODE_CONFIG_BYTES {
        return BackendTerminal::Failed(BackendError {
            class: ErrorClass::Permanent,
            message: format!(
                "opencode inline config is {} bytes, over the {} byte environment-string ceiling (system prompt too large)",
                config_content.len(),
                MAX_OPENCODE_CONFIG_BYTES
            ),
            retry_after_secs: None,
            provider_code: None,
        });
    }
    // Setup races cancellation and `setup_deadline` so stalled closure-store or directory I/O cannot block cancellation before spawning a child.
    // Closure resolution precedes the private directory so an unavailable harness creates no on-disk state.
    // Resolution opens and stats the node, so it runs on the blocking pool rather than on a runtime worker.
    let closure = Arc::clone(&runtime.closure);
    let executable = runtime.executable_node.clone();
    // The whole closure is verified again right ahead of the launch, and the executable resolved from that same pass;
    // see `ValidatedHarnessClosure::revalidate_resolving`.
    let mut resolve = std::pin::pin!(subprocess::off_runtime(move || {
        let (_, mut nodes) = closure.revalidate_resolving(&[executable.as_str()]).ok()?;
        nodes.pop()
    }));
    // An abandoned resolution only reads the closure store, so it leaves no residue.
    let executable_node = match subprocess::race_setup(&cancel, setup_deadline, &mut resolve).await
    {
        Ok(Ok(Some(node))) => node,
        Ok(Ok(None)) => {
            return subprocess::harness_unavailable_failure(
                Harness::OpenCode,
                "closure_incomplete",
            );
        }
        Ok(Err(err)) => return subprocess::spawn_failure(Harness::OpenCode, &err),
        Err(abort) => return subprocess::setup_aborted_terminal(Harness::OpenCode, abort),
    };
    // The source is acquired after every local refusal, so a request the host would refuse
    // starts no refresh.
    let credentials = aws_refresh::child_credentials(
        &env,
        aws.as_ref(),
        Harness::OpenCode,
        &request.provider,
        setup_deadline,
        &cancel,
    );
    let (mut child_env, lease) = match credentials.await {
        Ok(credentials) => credentials,
        Err(terminal) => return terminal,
    };
    let mut create = std::pin::pin!(PrivateDir::create_with_own_work_dir_async(
        state_root.clone(),
        "model_execution-opencode"
    ));
    let made = match subprocess::race_setup(&cancel, setup_deadline, &mut create).await {
        Ok(Ok(made)) => made,
        Ok(Err(err)) => return subprocess::spawn_failure(Harness::OpenCode, &err),
        Err(abort) => {
            // The in-flight creation gets a grace period to return its directory for cleanup.
            // A creation still pending after the grace is reported as unproven cleanup; its `Drop` removes the directory best-effort.
            let cleanup = match tokio::time::timeout(limits.termination_grace, &mut create).await {
                Ok(Ok(made)) => subprocess::bounded_cleanup(made.0, limits.termination_grace).await,
                Ok(Err(_)) => Ok(()),
                Err(_) => Err(subprocess::cleanup_unproven()),
            };
            return subprocess::merge_cleanup(
                subprocess::setup_aborted_terminal(Harness::OpenCode, abort),
                cleanup,
            );
        }
    };
    let (dir, working_dir, held) = made;
    // The subprocess receives only the budget remaining after setup, so setup plus execution stay within one `run_timeout`.
    let remaining = setup_deadline.saturating_duration_since(tokio::time::Instant::now());
    if remaining.is_zero() {
        return subprocess::merge_cleanup(
            subprocess::budget_exhausted_failure(Harness::OpenCode),
            subprocess::bounded_cleanup(dir, limits.termination_grace).await,
        );
    }
    limits.run_timeout = remaining;

    let args = vec![
        OsString::from("run"),
        OsString::from("--model"),
        // `OpenCodeBackend` passes the canonical `provider/model` to OpenCode unchanged and performs no alias mapping.
        OsString::from(format!("{}/{}", request.provider, request.model)),
        OsString::from("--agent"),
        OsString::from(OPENCODE_MODEL_EXECUTION_AGENT),
        OsString::from("--format"),
        OsString::from("json"),
        // A preset title keeps OpenCode from spending a model call on one.
        OsString::from("--title"),
        OsString::from(OPENCODE_MODEL_EXECUTION_AGENT),
    ];

    child_env.push((
        OsString::from("OPENCODE_DB"),
        dir.path().join("opencode.db").into_os_string(),
    ));
    child_env.push((
        OsString::from("OPENCODE_CONFIG_CONTENT"),
        OsString::from(config_content),
    ));
    // The flag ends OpenCode's own reading of a project's configuration, `.opencode/` directories and local rule files. A second loader of 1.19.6 passes it over: it imports the plugins that `opencode.json` or `.opencode/` name in the working directory, where no other run has left anything, and in the directories above it.
    child_env.push((
        OsString::from("OPENCODE_DISABLE_PROJECT_CONFIG"),
        OsString::from("1"),
    ));
    // OpenCode releases before 1.19.1 can publish the session of a run, and with it the whole
    // prompt, where a config says `share: "auto"`.
    child_env.push((
        OsString::from("OPENCODE_DISABLE_SHARE"),
        OsString::from("1"),
    ));
    // Under the fresh `HOME` of a run OpenCode fetches its list of models and asks the npm registry
    // for a package of the empty configuration directory. The first setting ends the fetch, the
    // second the question to the registry while npm can load its configuration. OpenCode then has
    // the list compiled into it. A model that this list lacks runs by its entry in `inline_config`,
    // under the provider's own client library. The addresses that `instructions` in a machine-wide
    // `/etc/opencode` name are still fetched.
    child_env.push((
        OsString::from("OPENCODE_DISABLE_MODELS_FETCH"),
        OsString::from("1"),
    ));
    child_env.push((OsString::from("npm_config_offline"), OsString::from("true")));
    child_env.push((
        OsString::from(EIDNARA_MODEL_EXECUTION_CHILD_ENV),
        OsString::from("1"),
    ));
    child_env.push((OsString::from("HOME"), dir.path().as_os_str().to_owned()));
    // The Google client of OpenCode 1.19.6 reads its key under another name than the row's.
    let google_key = child_env.iter().find(|(name, _)| name == "GEMINI_API_KEY");
    if let Some((_, key)) = google_key.cloned() {
        child_env.push((OsString::from("GOOGLE_GENERATIVE_AI_API_KEY"), key));
    }

    let spec = SubprocessSpec {
        executable: executable_node.path().to_path_buf(),
        args,
        env: child_env,
        // OpenCode names its working directory in the system text, ahead of the cache point, so a run that no other one overlaps starts in the state root's one working directory.
        working_dir,
        stdin: Zeroizing::new(request.prompt.clone().into_bytes()),
        // The closure directory descriptor is absent because no argument references it.
        // The harness receives a rename-immune handle for writing into the validated closure tree.
        inherit_fds: vec![executable_node.inherited_fd()],
        state_root,
        // The shared working directory outlives the run, so a crashing child writes no core file with the run's text there.
        rlimits: vec![(rustix::process::Resource::Core, 0)],
    };

    if let Err(terminal) =
        aws_refresh::recheck_before_spawn(lease.as_ref(), Harness::OpenCode, setup_deadline)
    {
        return subprocess::merge_cleanup(
            terminal,
            subprocess::bounded_cleanup(dir, limits.termination_grace).await,
        );
    }
    // The lock on the shared directory stays with this process wherever the child is not proven gone: behind an end that is not confirmed, behind a spawn error of that kind, and where this future is dropped or panics from here on. Nothing empties the directory under what survives the run, and every later OpenCode run of this process starts in its private directory.
    let mut held = std::mem::ManuallyDrop::new(held);
    // The OpenCode CLI closes its streams and exits when the run finishes, so EOF and the drain grace bound the tail without a terminal probe.
    let result = match subprocess::run_with_child_release(
        spec,
        &limits,
        &cancel,
        StdoutFilter::default(),
        events.child_release(),
    )
    .await
    {
        Ok(result) => result,
        Err(err) => {
            if !subprocess::spawn_error_residue(&err).0 {
                drop(held.take());
            }
            return subprocess::merge_cleanup(
                subprocess::spawn_failure(Harness::OpenCode, &err),
                subprocess::bounded_cleanup(dir, limits.termination_grace).await,
            );
        }
    };
    let gone = result.end != subprocess::SubprocessEnd::TeardownUnconfirmed;
    let held = if gone { held.take() } else { None };

    // `finalize` trusts a transcript only after a clean end and maps every abnormal end to one canonical failure regardless of printed output.
    let parsed = subprocess::parse_clean_transcript(&result, &events, |stdout| {
        parse_opencode_transcript(stdout, false)
    });
    let failure = failure_before_exit_1(&result);
    if let Some((_, Some(usage))) = &failure {
        events.emit(BackendEvent::ReportedUsage(*usage));
    }
    let run_dir = dir.path().to_path_buf();
    let cleanup = subprocess::bounded_cleanup(dir, limits.termination_grace).await;
    let cleanup = cleanup.and(subprocess::leave_work_dir(held, run_dir, &limits).await);
    match failure {
        Some((error, _)) => subprocess::settle(
            Harness::OpenCode,
            &result,
            BackendTerminal::Failed(error),
            cleanup,
        ),
        None => subprocess::finalize(Harness::OpenCode, &result, parsed, &limits, cleanup),
    }
}

/// OpenCode writes the session error to stdout before exiting with 1. The whole transcript must
/// parse and end in an error. No answer text is admitted; a recognized filter stop can still have
/// a complete tally on its deciding step.
fn failure_before_exit_1(
    result: &subprocess::SubprocessResult,
) -> Option<(BackendError, Option<TokenUsage>)> {
    if result.end != subprocess::SubprocessEnd::Exited(1) || !result.prompt_delivered {
        return None;
    }
    let (events, BackendTerminal::Failed(mut error)) =
        parse_opencode_transcript(&result.stdout, true).ok()?
    else {
        return None;
    };
    let usage = events.into_iter().find_map(|event| match event {
        BackendEvent::ReportedUsage(usage) => Some(usage),
        _ => None,
    });
    error.message.push_str(backend::BEFORE_EXIT_1);
    Some((error, usage))
}

/// The parser accepts only `step_start`, `text`, `step_finish`, and `error`; it rejects `tool_use` because a tool invocation violates the zero-tool contract.
/// The parser reports structural rejection details without quoting the input line.
/// `before_exit_1` is for the output of a run that exited with 1, where each `error` has to be one of OpenCode's named errors and can stand twice.
fn parse_opencode_transcript(
    stdout: &[u8],
    before_exit_1: bool,
) -> Result<(Vec<BackendEvent>, BackendTerminal), String> {
    let mut events = Vec::new();
    let mut terminal: Option<BackendTerminal> = None;
    // An accepted step can have no report. A repeated filter stop cannot replace that first result.
    let mut step_report = None;
    let mut was_reached = false;
    for (index, line) in stdout.split(|byte| *byte == b'\n').enumerate() {
        if line.is_empty() {
            continue;
        }
        let line_no = index + 1;
        let Ok(text) = std::str::from_utf8(line) else {
            return Err(format!("non-utf8 output at line {line_no}"));
        };
        // The parser bounds the scan before constructing the DOM because an unbounded node graph would escape the charged capture budget.
        if !subprocess::json_nodes_within_bound(text) {
            return Err(format!("json structure too large at line {line_no}"));
        }
        let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
            return Err(format!("malformed json at line {line_no}"));
        };
        let Some(event_type) = value.get("type").and_then(serde_json::Value::as_str) else {
            return Err(format!("missing event type at line {line_no}"));
        };
        match event_type {
            // A step opened after the terminal means the run continued past the answer it published; the earlier text cannot be trusted as the complete result.
            "step_start" => {
                if terminal.is_some() {
                    return Err(format!(
                        "step_start event after the terminal at line {line_no}"
                    ));
                }
                was_reached = true;
            }
            // A tool invocation violates the zero-tool contract, so the transform must not publish its text.
            "tool_use" => {
                return Err(format!(
                    "tool_use event in a tool-less run at line {line_no}"
                ));
            }
            "text" => {
                // The transcript rejects content after a terminal because completed or failed runs cannot grow their answer.
                if terminal.is_some() {
                    return Err(format!("text event after the terminal at line {line_no}"));
                }
                let Some(text) = value
                    .get("part")
                    .and_then(|part| part.get("text"))
                    .and_then(serde_json::Value::as_str)
                else {
                    return Err(format!("text event without part.text at line {line_no}"));
                };
                events.push(BackendEvent::AssistantText {
                    text: text.to_owned(),
                    finish_reason: None,
                });
            }
            "step_finish" => {
                let part = value.get("part");
                let reason = part
                    .and_then(|part| part.get("reason"))
                    .and_then(serde_json::Value::as_str);
                let read_report = || {
                    part.and_then(|part| part.get("tokens"))
                        .and_then(TokenUsage::from_opencode)
                };
                let finish_reason = match reason {
                    // A tool-calling step is tool activity, equivalent to the `tool_use` event rejected above; accepting it would also publish the pre-tool text beside the final answer.
                    Some("tool-calls") => {
                        return Err(format!(
                            "tool-calls finish in a tool-less run at line {line_no}"
                        ));
                    }
                    // A finish without a reason is structurally malformed; skipping it would keep that step's text for a later success to publish.
                    None => {
                        return Err(format!("step_finish without part.reason at line {line_no}"));
                    }
                    Some("stop") => FinishReason::Completed,
                    // OpenCode's AI-SDK finish reason is `length`.
                    Some("length") => FinishReason::Length,
                    Some("content-filter") => {
                        if terminal.as_ref() != Some(&content_filter_stop()) {
                            commit_terminal(&mut terminal, content_filter_stop(), line_no)?;
                        }
                        if step_report.is_none() {
                            step_report = Some(read_report());
                        }
                        continue;
                    }
                    Some(_) => {
                        return Err(format!("unknown finish reason at line {line_no}"));
                    }
                };
                commit_terminal(
                    &mut terminal,
                    BackendTerminal::Completed { finish_reason },
                    line_no,
                )?;
                step_report = Some(read_report());
            }
            "error" => {
                let failure = error_terminal(&value);
                // OpenCode writes an error of its own behind the step. A connection that was lost there is the cause.
                if terminal.as_ref() == Some(&content_filter_stop())
                    && (failure == content_filter_stop() || is_connection_lost(&failure))
                {
                    was_reached = true;
                    terminal = Some(failure);
                    continue;
                }
                if before_exit_1 {
                    if !is_named_error(&value) {
                        return Err(format!("error event of an unknown shape at line {line_no}"));
                    }
                    // OpenCode can write one failure twice: as the session's error, and again when the prompt call fails with it, then as it was or without what the provider said. A second line that says something else contradicts the first.
                    if matches!(terminal, Some(BackendTerminal::Failed(_)))
                        && (terminal.as_ref() == Some(&failure) || is_bare_unknown_error(&value))
                    {
                        continue;
                    }
                }
                commit_terminal(&mut terminal, failure, line_no)?;
            }
            _ => return Err(format!("unknown event type at line {line_no}")),
        }
    }
    let Some(mut terminal) = terminal else {
        return Err("output ended without a terminal event".to_owned());
    };
    // OpenCode writes a step's start once the provider's answer begins, so a model that began a step or wrote text was reached, and so was a provider whose filter stopped the answer. The connection was lost behind that.
    if (was_reached || !events.is_empty())
        && let BackendTerminal::Failed(error) = &mut terminal
        && backend::is_provider_unreached(&error.message)
    {
        error.message = subprocess::connection_lost(Harness::OpenCode, "");
    }
    // A filter stop admits no answer. If a different failure won, it cannot take that step's tally.
    if terminal == content_filter_stop() {
        events.clear();
    } else if !matches!(&terminal, BackendTerminal::Completed { .. }) {
        step_report = None;
    }
    // The tally goes first so a failed replay append cannot hide it.
    if let Some(usage) = step_report.flatten() {
        events.insert(0, BackendEvent::ReportedUsage(usage));
    }
    Ok((events, terminal))
}

/// The end of a run whose answer the provider's content filter ended.
fn content_filter_stop() -> BackendTerminal {
    BackendTerminal::Failed(BackendError {
        class: ErrorClass::Permanent,
        message: backend::OPENCODE_CONTENT_FILTER_MESSAGE.to_owned(),
        retry_after_secs: None,
        provider_code: None,
    })
}

fn is_connection_lost(terminal: &BackendTerminal) -> bool {
    matches!(terminal, BackendTerminal::Failed(error)
        if backend::is_provider_unreached(&error.message)
            || error.message == subprocess::connection_lost(Harness::OpenCode, ""))
}

/// Whether a 403 denies one model or inference profile and not the credential, as Bedrock's `AccessDeniedException` does. Bedrock names the exception in a response header; the message has it only where the body does.
fn denies_model_access(data: Option<&serde_json::Value>, message: &str) -> bool {
    let error_types = data
        .and_then(|data| data.get("responseHeaders"))
        .and_then(serde_json::Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(name, _)| name.eq_ignore_ascii_case("x-amzn-errortype"))
        .filter_map(|(_, value)| value.as_str());
    error_types
        .chain([message])
        .any(|text| text.to_ascii_lowercase().contains("accessdeniedexception"))
}

const OPENCODE_OWN_FAULT_MESSAGE: &str = "opencode reported a fault of its own without a reason; it can end so for a model name that it does not know";

/// Whether an `error` event holds an error in the shape that OpenCode gives each: a name and an object of data.
fn is_named_error(event: &serde_json::Value) -> bool {
    let name = event
        .pointer("/error/name")
        .and_then(serde_json::Value::as_str);
    name.is_some_and(|name| !name.is_empty())
        && event
            .pointer("/error/data")
            .is_some_and(serde_json::Value::is_object)
}

/// Whether an `error` event is OpenCode's wrapper for any failure, without a status of the provider's.
fn is_bare_unknown_error(event: &serde_json::Value) -> bool {
    event
        .pointer("/error/name")
        .and_then(serde_json::Value::as_str)
        == Some("UnknownError")
        && event.pointer("/error/data/statusCode").is_none()
}

/// The `type` of an error event that the provider sent inside the stream of its answer. OpenCode has no status for it and gives the event's JSON as the text of an `UnknownError`. A fault of its own and an error of its runtime have a sentence there, and an event without a `type`, as Bedrock's, is not told from them. An event whose `type` names a lost connection has none here: it keeps the message for one and `UnknownError` as its code.
fn stream_error_type(text: &str) -> Option<String> {
    if !subprocess::json_nodes_within_bound(text) {
        return None;
    }
    let event: serde_json::Value = serde_json::from_str(text).ok()?;
    subprocess::sanitized_provider_code(event.get("type")?.as_str()?)
        .filter(|event_type| !subprocess::names_lost_connection(event_type))
}

/// The diagnostic code is the provider's error name, or the `type` of an error event.
fn error_terminal(value: &serde_json::Value) -> BackendTerminal {
    let error = value.get("error");
    let name = error
        .and_then(|error| error.get("name"))
        .and_then(serde_json::Value::as_str);
    // OpenCode's name for it. Its text is not read for a class.
    if name == Some("ContentFilterError") {
        return content_filter_stop();
    }
    let data = error.and_then(|error| error.get("data"));
    let message = data
        .and_then(|data| data.get("message"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("opencode reported an unclassified provider error");
    let status_code = data
        .and_then(|data| data.get("statusCode"))
        .and_then(serde_json::Value::as_u64);
    let retryable = data
        .and_then(|data| data.get("isRetryable"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let class = match status_code {
        Some(403) if denies_model_access(data, message) => ErrorClass::Permanent,
        Some(401 | 403) => ErrorClass::AuthRequired,
        Some(429) => ErrorClass::Transient,
        Some(code) if code >= 500 => ErrorClass::Transient,
        // OpenCode knows more wordings of an overflow than `classify_failure_text`, and gives each this name.
        _ if name == Some("ContextOverflowError") => ErrorClass::ContextOverflow,
        _ => {
            let class = subprocess::classify_failure_text(message);
            if class == ErrorClass::Permanent && retryable {
                ErrorClass::Transient
            } else {
                class
            }
        }
    };
    let retry_after_secs = data
        .and_then(|data| data.get("retryAfter"))
        .and_then(serde_json::Value::as_u64)
        .or_else(|| subprocess::retry_after_secs_in_text(message))
        .map(|secs| secs.min(subprocess::MAX_RETRY_AFTER_SECS));
    let event_type = match status_code {
        None if name == Some("UnknownError") => stream_error_type(message),
        _ => None,
    };
    BackendTerminal::Failed(BackendError {
        class,
        // The provider text affects classification but is excluded from `BackendError::message`, apart from an event's `type`.
        message: match status_code {
            Some(code) => format!("{OPENCODE_PROVIDER_ERROR_MESSAGE} (status {code})"),
            None if let Some(event_type) = &event_type => {
                format!("{}{event_type})", backend::OPENCODE_STREAM_ERROR_OPENING)
            }
            None if subprocess::names_lost_connection(message) => {
                subprocess::connection_lost(Harness::OpenCode, message)
            }
            // OpenCode's name for a fault of its own, whose text is "Unexpected server error". It gives no reason, so this message, which the daemon logs, tells what is known.
            None if name == Some("UnknownError") => OPENCODE_OWN_FAULT_MESSAGE.to_owned(),
            None => OPENCODE_PROVIDER_ERROR_MESSAGE.to_owned(),
        },
        retry_after_secs,
        provider_code: event_type.or_else(|| name.and_then(subprocess::sanitized_provider_code)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_written_usage_enters_replay_ahead_of_the_selected_text() {
        for written in [0, 5] {
            let step = serde_json::json!({
                "type": "step_finish", "part": { "reason": "stop", "tokens": {
                    "input": 12, "output": written, "reasoning": 2,
                    "cache": { "read": 4, "write": 0 }
                }}
            });
            let transcript = format!("{}\n{step}", r#"{"type":"text","part":{"text":"answer"}}"#,);
            let (events, terminal) =
                parse_opencode_transcript(transcript.as_bytes(), false).unwrap();
            assert_eq!(
                terminal,
                BackendTerminal::Completed {
                    finish_reason: FinishReason::Completed
                }
            );
            let text = BackendEvent::AssistantText {
                text: "answer".to_owned(),
                finish_reason: None,
            };
            if written == 0 {
                assert_eq!(events, [text]);
            } else {
                let tally = TokenUsage::from_wire(&serde_json::json!({
                    "input": 12, "output": 7, "cache_read": 4, "cache_write": 0
                }))
                .unwrap();
                assert_eq!(events, [BackendEvent::ReportedUsage(tally), text]);
            }
        }
    }

    #[test]
    fn inline_config_neutralizes_opencode_substitution_tokens() {
        let request = BackendRequest {
            prompt: String::new(),
            system: Some("leak {env:HOME} and {file:/etc/passwd}".into()),
            provider: "{env:P}".into(),
            model: "{file:/x}".into(),
            max_output_tokens: 1,
            harness: Harness::OpenCode,
            session: String::new(),
            run_id: String::new(),
        };
        let raw = inline_config(&request, None);
        assert!(!raw.contains("{env:") && !raw.contains("{file:"), "{raw}");
        // The escape is JSON-transparent: decoding restores the caller text verbatim.
        let decoded: serde_json::Value = serde_json::from_str(&raw).expect("valid json");
        assert_eq!(
            decoded["agent"][OPENCODE_MODEL_EXECUTION_AGENT]["prompt"],
            "leak {env:HOME} and {file:/etc/passwd}"
        );
        assert!(decoded["provider"]["{env:P}"]["models"]["{file:/x}"].is_object());
        // OpenCode refuses a model entry whose `limit` lacks `context`; both bounds are present.
        let limit = &decoded["provider"]["{env:P}"]["models"]["{file:/x}"]["limit"];
        assert_eq!(limit["output"], 1);
        assert_eq!(limit["context"], OPENCODE_INLINE_CONTEXT_LIMIT);
        assert_eq!(decoded["compaction"]["auto"], false);
        // Production names no base URL, so the provider dials its own endpoint.
        assert!(decoded["provider"]["{env:P}"].get("options").is_none());
    }

    /// A directive that opens the system text is addressed to the adapter: the agent prompt is the caller's text after it. OpenCode appends its own environment block after the agent prompt, which this adapter has no setting for.
    #[test]
    fn inline_config_leaves_a_plain_system_directive_out_of_the_agent_prompt() {
        let request = BackendRequest {
            prompt: String::new(),
            system: Some(format!(
                "{}Judge the statement.",
                super::super::backend::PLAIN_SYSTEM_DIRECTIVE
            )),
            provider: "prov".into(),
            model: "model".into(),
            max_output_tokens: 1,
            harness: Harness::OpenCode,
            session: String::new(),
            run_id: String::new(),
        };
        let decoded: serde_json::Value =
            serde_json::from_str(&inline_config(&request, None)).expect("valid json");
        assert_eq!(
            decoded["agent"][OPENCODE_MODEL_EXECUTION_AGENT]["prompt"],
            "Judge the statement."
        );
    }

    #[test]
    fn a_provider_base_url_reaches_only_that_providers_options() {
        let request = BackendRequest {
            prompt: String::new(),
            system: None,
            provider: "amazon-bedrock".into(),
            model: "us.anthropic.claude-sonnet-4-5-20250929-v1:0".into(),
            max_output_tokens: 64,
            harness: Harness::OpenCode,
            session: String::new(),
            run_id: String::new(),
        };
        let decoded: serde_json::Value =
            serde_json::from_str(&inline_config(&request, Some("http://127.0.0.1:9")))
                .expect("valid json");
        let provider = &decoded["provider"]["amazon-bedrock"];
        assert_eq!(
            provider["options"],
            serde_json::json!({"baseURL": "http://127.0.0.1:9"})
        );
        assert_eq!(
            provider["models"]["us.anthropic.claude-sonnet-4-5-20250929-v1:0"]["limit"]["output"],
            64
        );
        assert_eq!(
            decoded["provider"].as_object().map(|map| map.len()),
            Some(1)
        );
    }

    #[test]
    fn provider_errors_are_provider_reported() {
        for (data, reported) in [
            (
                serde_json::json!({"message": "Output blocked by content filtering policy", "statusCode": 400}),
                true,
            ),
            // Without a status the text classification alone cannot separate a refusal from an unknown model.
            (
                serde_json::json!({"message": "Output blocked by content filtering policy"}),
                false,
            ),
            (
                serde_json::json!({"message": "model not found: prov/typo", "statusCode": 404}),
                false,
            ),
        ] {
            let terminal =
                error_terminal(&serde_json::json!({"error": {"name": "APIError", "data": data}}));
            let BackendTerminal::Failed(error) = terminal else {
                panic!("expected a failed terminal");
            };
            assert_eq!(error.class, ErrorClass::Permanent);
            assert_eq!(
                crate::model_execution::backend::is_provider_reported_failure(&error.message),
                reported,
                "{}",
                error.message
            );
            assert!(backend::is_provider_answer(&error.message));
        }
    }

    fn failed(data: serde_json::Value) -> BackendError {
        failed_as("APIError", data)
    }

    fn failed_as(name: &str, data: serde_json::Value) -> BackendError {
        let value = serde_json::json!({"error": {"name": name, "data": data}});
        let BackendTerminal::Failed(error) = error_terminal(&value) else {
            panic!("expected a failed terminal");
        };
        error
    }

    /// OpenCode ends such a step with `content-filter`, writes an error of its own beside it, and exits with 1. The run says
    /// that the filter ended it, and hands on nothing of what the model wrote ahead of that.
    #[test]
    fn a_run_that_the_content_filter_ended_says_so_and_hands_on_no_text() {
        let text =
            || serde_json::json!({"type": "text", "part": {"type": "text", "text": "It was"}});
        let step = |reason: &str| {
            serde_json::json!({
                "type": "step_finish",
                "part": {"type": "step-finish", "reason": reason},
            })
        };
        let error = |name: &str, message: &str| {
            serde_json::json!({
                "type": "error",
                "error": {"name": name, "data": {"message": message}},
            })
        };
        // As OpenCode 1.19.6 has it. The text of another version could name what another class of failure is known by.
        let filtered = || {
            let message = "The response was blocked by the provider's content filter";
            error("ContentFilterError", message)
        };
        let named = || error("ContentFilterError", "Blocked. No credential was refused.");
        for lines in [
            vec![text(), step("content-filter"), filtered()],
            vec![text(), filtered(), step("content-filter")],
            vec![text(), step("content-filter"), named(), named()],
            vec![text(), named()],
            vec![text(), step("content-filter")],
            vec![
                text(),
                step("content-filter"),
                filtered(),
                error("UnknownError", "Unexpected server error"),
            ],
        ] {
            let stdout: String = lines.iter().map(|line| format!("{line}\n")).collect();
            let (events, end) = parse_opencode_transcript(stdout.as_bytes(), true).unwrap();
            assert_eq!(
                (events, end),
                (Vec::new(), content_filter_stop()),
                "{lines:?}"
            );
            let told = ended(subprocess::SubprocessEnd::Exited(1), &lines).expect("it is told");
            assert!(backend::is_content_filter(&told.message), "{lines:?}");
            assert!(backend::is_provider_stop(&told.message), "{lines:?}");
            assert!(backend::is_provider_answer(&told.message), "{lines:?}");
        }
        let reported_step = |output| {
            let mut step = step("content-filter");
            step["part"]["tokens"] = serde_json::json!({
                "input": 10, "output": output, "reasoning": 0,
                "cache": {"read": 0, "write": 0}
            });
            step
        };
        let report = TokenUsage::from_wire(&serde_json::json!({
            "input": 10, "output": 10, "cache_read": 0, "cache_write": 0
        }))
        .unwrap();
        for (first, expected) in [(10, vec![BackendEvent::ReportedUsage(report)]), (0, vec![])] {
            let lines = [text(), filtered(), reported_step(first), reported_step(99)];
            let stdout: String = lines.iter().map(|line| format!("{line}\n")).collect();
            assert_eq!(
                parse_opencode_transcript(stdout.as_bytes(), true).unwrap(),
                (expected, content_filter_stop()),
                "a later step must not supply or replace the first step's tally"
            );
        }
        // The model began a step or wrote, or the provider's filter stopped it, ahead of the lost connection. So it was reached whatever the cause says.
        let cause = |cause| error("UnknownError", cause);
        let refused = "connect ECONNREFUSED 127.0.0.1:9";
        for lost in [
            vec![text(), step("content-filter"), cause("read ECONNRESET")],
            vec![text(), step("content-filter"), cause(refused)],
            vec![step("content-filter"), cause(refused)],
            vec![text(), cause(refused)],
            vec![serde_json::json!({"type": "step_start"}), cause(refused)],
            vec![filtered(), cause(refused)],
            vec![filtered(), cause(refused), cause(refused)],
        ] {
            let told = ended(subprocess::SubprocessEnd::Exited(1), &lost).expect("it is told");
            assert!(!backend::is_provider_stop(&told.message), "{told:?}");
            assert_eq!(
                told.message,
                "opencode connection to the provider failed or broke off before it exited with status 1",
                "{lost:?}"
            );
            assert!(!backend::is_provider_unreached(&told.message), "{lost:?}");
        }
        for lines in [
            vec![step("other")],
            vec![step("content-filter"), error("APIError", "no")],
            vec![step("stop"), filtered()],
        ] {
            let told = ended(subprocess::SubprocessEnd::Exited(1), &lines);
            assert!(told.is_none(), "{lines:?}");
        }
    }

    /// Bedrock denies a model the account has no access to with a 403 as well; the credential is good for its other models.
    #[test]
    fn a_403_is_the_credentials_unless_it_denies_the_model() {
        let denial = "AccessDeniedException:http://internal.amazon.com/coral/com.amazon.bedrock/";
        for (data, class) in [
            (
                serde_json::json!({
                    "message": "You don't have access to the model with the specified model ID.",
                    "statusCode": 403,
                    "responseHeaders": {"X-Amzn-ErrorType": denial},
                }),
                ErrorClass::Permanent,
            ),
            (
                serde_json::json!({"message": "AccessDeniedException: no access", "statusCode": 403}),
                ErrorClass::Permanent,
            ),
            (
                serde_json::json!({
                    "message": "The security token included in the request is invalid.",
                    "statusCode": 403,
                    "responseHeaders": {"x-amzn-errortype": "UnrecognizedClientException"},
                }),
                ErrorClass::AuthRequired,
            ),
            (
                serde_json::json!({"message": "Forbidden", "statusCode": 403}),
                ErrorClass::AuthRequired,
            ),
        ] {
            let error = failed(data.clone());
            assert_eq!(error.class, class, "{data}");
            assert_eq!(
                error.message, "opencode provider reported an error (status 403)",
                "the provider's words stay out"
            );
        }
    }

    #[test]
    fn a_connection_that_failed_is_no_answer_of_the_provider() {
        for (data, class) in [
            (
                serde_json::json!({"message": "fetch failed"}),
                ErrorClass::Permanent,
            ),
            // OpenCode's words for ECONNRESET, which it marks as worth a second try.
            (
                serde_json::json!({"message": "Connection reset by server", "isRetryable": true}),
                ErrorClass::Transient,
            ),
        ] {
            let error = failed(data);
            assert_eq!(error.class, class);
            assert_eq!(
                error.message,
                "opencode connection to the provider failed or broke off"
            );
            assert!(!backend::is_provider_answer(&error.message));
            assert!(!backend::is_provider_unavailable(&error.message));
            assert!(!backend::is_provider_unreached(&error.message));
        }
        // Bun's words for a name that it does not find and for a port that nobody listens on.
        let unreached = failed(serde_json::json!({
            "message": "Unable to connect. Is the computer able to access the url?"
        }));
        assert_eq!(unreached.message, "opencode could not reach the provider");
        assert!(backend::is_provider_unreached(&unreached.message));
        assert!(!backend::is_provider_answer(&unreached.message));
    }

    /// Rejects a match that stops at the ending, one that takes any text behind the message, and an ending taken off for every message.
    #[test]
    fn a_run_that_reached_nobody_is_known_behind_its_exit() {
        const FIXED: &str = "opencode could not reach the provider";
        const EXIT: &str = " before it exited with status 1";
        const CLEANUP: &str = "; additionally cleanup failed";
        let told = |message: &str| {
            let line = serde_json::json!({
                "type": "error",
                "error": {"name": "UnknownError", "data": {"message": message}},
            });
            let end = ended(subprocess::SubprocessEnd::Exited(1), &[line]);
            end.expect("the error is told").message
        };
        let unreached = told("Unable to connect. Is the computer able to access the url?");
        assert_eq!(unreached, format!("{FIXED}{EXIT}"));
        let broke_off = told("Connection reset by server");
        assert_eq!(
            broke_off,
            format!("opencode connection to the provider failed or broke off{EXIT}")
        );
        for (message, expected) in [
            (FIXED.to_owned(), true),
            (format!("{FIXED}{CLEANUP}"), true),
            (format!("{unreached}{CLEANUP}"), true),
            (unreached.clone(), true),
            (format!("{FIXED} at the host"), false),
            (format!("{unreached} at the host"), false),
            (broke_off, false),
        ] {
            assert_eq!(
                backend::is_provider_unreached(&message),
                expected,
                "{message}"
            );
        }
    }

    /// The class of a 404 is read from its text, and a gateway in front of the provider can write its own page there.
    #[test]
    fn a_404_with_a_gateways_page_can_pass() {
        let error = failed(serde_json::json!({"message": "502: upstream", "statusCode": 404}));
        assert_eq!(error.class, ErrorClass::Transient);
    }

    #[test]
    fn an_overflow_is_known_by_its_name() {
        for (name, class) in [
            ("ContextOverflowError", ErrorClass::ContextOverflow),
            ("APIError", ErrorClass::Permanent),
        ] {
            let value = serde_json::json!({
                "error": {"name": name, "data": {"message": "request body too large"}}
            });
            let BackendTerminal::Failed(error) = error_terminal(&value) else {
                panic!("expected a failed terminal");
            };
            assert_eq!(error.class, class, "{name}");
        }
    }

    /// The first is what OpenCode 1.19.6 writes for a fault of its own.
    #[test]
    fn a_fault_of_opencode_itself_is_no_answer_of_the_provider() {
        for (name, message, answer) in [
            (
                "UnknownError",
                "Unexpected server error. Check server logs for details.",
                false,
            ),
            ("APIError", "model does not exist", true),
            // The name of Bedrock's exception holds `enotfound`, the operating system's code for a name that does not resolve.
            (
                "APIError",
                "ResourceNotFoundException: made-up model text",
                true,
            ),
        ] {
            let value = serde_json::json!({"error": {"name": name, "data": {"message": message}}});
            let BackendTerminal::Failed(error) = error_terminal(&value) else {
                panic!("expected a failed terminal");
            };
            assert_eq!(error.class, ErrorClass::Permanent, "{name}");
            assert_eq!(
                backend::is_provider_answer(&error.message),
                answer,
                "{message}"
            );
        }
    }

    /// OpenCode 1.19.6 writes an error event of a provider's stream as its JSON text under `UnknownError`, with no status.
    #[test]
    fn an_error_event_of_a_stream_is_the_providers() {
        let long = "x".repeat(65);
        let flood = "0,".repeat(subprocess::MAX_LINE_JSON_NODES);
        for (text, class, code) in [
            (
                r#"{"type":"overloaded_error","message":"Overloaded"}"#,
                ErrorClass::Transient,
                Some("overloaded_error"),
            ),
            (
                r#"{"type":"overloaded_error","message":"Upstream connection reset"}"#,
                ErrorClass::Transient,
                Some("overloaded_error"),
            ),
            (
                r#"{"type":"api_error","message":"Internal server error"}"#,
                ErrorClass::Transient,
                Some("api_error"),
            ),
            (
                r#"{"type":"invalid_request_error","message":"no"}"#,
                ErrorClass::Permanent,
                Some("invalid_request_error"),
            ),
            (
                r#"{"type":"api_error","message":"An unexpected error has occurred internal to the provider"}"#,
                ErrorClass::Transient,
                Some("api_error"),
            ),
            (
                r#"{"type":"response.failed","response":{"error":{"code":"server_error","message":"no"}}}"#,
                ErrorClass::Transient,
                Some("response.failed"),
            ),
            (
                r#"{"type":"authentication_error","message":"no"}"#,
                ErrorClass::AuthRequired,
                Some("authentication_error"),
            ),
            (
                "Unexpected server error. Check server logs for details.",
                ErrorClass::Permanent,
                None,
            ),
            ("Overloaded", ErrorClass::Transient, None),
            (
                r#"{"type":"error","error":{"type":"overloaded_error"}}"#,
                ErrorClass::Transient,
                Some("error"),
            ),
            (
                &format!(r#"{{"type":"overloaded_error","pad":[{flood}0]}}"#),
                ErrorClass::Transient,
                None,
            ),
            (r#"{"type":"overloaded_error""#, ErrorClass::Transient, None),
            (r#"["overloaded_error"]"#, ErrorClass::Transient, None),
            (r#"{"message":"Overloaded"}"#, ErrorClass::Transient, None),
            (r#"{"type":7}"#, ErrorClass::Permanent, None),
            (r#"{"type":""}"#, ErrorClass::Permanent, None),
            (
                r#"{"type":"the user's words"}"#,
                ErrorClass::Permanent,
                None,
            ),
            (
                &format!(r#"{{"type":"{long}"}}"#),
                ErrorClass::Permanent,
                None,
            ),
        ] {
            let error = failed_as("UnknownError", serde_json::json!({"message": text}));
            assert_eq!(error.class, class, "{text}");
            let message = match code {
                Some(code) => format!("opencode provider reported an error inside its answer ({code})"),
                None => "opencode reported a fault of its own without a reason; it can end so for a model name that it does not know".to_owned(),
            };
            assert_eq!(error.message, message, "{text}");
            assert_eq!(
                error.provider_code.as_deref(),
                Some(code.unwrap_or("UnknownError")),
                "{text}"
            );
            assert_eq!(backend::is_provider_answer(&error.message), code.is_some());
            assert!(!backend::is_provider_reported_failure(&error.message));
        }

        let waits = r#"{"type":"rate_limit_error","message":"retry after 45 seconds"}"#;
        let waits = failed_as("UnknownError", serde_json::json!({"message": waits}));
        assert_eq!(waits.retry_after_secs, Some(45));

        // Each of these keeps the message that it had.
        let event = r#"{"type":"overloaded_error","message":"Overloaded"}"#;
        for (name, data, message) in [
            (
                "UnknownError",
                serde_json::json!({"message": event, "statusCode": 529}),
                "opencode provider reported an error (status 529)",
            ),
            (
                "APIError",
                serde_json::json!({"message": event}),
                "opencode provider reported an error",
            ),
            (
                "UnknownError",
                serde_json::json!({"message": r#"{"type":"network_error"}"#}),
                "opencode connection to the provider failed or broke off",
            ),
            (
                "UnknownError",
                serde_json::json!({"message": "Overloaded: upstream connection reset"}),
                "opencode connection to the provider failed or broke off",
            ),
        ] {
            let error = failed_as(name, data);
            assert_eq!(error.message, message);
            assert_eq!(error.provider_code.as_deref(), Some(name));
        }

        // The session's error, and the bare one that OpenCode can write behind it.
        let line = |message: &str| {
            serde_json::json!({
                "type": "error",
                "error": {"name": "UnknownError", "data": {"message": message}},
            })
        };
        let lines = [line(event), line("Unexpected server error")];
        let end = ended(subprocess::SubprocessEnd::Exited(1), &lines).expect("it is told");
        assert_eq!(
            end.message,
            "opencode provider reported an error inside its answer (overloaded_error) before it exited with status 1"
        );
        assert_eq!(end.class, ErrorClass::Transient);
        assert!(backend::is_provider_unavailable(&end.message));
    }

    #[test]
    fn a_providers_answer_is_known_by_its_opening_and_what_goes_on_behind_it() {
        const EXIT: &str = " before it exited with status 1";
        const CLEANUP: &str = "; additionally cleanup failed";
        const EVENT: &str = " inside its answer (overloaded_error)";
        for fixed in [
            "opencode provider reported an error",
            "opencode provider's content filter ended the response",
            "pi assistant stopped with reason \"error\"",
            "pi provider ended the response without an answer",
            "pi provider's content filter ended the response",
        ] {
            let is_opencodes_error = fixed == "opencode provider reported an error";
            for (rest, answer) in [
                (String::new(), true),
                (EXIT.to_owned(), true),
                (CLEANUP.to_owned(), true),
                (format!(" (status 529){EXIT}{CLEANUP}"), true),
                (EVENT.to_owned(), is_opencodes_error),
                (format!("{EVENT}{EXIT}"), is_opencodes_error),
                (format!("{EVENT}{CLEANUP}"), is_opencodes_error),
                (format!("{EVENT}{EXIT}{CLEANUP}"), is_opencodes_error),
                (format!("{EVENT} (status 529)"), false),
                (format!("{EVENT} at the host"), false),
                (" inside its answer".to_owned(), false),
                (" inside its answer (overloaded_error".to_owned(), false),
            ] {
                let message = format!("{fixed}{rest}");
                assert_eq!(backend::is_provider_answer(&message), answer, "{message}");
            }
        }
        assert!(!backend::is_provider_answer(
            "opencode reported a fault of its own without a reason; it can end so for a model name that it does not know"
        ));
    }

    fn ended(end: subprocess::SubprocessEnd, lines: &[serde_json::Value]) -> Option<BackendError> {
        let stdout: String = lines.iter().map(|line| format!("{line}\n")).collect();
        let result = subprocess::SubprocessResult {
            stdout: stdout.into_bytes(),
            stderr: Vec::new(),
            end,
            prompt_delivered: true,
            record_retained: false,
        };
        failure_before_exit_1(&result).map(|(error, _)| error)
    }

    /// The error counts behind exit code 1 alone: every other end keeps its own terminal, whatever the output holds.
    #[test]
    fn only_exit_code_1_lets_the_written_error_speak() {
        use subprocess::SubprocessEnd::*;

        let refusal = serde_json::json!({
            "type": "error",
            "error": {"name": "APIError", "data": {"message": "no", "statusCode": 400}},
        });
        let told = ended(Exited(1), std::slice::from_ref(&refusal)).expect("the error is told");
        assert_eq!(
            told.message,
            "opencode provider reported an error (status 400) before it exited with status 1"
        );
        for (said, unreached) in [("Unable to connect", true), ("Connection reset", false)] {
            let line = serde_json::json!({
                "type": "error",
                "error": {"name": "UnknownError", "data": {"message": said}},
            });
            let ended = ended(Exited(1), &[line]).expect("the error is told");
            assert_eq!(
                backend::is_provider_unreached(&ended.message),
                unreached,
                "{ended:?}"
            );
        }
        assert!(backend::is_provider_answer(&told.message));
        assert!(
            !backend::is_provider_reported_failure(&told.message),
            "a 400 can be the account's or the model name's, so it counts against no chunk"
        );
        for end in [
            Exited(0),
            Exited(3),
            DrainKilled,
            Signaled,
            TimedOut,
            Cancelled,
            StdoutOverflow,
            StderrOverflow,
            CaptureFailed,
            ExitUnknown,
            TeardownUnconfirmed,
        ] {
            assert!(
                ended(end, std::slice::from_ref(&refusal)).is_none(),
                "{end:?}"
            );
        }
    }
}
