//!
//! Pi runs print-mode JSON without a persisted session or tools.
//! Pi stores the system prompt in a private `0600` file.
//! Pi maps canonical provider names to Pi prefixes and accepts an optional thinking level.
//! Pi disables extension discovery with `--no-approve --no-extensions`.
//! Pi loads only daemon-owned provider extensions in descriptor order.
//! Pi loads the bundled ModelExecution payload hook last so it owns the final generation contract.
//! The Eidnara Pi recursion guard suppresses full plugin startup in the child.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::sync::{Arc, Mutex, PoisonError};

use tokio_util::sync::CancellationToken;
use zeroize::Zeroizing;

use super::aws_refresh::{self, AwsDispatch};
use super::backend::{
    self, BackendError, BackendEvent, BackendFuture, BackendRequest, BackendTerminal,
    ContextCapabilities, ErrorClass, EventSink, FinishReason, Harness, LlmExecutionBackend,
    PI_CONTEXT_CAPABILITIES, PI_NO_MODEL_MESSAGE,
};
use super::bedrock::BedrockSettings;
use super::config::MAX_PI_PROVIDER_EXTENSIONS;
use super::protocol;
use super::source_claim::PROFILE_PROVIDER;
use super::subprocess::group_registry::StateRoot;
use super::subprocess::{
    self, EnvSnapshot, PrivateDir, ProbeSignal, StdoutFilter, SubprocessLimits, SubprocessSpec,
};
use super::usage::TokenUsage;
use crate::harness_closure::ValidatedHarnessClosure;

/// The Eidnara Pi recursion guard causes the plugin to return before full extension registration.
/// extension registration).
pub const EIDNARA_PI_SUBAGENT_ENV: &str = "EIDNARA_PI_SUBAGENT";

/// PiBackend passes the requested model and output-token bound to the bundled payload hook.
/// The variables carry a model reference and a bounded number, never requested text.
pub const MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV: &str = "EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS";
/// Set to `1` for a request whose system text opens with `backend::PLAIN_SYSTEM_DIRECTIVE`; the bundled hook then gives the model the system text as the caller wrote it.
pub const MODEL_EXECUTION_PLAIN_SYSTEM_ENV: &str = "EIDNARA_MODEL_EXECUTION_PLAIN_SYSTEM";
/// The `provider/name` the run asks Pi for; the bundled hook ends the run ahead of its first request when Pi took another model.
pub const MODEL_EXECUTION_MODEL_ENV: &str = "EIDNARA_MODEL_EXECUTION_MODEL";

/// The status with which the bundled hook alone ends a run that would use another model than the named one. Pi ends with 1 for its own failures.
pub const PI_ANOTHER_MODEL_STATUS: i32 = 86;

/// Pi materializes the hook per run in an owner-only temporary file and loads it last.
/// explicit extension.
pub const PI_MODEL_EXECUTION_EXTENSION_BYTES: &[u8] =
    include_bytes!("../../assets/pi-model_execution-extension.mjs");

/// Pi materializes the hook in each run's private directory under this name.
pub const PI_MODEL_EXECUTION_EXTENSION_FILE: &str = "pi-model_execution-extension.mjs";

/// Runtime switches every Pi child receives after `HOME`. `NODE_DISABLE_COMPILE_CACHE=1` turns off the Node
/// module compile cache that the closure's `dist/bundle/cli.js` enables, and `JITI_FS_CACHE=false` turns off the
/// transpile cache `jiti` writes for each `--extension`. Both caches live under the system temporary directory,
/// outside the closure digest and the run's cleanup. `WS_NO_BUFFER_UTIL=1` turns off the bundled `ws` lookup of the
/// optional native `bufferutil`, which the closure omits, so `ws` masks frames in JavaScript. `ws` looks up
/// `utf-8-validate` only on a runtime without `buffer.isUtf8`, which the pinned Node 24.24.0 has.
/// `AWS_MAX_ATTEMPTS=1` keeps the AWS client that Pi calls Bedrock with from sending a refused request again, as `PI_CHILD_SETTINGS` keeps Pi. With one attempt the client also no longer corrects a host's wrong clock and signs again; `names_refused_signing_time` knows that refusal.
pub const PI_CHILD_RUNTIME_ENV: [(&str, &str); 4] = [
    ("AWS_MAX_ATTEMPTS", "1"),
    ("JITI_FS_CACHE", "false"),
    ("NODE_DISABLE_COMPILE_CACHE", "1"),
    ("WS_NO_BUFFER_UTIL", "1"),
];

/// Pi's `settings.json` for a run, in the directory that `PI_CODING_AGENT_DIR` names. It turns off Pi's own retry, which sends a refused request up to three more times, unseen by the caller that counts the runs.
const PI_CHILD_SETTINGS: &[u8] = br#"{"retry":{"enabled":false}}"#;

/// The daemon retains a trusted Pi runtime closure.
/// Node names resolve only inside the content-addressed closure.
#[derive(Clone, Debug)]
pub struct PiRuntimeDescriptor {
    pub closure: Arc<ValidatedHarnessClosure>,
    pub interpreter_node: String,
    pub entrypoint_node: String,
    pub provider_extension_nodes: Vec<String>,
}

pub struct PiBackend {
    descriptor: PiRuntimeDescriptor,
    /// Pi receives `--thinking <level>` only when `thinking_level` is set; otherwise Pi resolves the level.
    /// resolution runs.
    thinking_level: Option<String>,
    limits: SubprocessLimits,
    env: EnvSnapshot,
    aws: Option<AwsDispatch>,
    bedrock: BedrockSettings,
    state_root: StateRoot,
    refused_models: RefusedModels,
}

const MAX_REFUSED_MODELS: usize = 64;

/// The models that requests named and Pi does not have, each with the model Pi would have used in its place, both as
/// `provider/id` under the provider of the request. The payload hook refuses that other model ahead of the first
/// request. A later run for a remembered name starts no Pi, since Pi's list of models does not change while the
/// backend lives. Clones share one record, so the daemon can say what was refused.
/// The record keeps at most `MAX_REFUSED_MODELS` names. A new one behind them empties it first: the hook refuses each
/// of the earlier ones once more, and the latest is always held and told.
#[derive(Clone, Debug, Default)]
pub struct RefusedModels(Arc<Mutex<BTreeMap<String, String>>>);

impl RefusedModels {
    /// The model Pi would have used for `named`, when Pi does not have `named`.
    pub fn taken_for(&self, named: &str) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(named)
            .cloned()
    }

    pub fn is_empty(&self) -> bool {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_empty()
    }

    pub fn record(&self, named: &str, taken: &str) {
        let mut refused = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if refused.len() >= MAX_REFUSED_MODELS && !refused.contains_key(named) {
            refused.clear();
        }
        refused.insert(named.to_owned(), taken.to_owned());
    }
}

impl PiBackend {
    pub fn new(descriptor: PiRuntimeDescriptor, env: EnvSnapshot, state_root: StateRoot) -> Self {
        Self::with_limits(
            descriptor,
            env,
            state_root,
            None,
            SubprocessLimits::default(),
        )
    }

    pub fn with_limits(
        descriptor: PiRuntimeDescriptor,
        env: EnvSnapshot,
        state_root: StateRoot,
        thinking_level: Option<String>,
        limits: SubprocessLimits,
    ) -> Self {
        Self {
            descriptor,
            thinking_level,
            limits,
            env,
            aws: None,
            bedrock: BedrockSettings::default(),
            state_root,
            refused_models: RefusedModels::default(),
        }
    }

    /// Has this backend write each refused model to `refused_models`, a record that its caller reads and that outlives it.
    #[must_use]
    pub fn with_refused_models(mut self, refused_models: RefusedModels) -> Self {
        self.refused_models = refused_models;
        self
    }

    /// Answers Bedrock runs from the selected AWS profile source, when there is one.
    #[must_use]
    pub fn with_aws_source(mut self, aws: Option<AwsDispatch>) -> Self {
        self.aws = aws;
        self
    }

    /// Has Bedrock runs reach Bedrock as the user's own Pi does.
    #[must_use]
    pub fn with_bedrock(mut self, bedrock: BedrockSettings) -> Self {
        self.bedrock = bedrock;
        self
    }
}

impl LlmExecutionBackend for PiBackend {
    fn execute(
        &self,
        request: BackendRequest,
        events: EventSink,
        cancel: CancellationToken,
    ) -> BackendFuture {
        // A run bound to another harness must fail, not silently execute
        // PiBackend must not execute a non-Pi request with Pi provider aliases or credentials.
        if request.harness != Harness::Pi {
            let terminal = backend::harness_mismatch(Harness::Pi, request.harness);
            return Box::pin(async move { terminal });
        }
        if events.emit(BackendEvent::HarnessDispatch {
            harness: Harness::Pi,
        }) == backend::SinkStatus::Closed
        {
            let terminal = backend::dispatch_closed(Harness::Pi);
            return Box::pin(async move { terminal });
        }
        let descriptor = self.descriptor.clone();
        let thinking_level = self.thinking_level.clone();
        let limits = self.limits.clone();
        let env = self.env.clone();
        let state_root = self.state_root.clone();
        Box::pin(run_pi_with_provider_fallback(
            PiRun {
                descriptor,
                thinking_level,
                limits,
                env,
                aws: self.aws.clone(),
                bedrock: self.bedrock.clone(),
                state_root,
                refused_models: self.refused_models.clone(),
                deadline: None,
            },
            request,
            events,
            cancel,
        ))
    }

    fn context_capabilities(&self, harness: Harness) -> ContextCapabilities {
        match harness {
            Harness::Pi => PI_CONTEXT_CAPABILITIES,
            Harness::OpenCode => ContextCapabilities::NONE,
        }
    }

    /// Resolving every node `run_pi` needs re-proves the same closure invariants, so a rejected send and a failed run report the same subreason.
    fn unavailable_reason(&self, harness: Harness) -> Option<&'static str> {
        if harness != Harness::Pi {
            return None;
        }
        // `run_pi` holds every resolved extension descriptor at once, so an oversized set fails the run; a rejected send must report the same subreason.
        if self.descriptor.provider_extension_nodes.len() > MAX_PI_PROVIDER_EXTENSIONS {
            return Some("extension_budget_exceeded");
        }
        // The probe re-verifies the whole closure and resolves every launched node exactly as `run_pi` does before launch, so a rejected send and a failed run report the same subreason.
        let nodes: Vec<&str> = [
            self.descriptor.interpreter_node.as_str(),
            self.descriptor.entrypoint_node.as_str(),
        ]
        .into_iter()
        .chain(
            self.descriptor
                .provider_extension_nodes
                .iter()
                .map(String::as_str),
        )
        .collect();
        self.descriptor
            .closure
            .revalidate_resolving(&nodes)
            .is_err()
            .then_some("closure_incomplete")
    }

    fn standing_reason(&self, harness: Harness) -> Option<&'static str> {
        let extensions = self.descriptor.provider_extension_nodes.len();
        let is_within_budget = extensions <= MAX_PI_PROVIDER_EXTENSIONS;
        if harness == Harness::Pi && is_within_budget && self.descriptor.closure.stands() {
            return None;
        }
        self.unavailable_reason(harness)
    }
}

/// The Pi provider a request's first attempt runs under, and the provider its credential retry runs under.
/// `openai` runs first as Pi's `openai-codex` subscription provider and retries as `openai`. Both Google
/// spellings run as `google`, the one Google provider the pinned Pi registers. Other providers pass through
/// unchanged.
fn pi_providers(provider: &str) -> (&str, &str) {
    match provider {
        "openai" => ("openai-codex", "openai"),
        "google" | "google-antigravity" => ("google", "google"),
        other => (other, other),
    }
}

/// The `--model` reference of a request's first attempt.
pub fn pi_model_ref(provider: &str, model: &str) -> String {
    format!("{}/{model}", pi_providers(provider).0)
}

/// The backend-owned inputs one Pi child invocation needs, separate from the per-request values.
#[derive(Clone)]
struct PiRun {
    descriptor: PiRuntimeDescriptor,
    thinking_level: Option<String>,
    limits: SubprocessLimits,
    env: EnvSnapshot,
    aws: Option<AwsDispatch>,
    bedrock: BedrockSettings,
    state_root: StateRoot,
    refused_models: RefusedModels,
    /// The retry shares the first attempt's wall-clock budget, so it carries an absolute end instant rather than a duration that setup time would escape.
    deadline: Option<tokio::time::Instant>,
}

/// Pi tries the first provider [`pi_providers`] names and retries its second provider once after a credential
/// failure; a direct `openai` API-key user has no `openai-codex` subscription credential.
/// Pi tries each provider at most once, and both attempts share one wall-clock budget: the retry receives only the remainder.
/// A first-attempt cleanup failure or retained crash-ownership record blocks the retry so retry success cannot mask disk or registry residue.
/// A name that Pi answered with another model fails at once, with the failure of the run that found it.
async fn run_pi_with_provider_fallback(
    run: PiRun,
    request: BackendRequest,
    events: EventSink,
    cancel: CancellationToken,
) -> BackendTerminal {
    // This timeout is added to a clock ahead of `subprocess::run`, which refuses it past the same cap.
    if run.limits.run_timeout > crate::config::MAX_CONFIG_DURATION {
        let refused = std::io::ErrorKind::InvalidInput.into();
        return subprocess::spawn_failure(Harness::Pi, &refused);
    }
    let named = format!("{}/{}", request.provider, request.model);
    if let Some(taken) = run.refused_models.taken_for(&named) {
        return BackendTerminal::Failed(refused_model_error(&named, &taken));
    }
    let (first, retry) = pi_providers(&request.provider);
    let aliased = format!("{first}/{}", request.model);
    let canonical = format!("{retry}/{}", request.model);
    // A request without an alias has no retry, so it holds one prompt copy rather than two.
    if aliased == canonical {
        return run_pi(run, request, events, cancel, aliased).await;
    }
    let started = tokio::time::Instant::now();
    let first = run_pi(
        run.clone(),
        request.clone(),
        events.clone(),
        cancel.clone(),
        aliased,
    )
    .await;
    // An attempt that left private prompt material on disk must surface its cleanup failure.
    // A retained crash-ownership record blocks retry: success would replace the terminal before
    // the supervisor latches the record.
    let credential_failure = matches!(
        &first,
        BackendTerminal::Failed(error) if error.class == ErrorClass::AuthRequired
            && !error.message.contains(subprocess::CLEANUP_FAILURE_MARKER)
            && !error.message.contains(subprocess::RECORD_RETAINED_MARKER)
    );
    if !credential_failure || cancel.is_cancelled() {
        return first;
    }
    let Some(remaining) = run.limits.run_timeout.checked_sub(started.elapsed()) else {
        return first;
    };
    if remaining.is_zero() {
        return first;
    }
    // The retry drops the failed terminal first to keep concurrent capture buffers within the declared headroom.
    drop(first);
    let mut again = run;
    again.deadline = Some(started + again.limits.run_timeout);
    again.limits.run_timeout = remaining;
    let _ = events.emit(BackendEvent::AttemptReplaced);
    run_pi(again, request, events, cancel, canonical).await
}

/// Bounds cleanup so a stalled filesystem cannot wedge the setup-abort path; an elapsed bound reports the cleanup as unproven.
async fn abort_setup_with_dir(
    abort: subprocess::SetupAbort,
    dir: PrivateDir,
    grace: std::time::Duration,
) -> BackendTerminal {
    let cleanup = subprocess::bounded_cleanup(dir, grace).await;
    subprocess::merge_cleanup(
        subprocess::setup_aborted_terminal(Harness::Pi, abort),
        cleanup,
    )
}

async fn run_pi(
    run: PiRun,
    request: BackendRequest,
    events: EventSink,
    cancel: CancellationToken,
    model_ref: String,
) -> BackendTerminal {
    let PiRun {
        descriptor,
        thinking_level,
        mut limits,
        env,
        aws,
        bedrock,
        state_root,
        refused_models,
        deadline,
    } = run;
    // One deadline, anchored after the backend permit, covers credential acquisition,
    // setup, and execution.
    let setup_deadline =
        deadline.unwrap_or_else(|| tokio::time::Instant::now() + limits.run_timeout);
    // The bound is checked before resolution so an oversized descriptor set opens no files.
    if descriptor.provider_extension_nodes.len() > MAX_PI_PROVIDER_EXTENSIONS {
        return subprocess::harness_unavailable_failure(Harness::Pi, "extension_budget_exceeded");
    }
    // Setup races cancellation and `setup_deadline` so stalled closure-store or directory I/O cannot block cancellation before spawning a child.
    // Closure resolution precedes the private directory so an unavailable harness never writes the caller-private system prompt to disk.
    // Resolution opens and stats every node, so it runs on the blocking pool in one hop rather than on a runtime worker.
    let closure = Arc::clone(&descriptor.closure);
    let interpreter_node = descriptor.interpreter_node.clone();
    let entrypoint_node = descriptor.entrypoint_node.clone();
    let extension_nodes = descriptor.provider_extension_nodes.clone();
    // The whole closure is re-verified immediately before launch, and every launched node resolves from that same pass; see `ValidatedHarnessClosure::revalidate_resolving`.
    let mut resolve = std::pin::pin!(subprocess::off_runtime(move || {
        let nodes: Vec<&str> = [interpreter_node.as_str(), entrypoint_node.as_str()]
            .into_iter()
            .chain(extension_nodes.iter().map(String::as_str))
            .collect();
        let (_closure, resolved) = closure.revalidate_resolving(&nodes).ok()?;
        let mut resolved = resolved.into_iter();
        let interpreter = resolved.next()?;
        let entrypoint = resolved.next()?;
        Some((interpreter, entrypoint, resolved.collect::<Vec<_>>()))
    }));
    // An abandoned resolution only reads the closure store, so it leaves no residue.
    let resolved = match subprocess::race_setup(&cancel, setup_deadline, &mut resolve).await {
        Ok(resolved) => resolved,
        Err(abort) => return subprocess::setup_aborted_terminal(Harness::Pi, abort),
    };
    let (interpreter, entrypoint, resolved_extensions) = match resolved {
        Ok(Some(resolved)) => resolved,
        Ok(None) => {
            return subprocess::harness_unavailable_failure(Harness::Pi, "closure_incomplete");
        }
        Err(err) => return subprocess::spawn_failure(Harness::Pi, &err),
    };

    // The source is acquired after every local refusal, so a request the host would refuse
    // starts no refresh.
    let credentials = aws_refresh::child_credentials(
        &env,
        aws.as_ref(),
        Harness::Pi,
        &request.provider,
        setup_deadline,
        &cancel,
    );
    let (mut child_env, lease) = match credentials.await {
        Ok(credentials) => credentials,
        Err(terminal) => return terminal,
    };

    let mut create = std::pin::pin!(PrivateDir::create_with_work_dir_async(
        state_root.clone(),
        "model_execution-pi"
    ));
    let (dir, working_dir) = match subprocess::race_setup(&cancel, setup_deadline, &mut create)
        .await
    {
        Ok(Ok(created)) => created,
        Ok(Err(err)) => return subprocess::spawn_failure(Harness::Pi, &err),
        Err(abort) => {
            // The in-flight creation gets a grace period to return its directory for cleanup.
            // A creation still pending after the grace is reported as unproven cleanup; its `Drop` removes the directory best-effort.
            let cleanup = match tokio::time::timeout(limits.termination_grace, &mut create).await {
                Ok(Ok((dir, _))) => {
                    subprocess::bounded_cleanup(dir, limits.termination_grace).await
                }
                Ok(Err(_)) => Ok(()),
                Err(_) => Err(subprocess::cleanup_unproven()),
            };
            return subprocess::merge_cleanup(
                subprocess::setup_aborted_terminal(Harness::Pi, abort),
                cleanup,
            );
        }
    };
    // The settings file turns off Pi's own retry; see `PI_CHILD_SETTINGS`. `run_pi` writes the compiled-in hook bytes to a 0600 file in the per-run 0700 directory so no installed hook path can be swapped under the daemon.
    let hook_write = {
        let run_dir = dir.path().to_owned();
        let mut write = std::pin::pin!(subprocess::off_runtime(move || {
            PrivateDir::write_private_at(&run_dir, "settings.json", PI_CHILD_SETTINGS)?;
            PrivateDir::write_private_at(
                &run_dir,
                PI_MODEL_EXECUTION_EXTENSION_FILE,
                PI_MODEL_EXECUTION_EXTENSION_BYTES,
            )
        }));
        match subprocess::race_setup(&cancel, setup_deadline, &mut write).await {
            Ok(written) => Ok(written.flatten()),
            Err(abort) => {
                // The one job of both writes gets a grace period to end inside the directory before that directory is removed.
                let _ = tokio::time::timeout(limits.termination_grace, &mut write).await;
                Err(abort)
            }
        }
    };
    let hook_path = match hook_write {
        Ok(Ok(path)) => path,
        Ok(Err(err)) => {
            return subprocess::merge_cleanup(
                subprocess::spawn_failure(Harness::Pi, &err),
                subprocess::bounded_cleanup(dir, limits.termination_grace).await,
            );
        }
        Err(abort) => return abort_setup_with_dir(abort, dir, limits.termination_grace).await,
    };
    // `run_pi` writes caller-private system prompts to a private 0600 file instead of passing them through argv.
    // A caller's directive to send its system text as written is read here and never reaches the harness; the hook receives it as an environment flag.
    let (plain_system, system) = match request.system.as_deref().map(backend::plain_system) {
        Some((plain, text)) => (plain, Some(text)),
        None => (false, None),
    };
    let system_prompt_write = match system {
        None => Ok(None),
        Some(system) => {
            let mut write = std::pin::pin!(
                dir.write_private_async("system-prompt.txt".to_owned(), system.as_bytes().to_vec())
            );
            match subprocess::race_setup(&cancel, setup_deadline, &mut write).await {
                Ok(written) => Ok(Some(written)),
                Err(abort) => {
                    // The in-flight write gets a grace period to land inside the directory before that directory is removed.
                    let _ = tokio::time::timeout(limits.termination_grace, &mut write).await;
                    Err(abort)
                }
            }
        }
    };
    let system_prompt_path = match system_prompt_write {
        Ok(None) => None,
        Ok(Some(Ok(path))) => Some(path),
        Ok(Some(Err(err))) => {
            return subprocess::merge_cleanup(
                subprocess::spawn_failure(Harness::Pi, &err),
                subprocess::bounded_cleanup(dir, limits.termination_grace).await,
            );
        }
        Err(abort) => return abort_setup_with_dir(abort, dir, limits.termination_grace).await,
    };

    // `request.prompt` travels only over stdin, so `run_pi` passes no positional message.
    // Node resolves sibling modules relative to the entrypoint path, so the descriptor path must lead back to the closure tree.
    // Path arguments stay `OsString` end to end: a lossy UTF-8 conversion would rename a non-UTF-8 path before the child resolves it.
    let mut args: Vec<OsString> = vec![
        entrypoint.module_path().as_os_str().to_owned(),
        OsString::from("--print"),
        OsString::from("--mode"),
        OsString::from("json"),
        OsString::from("--no-session"),
        OsString::from("--no-skills"),
        OsString::from("--no-prompt-templates"),
        OsString::from("--no-context-files"),
        // The run exposes a closed tool surface: it maps the prompt to text.
        OsString::from("--no-tools"),
        // `--no-approve` treats project-local settings and extensions as untrusted for the run.
        OsString::from("--no-approve"),
        OsString::from("--no-extensions"),
    ];
    for extension in &resolved_extensions {
        args.push(OsString::from("--extension"));
        args.push(extension.module_path().as_os_str().to_owned());
    }
    args.push(OsString::from("--extension"));
    args.push(hook_path.into_os_string());
    if let Some(path) = &system_prompt_path {
        args.push(OsString::from("--system-prompt"));
        args.push(path.as_os_str().to_owned());
    }
    // `--provider` holds the search for a name to one provider. Without it Pi also takes a gateway's model whose id is the whole reference, such as OpenRouter's `openai/gpt-5`.
    let pi_provider = model_ref.split('/').next().unwrap_or_default().to_owned();
    args.push(OsString::from("--provider"));
    args.push(OsString::from(pi_provider.clone()));
    args.push(OsString::from("--model"));
    args.push(OsString::from(model_ref.clone()));
    if let Some(level) = &thinking_level {
        args.push(OsString::from("--thinking"));
        args.push(OsString::from(level.clone()));
    }

    if request.provider == PROFILE_PROVIDER {
        child_env.extend(bedrock.child_env());
    }
    child_env.push((OsString::from(EIDNARA_PI_SUBAGENT_ENV), OsString::from("1")));
    child_env.push((
        OsString::from(MODEL_EXECUTION_MODEL_ENV),
        OsString::from(model_ref),
    ));
    child_env.push((
        OsString::from(MODEL_EXECUTION_MAX_OUTPUT_TOKENS_ENV),
        OsString::from(request.max_output_tokens.to_string()),
    ));
    if plain_system {
        child_env.push((
            OsString::from(MODEL_EXECUTION_PLAIN_SYSTEM_ENV),
            OsString::from("1"),
        ));
    }
    child_env.push((OsString::from("HOME"), dir.path().as_os_str().to_owned()));
    child_env.push((
        OsString::from("PI_CODING_AGENT_DIR"),
        dir.path().as_os_str().to_owned(),
    ));
    child_env.extend(
        PI_CHILD_RUNTIME_ENV
            .iter()
            .map(|(name, value)| (OsString::from(name), OsString::from(value))),
    );

    let spec = SubprocessSpec {
        executable: interpreter.path().to_path_buf(),
        args,
        env: child_env,
        // Pi names its working directory in the system prompt, so every run starts in the state root's one working directory.
        working_dir,
        // The runner moves the prompt because no code reads it after spec construction.
        stdin: Zeroizing::new(request.prompt.into_bytes()),
        // The child does not inherit the closure directory descriptor because no argument references it.
        // Inheriting the closure directory descriptor would give the harness a rename-immune handle.
        // The harness could write through that handle into the validated closure tree.
        inherit_fds: std::iter::once(interpreter.inherited_fd())
            .chain(entrypoint.module_inherited_fd())
            .chain(
                resolved_extensions
                    .iter()
                    .filter_map(|extension| extension.module_inherited_fd()),
            )
            .collect(),
        state_root,
        // The working directory outlives the run, so a crashing child writes no core file: one would hold the prompt and the provider credentials where later runs start.
        rlimits: vec![(rustix::process::Resource::Core, 0)],
    };

    // The subprocess receives only the budget remaining after setup, so setup plus execution stay within one attempt budget for first attempts and retries alike.
    let remaining = setup_deadline.saturating_duration_since(tokio::time::Instant::now());
    if remaining.is_zero() {
        return subprocess::merge_cleanup(
            subprocess::budget_exhausted_failure(Harness::Pi),
            subprocess::bounded_cleanup(dir, limits.termination_grace).await,
        );
    }
    limits.run_timeout = remaining;
    if let Err(terminal) =
        aws_refresh::recheck_before_spawn(lease.as_ref(), Harness::Pi, setup_deadline)
    {
        return subprocess::merge_cleanup(
            terminal,
            subprocess::bounded_cleanup(dir, limits.termination_grace).await,
        );
    }

    let result = match subprocess::run_with_child_release(
        spec,
        &limits,
        &cancel,
        PI_STDOUT_FILTER,
        events.child_release(),
    )
    .await
    {
        Ok(result) => result,
        Err(err) => {
            return subprocess::merge_cleanup(
                subprocess::spawn_failure(Harness::Pi, &err),
                subprocess::bounded_cleanup(dir, limits.termination_grace).await,
            );
        }
    };

    let parsed = subprocess::parse_clean_transcript(&result, &events, parse_pi_transcript);
    let cleanup = subprocess::bounded_cleanup(dir, limits.termination_grace).await;
    let mut terminal = subprocess::finalize(Harness::Pi, &result, parsed, &limits, cleanup);
    if matches!(result.end, subprocess::SubprocessEnd::Exited(status) if status != 0)
        && let Some(reason) = hook_refusal(&result.stderr)
    {
        crate::reportln!(
            "eidnara-host: run {}: the Pi payload hook refused the request: {reason}",
            request.run_id
        );
    }
    if result.end == subprocess::SubprocessEnd::Exited(PI_ANOTHER_MODEL_STATUS)
        && let BackendTerminal::Failed(error) = &mut terminal
        && let Some(cleanup) = error.message.strip_prefix(&format!(
            "pi backend exited with status {PI_ANOTHER_MODEL_STATUS}"
        ))
        && let Some(id) = refused_model(&result.stderr, &pi_provider)
    {
        let named = format!("{}/{}", request.provider, request.model);
        let taken = format!("{}/{id}", request.provider);
        refused_models.record(&named, &taken);
        let refusal = refused_model_error(&named, &taken);
        *error = BackendError {
            message: format!("{}{cleanup}", refusal.message),
            ..refusal
        };
    }
    terminal
}

/// The payload hook's reasons for a refusal, each as the hook writes it whole. Its reason `another model: <id>` ends in an id and stands apart, in [`hook_refusal`].
const HOOK_REFUSALS: [&str; 15] = [
    "the request's model could not be read",
    "the system text could not be sent as written",
    "missing or invalid EIDNARA_MODEL_EXECUTION_MAX_OUTPUT_TOKENS",
    "unsupported provider payload shape",
    "unsupported generationConfig shape",
    "unsupported inferenceConfig shape",
    "unsupported config shape",
    "unsupported Google GenAI payload shape",
    "no output-token field the request's model API reads; refusing to send without generation controls",
    "unsupported config.httpOptions shape",
    "unsupported config.httpOptions.extraBody shape",
    "unsupported config.httpOptions.extraBody.generation_config",
    "unsupported config.httpOptions.extraBody.generationConfig shape",
    "unsupported config.httpOptions.extraBody.generationConfig.max_output_tokens",
    "the provider payload could not be checked or rewritten",
];

/// The host selects the last `stderr` line that begins with the payload hook's prefix and returns its own constant for that reason, or `None`. The text match classifies the reason; the line's author remains unknown.
pub fn hook_refusal(stderr: &[u8]) -> Option<&'static str> {
    let reason = stderr
        .rsplit(|byte| *byte == b'\n')
        .find_map(|line| line.strip_prefix(b"model_execution payload hook: "))?;
    if reason.starts_with(b"another model: ") {
        return Some("another model");
    }
    HOOK_REFUSALS
        .into_iter()
        .find(|known| known.as_bytes() == reason)
}

/// The id in the line with which the payload hook refuses a model of `pi_provider` that the run did not name, when a user can read and copy it.
fn refused_model<'a>(stderr: &'a [u8], pi_provider: &str) -> Option<&'a str> {
    const REFUSAL: &[u8] = b"model_execution payload hook: another model: ";
    let id = stderr
        .rsplit(|byte| *byte == b'\n')
        .find_map(|line| line.strip_prefix(REFUSAL))?
        .strip_prefix(pi_provider.as_bytes())?
        .strip_prefix(b"/")?;
    let readable = !id.is_empty()
        && id.len() <= protocol::MAX_ANSWERING_MODEL_BYTES
        && id.iter().all(u8::is_ascii_graphic);
    std::str::from_utf8(id).ok().filter(|_| readable)
}

/// The failure of a run that named a model Pi does not have. No text reached a provider. The name fails again until the configuration changes, so a caller with a second model goes on to that one.
fn refused_model_error(named: &str, taken: &str) -> BackendError {
    BackendError {
        class: ErrorClass::Permanent,
        message: format!("{PI_NO_MODEL_MESSAGE}{named}; it would use {taken}"),
        retry_after_secs: None,
        provider_code: None,
    }
}

const PI_STDOUT_FILTER: StdoutFilter = StdoutFilter {
    terminal_probe: Some(pi_terminal_probe),
    discard_line: Some(pi_line_discardable),
};

/// `parse_pi_transcript` skips the content of these event types.
const PI_IGNORED_EVENT_TYPES: [&str; 14] = [
    "session",
    "turn_end",
    "message_update",
    "compaction_start",
    "compaction_end",
    "queue_update",
    "session_info_changed",
    "thinking_level_changed",
    // Pi 1.8 ends every run with `agent_settled` after `agent_end` and appends a `context_edit`
    // entry with `entry_appended` when it omits a failed attempt before a retry. The summary
    // retry notifications are Pi 1.8 vocabulary the child tolerates; the payload hook cancels
    // the compactions that would write them.
    "agent_settled",
    "entry_appended",
    "summarization_retry_scheduled",
    "summarization_retry_attempt_start",
    "summarization_retry_finished",
    // `auto_retry_end` reports how the retry run went after its attempts' own events: Pi emits it
    // after the winning `message_end`, or after the exhausted run's `agent_end`, so it decides
    // nothing; `auto_retry_start` and the next attempt's start events clear a superseded one.
    "auto_retry_end",
];

fn pi_line_discardable(line: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(line) else {
        return false;
    };
    if !subprocess::json_nodes_within_bound(text) {
        return false;
    }
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return false;
    };
    value
        .get("type")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|kind| PI_IGNORED_EVENT_TYPES.contains(&kind))
}

/// The probe starts the drain grace after a terminal stdout event.
/// Pi can finish an agent loop without closing stdout.
/// Open stdout would otherwise hold the run until the full timeout.
/// The caller supplies each complete line once, so probing is linear.
/// Arming on a transcript that parsing later rejects only shortens the wait for the same failure.
fn pi_terminal_probe(lines: &[u8]) -> ProbeSignal {
    // The last non-quiet line wins so a retry's opening event overrides a preceding failed terminal event.
    // The last non-quiet line determines whether the run is over.
    lines
        .split(|byte| *byte == b'\n')
        .map(pi_line_probe_signal)
        .fold(ProbeSignal::Quiet, |carried, signal| match signal {
            ProbeSignal::Quiet => carried,
            decided => decided,
        })
}

/// The probe returns terminal events so the drain loop can start its short grace.
///
/// A terminal assistant `message_end`, or the final assistant of `agent_end`, arms the drain
/// provisionally whatever its stop reason (`stop`, `length`, `error`, or `aborted`), because a
/// compatibility transcript can resume after `agent_end`, and a Pi that retries despite the run's settings can resume a failed turn.
/// A full-timeout idle run yields `TimedOut` rather than `AuthRequired`, preventing canonical-provider fallback.
/// `message_start` and `auto_retry_start` restore the full deadline because the runner's one-shot latch cannot.
/// A completion that still requests tools is an intermediate turn, not terminal.
/// Noise and malformed lines do not arm the drain; the full parse determines their verdict.
fn pi_line_probe_signal(line: &[u8]) -> ProbeSignal {
    let Ok(text) = std::str::from_utf8(line) else {
        return ProbeSignal::Quiet;
    };
    // The probe applies the full parser's node-graph bound to every completed line.
    // A line exceeding the node-graph bound does not arm the drain.
    if !subprocess::json_nodes_within_bound(text) {
        return ProbeSignal::Quiet;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return ProbeSignal::Quiet;
    };
    let message = match value.get("type").and_then(serde_json::Value::as_str) {
        // `message_start` and `auto_retry_start` indicate that the run is not over.
        // `message_start` and `auto_retry_start` clear a preceding provisional terminal.
        Some("agent_start" | "turn_start" | "message_start" | "auto_retry_start") => {
            return ProbeSignal::Continues;
        }
        Some("message_end") => value.get("message"),
        Some("agent_end") => value
            .get("messages")
            .and_then(serde_json::Value::as_array)
            .and_then(|messages| {
                messages.iter().rev().find(|message| {
                    message.get("role").and_then(serde_json::Value::as_str) == Some("assistant")
                })
            }),
        _ => None,
    };
    let Some(message) = message else {
        return ProbeSignal::Quiet;
    };
    if message.get("role").and_then(serde_json::Value::as_str) != Some("assistant") {
        return ProbeSignal::Quiet;
    }
    // A nonterminal assistant message (tool request, missing or intermediate stop reason) means the run continues, so it revokes an earlier arming like the lifecycle-start events do.
    if message_requests_tools(message) {
        return ProbeSignal::Continues;
    }
    // Every Pi terminal arms provisionally: a compatibility transcript can resume with `message_start` or `auto_retry_start` after `agent_end`, and the parser then requires a later terminal, so the drain deadline must be revocable rather than kill the continuation.
    match message
        .get("stopReason")
        .and_then(serde_json::Value::as_str)
    {
        Some("stop" | "length" | "error" | "aborted") => ProbeSignal::Provisional,
        _ => ProbeSignal::Continues,
    }
}

/// The parser accepts only the Pi print-mode JSON vocabulary.
/// A decisive final assistant message in `agent_end` replaces a provisional `message_end` decision.
/// Lifecycle, compaction, retry, queue, and session-state events do not decide the run.
/// `message_start` and `auto_retry_start` clear the provisional decision they supersede.
/// `tool_execution_*` events violate this zero-tool transform's transcript contract.
/// Lines that do not claim to be JSON objects are skipped as extension stdout noise.
/// Lines that start with `{` but fail to parse are failures, not extension stdout noise.
/// Malformed or undocumented JSON returns one error without including the input line.
fn parse_pi_transcript(stdout: &[u8]) -> Result<(Vec<BackendEvent>, BackendTerminal), String> {
    let mut provisional: Option<(Vec<BackendEvent>, BackendTerminal)> = None;
    let mut agent_end_final: Option<(serde_json::Value, usize)> = None;
    for (index, line) in stdout.split(|byte| *byte == b'\n').enumerate() {
        if line.is_empty() {
            continue;
        }
        if line
            .iter()
            .find(|byte| !byte.is_ascii_whitespace())
            .copied()
            != Some(b'{')
        {
            continue;
        }
        let line_no = index + 1;
        let Ok(text) = std::str::from_utf8(line) else {
            return Err(format!("non-utf8 output at line {line_no}"));
        };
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
            ignored if PI_IGNORED_EVENT_TYPES.contains(&ignored) => {}
            // Resumed lifecycle output invalidates every stored decision: without a later terminal, parsing returns a missing-terminal error rather than an answer the transcript itself moved past.
            "agent_start" | "turn_start" | "message_start" | "auto_retry_start" => {
                provisional = None;
                agent_end_final = None;
            }
            "tool_execution_start" | "tool_execution_update" | "tool_execution_end" => {
                return Err(format!(
                    "tool execution event in a tool-less run at line {line_no}"
                ));
            }
            "message_end" => {
                let Some(message) = value.get("message") else {
                    return Err(format!("message_end without message at line {line_no}"));
                };
                if message.get("role").and_then(serde_json::Value::as_str) != Some("assistant") {
                    continue;
                }
                // Every later assistant `message_end` replaces the stored decision — a nonterminal one (tool request, missing or intermediate stop reason) clears it — so the transcript's last word always decides, and a resumption after `agent_end` invalidates that final.
                provisional = assistant_message_terminal(message, line_no)?;
                agent_end_final = None;
            }
            "agent_end" => {
                // The authoritative final event must carry a well-formed `messages` array (an empty one is valid); a malformed one cannot be allowed to leave an earlier provisional answer standing.
                let Some(messages) = value.get("messages").and_then(serde_json::Value::as_array)
                else {
                    return Err(format!(
                        "agent_end without a messages array at line {line_no}"
                    ));
                };
                if let Some(message) = messages.iter().rev().find(|message| {
                    message.get("role").and_then(serde_json::Value::as_str) == Some("assistant")
                }) {
                    agent_end_final = Some((message.clone(), line_no));
                }
            }
            _ => return Err(format!("unknown event type at line {line_no}")),
        }
    }
    // `agent_end` is authoritative: its final assistant decides, and a nonterminal final (tool request, missing or intermediate stop reason) means the run never reached a terminal answer, so the provisional `message_end` decision must not stand in for it.
    if let Some((message, line_no)) = &agent_end_final {
        return match assistant_message_terminal(message, *line_no)? {
            Some((events, terminal)) => Ok((events, terminal)),
            None => Err("agent_end without a terminal final assistant message".to_owned()),
        };
    }
    provisional.ok_or_else(|| "output ended without a terminal event".to_owned())
}

/// The providers' own words for a stop by their content filter, as Pi keeps them: Bedrock's, Anthropic's, OpenAI's and
/// Google's. A stop by another word, or by none, can pass at a second try.
fn is_content_filters_word(word: &str) -> bool {
    matches!(
        word,
        "content_filtered"
            | "guardrail_intervened"
            | "refusal"
            | "sensitive"
            | "content_filter"
            | "SAFETY"
            | "PROHIBITED_CONTENT"
            | "BLOCKLIST"
            | "SPII"
            | "MODEL_ARMOR"
            | "RECITATION"
            | "JAILBREAK"
            | "IMAGE_SAFETY"
            | "IMAGE_PROHIBITED_CONTENT"
            | "IMAGE_RECITATION"
    )
}

/// Whether the provider's content filter ended an answer that Pi has as an error. The stop's word stands under
/// `rawStopReason`, behind `incomplete.` or ahead of a word of the provider behind a router, or in Pi's error text.
/// The same request meets that stop again, so it is the run's end also where the connection was lost behind it.
fn names_content_filter(provider_text: &str, raw_stop_reason: Option<&str>) -> bool {
    let text = provider_text.trim();
    let raw = raw_stop_reason.map(|word| {
        let word = word.strip_prefix("incomplete.").unwrap_or(word);
        word.split_once('.').map_or(word, |(first, _)| first)
    });
    let told = [
        "Provider stopped with: ",
        "Provider finish_reason: ",
        "Response incomplete: ",
        "Google prompt blocked: ",
    ]
    .into_iter()
    .find_map(|opening| text.strip_prefix(opening))
    // Google's explanation can follow its word.
    .and_then(|rest| {
        rest.split(|sign: char| !sign.is_ascii_alphanumeric() && sign != '_')
            .next()
    });
    text == "The model refused to complete the request"
        || [raw, told]
            .into_iter()
            .flatten()
            .any(is_content_filters_word)
}

/// Whether Pi's error text says the provider completed the response under a stop Pi maps to no answer, which the same request meets again. Pi writes four such texts. `The model refused to complete the request` is an Anthropic refusal that gives no explanation; one that gives an explanation carries it as the error text, and [`names_content_filter`] knows it by its `rawStopReason`. `Provider stopped with: <reason>` names the stop a provider gave a completed response, such as `content_filtered`, `guardrail_intervened`, or `sensitive`; the reason `error` is Pi's text for a server failure, which a second request can pass, and so is Gemini's `MALFORMED_RESPONSE`. `Provider finish_reason: content_filter` is the one finish reason of that family that is a content stop; Pi writes the same prefix for `network_error` and for reasons it has no name for. A Pi from before that naming reports every such stop of a completed response as `An unknown error occurred`.
fn names_provider_stop(provider_text: &str) -> bool {
    let text = provider_text.trim();
    text == "An unknown error occurred"
        || text == "The model refused to complete the request"
        || text == "Provider finish_reason: content_filter"
        || text
            .strip_prefix("Provider stopped with: ")
            .is_some_and(|reason| !reason.starts_with("error") && reason != "MALFORMED_RESPONSE")
}

/// Whether Pi's error text has a form that Pi 1.10.0 gives to a provider's answer alone: its status among the first words, its JSON, `Error Code <code>` of an event of OpenAI's stream, a modeled exception of Bedrock's (`Validation error` is Pi's name for one), or a response that OpenAI ended as `failed`. Any other text can be of a fault of Pi's own, so it counts as one. OpenAI's subscription provider is the one that Pi strips of its status.
fn is_providers_answer(text: &str, raw_stop_reason: Option<&str>) -> bool {
    let opening = text.split(':').next().unwrap_or_default();
    subprocess::opening_status(text).is_some()
        || raw_stop_reason == Some("failed")
        || text.starts_with('{')
        || opening.starts_with("Error Code ")
        || opening.ends_with("Exception")
        || opening == "Validation error"
}

/// What a run ends with where Bedrock refused the time that its request was signed at. It counts as no provider's answer, since the model and the credential can be right.
const PI_HOST_CLOCK_MESSAGE: &str = "pi's request was refused for the time at which it was signed; check the clock of this computer";

/// Whether Pi's error text is Bedrock's refusal of a request's signing time: the first words are for a clock that is behind or a request that came late, the second for a clock that is ahead.
fn names_refused_signing_time(provider_text: &str) -> bool {
    ["Signature expired: ", "Signature not yet current: "]
        .iter()
        .any(|words| provider_text.contains(words))
}

/// A completed answer selects the first nonempty string from `responseModel`, then `model`. If the selected id fits within [`protocol::MAX_ANSWERING_MODEL_BYTES`], the answer emits `AnsweringModel` before `AssistantText`. Otherwise, the answer emits only `AssistantText`.
fn answer_events(
    message: &serde_json::Value,
    text: String,
    finish_reason: Option<FinishReason>,
) -> Vec<BackendEvent> {
    let id = |field: &str| {
        message
            .get(field)
            .and_then(serde_json::Value::as_str)
            .filter(|id| !id.is_empty())
    };
    let model = id("responseModel")
        .or_else(|| id("model"))
        .filter(|model| model.len() <= protocol::MAX_ANSWERING_MODEL_BYTES);
    model
        .map(|model| BackendEvent::AnsweringModel {
            model: model.to_owned(),
        })
        .into_iter()
        .chain([BackendEvent::AssistantText {
            text,
            finish_reason,
        }])
        .collect()
}

/// `message_end` and `agent_end` share this classification: `stop` and `length` succeed unless content requests tools; `error` and `aborted` fail; other spellings return `None`.
///
/// The executor publishes only the winning decision's assistant text, preceded by the model id that message reports.
fn assistant_message_terminal(
    message: &serde_json::Value,
    line_no: usize,
) -> Result<Option<(Vec<BackendEvent>, BackendTerminal)>, String> {
    let stop_reason = message
        .get("stopReason")
        .and_then(serde_json::Value::as_str);
    let decision = match stop_reason {
        // This executor does not run tools.
        // The parser accepts `toolUse` as an intermediate stop-reason spelling.
        None | Some("toolUse") => None,
        // `stop` and `length` messages with tool requests are not terminal because this executor does not execute tools.
        Some("stop" | "length") if message_requests_tools(message) => None,
        // A success message with a malformed `content` is a parse failure, not an empty answer: publishing it as completed would turn a schema change into a silently truncated result.
        Some("stop") => Some((
            answer_events(message, assistant_text(message, line_no)?, None),
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed,
            },
        )),
        Some("length") => Some((
            answer_events(
                message,
                assistant_text(message, line_no)?,
                Some(FinishReason::Length),
            ),
            BackendTerminal::Completed {
                finish_reason: FinishReason::Length,
            },
        )),
        Some(reason @ ("error" | "aborted")) => {
            let provider_text = message
                .get("errorMessage")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            let raw_stop_reason = message
                .get("rawStopReason")
                .and_then(serde_json::Value::as_str);
            let is_filtered = names_content_filter(provider_text, raw_stop_reason);
            let is_answer = is_providers_answer(provider_text, raw_stop_reason);
            let answer = if is_answer { provider_text } else { "" };
            let content = subprocess::content_end(is_filtered, None, answer);
            let clock_is_wrong = names_refused_signing_time(provider_text);
            // A provider stop takes a fixed message of its own, whatever its text names.
            if reason == "error"
                && (is_filtered || clock_is_wrong || names_provider_stop(provider_text))
            {
                let detail = if is_filtered {
                    backend::PI_CONTENT_FILTER_MESSAGE
                } else if clock_is_wrong {
                    PI_HOST_CLOCK_MESSAGE
                } else {
                    backend::PI_PROVIDER_STOP_MESSAGE
                };
                let counts_are_final = filter_counts_are_final(message, raw_stop_reason)
                    && !subprocess::names_lost_connection(provider_text);
                let report = if is_filtered && counts_are_final {
                    message_usage(message)
                } else {
                    None
                };
                return Ok(Some((
                    report
                        .map(BackendEvent::ReportedUsage)
                        .into_iter()
                        .collect(),
                    BackendTerminal::Failed(BackendError {
                        class: ErrorClass::Permanent,
                        retry_after_secs: None,
                        message: detail.to_owned(),
                        provider_code: None,
                    }),
                )));
            }
            if reason == "error" && content == Some(subprocess::ContentEnd::Doubt) {
                return Ok(Some((Vec::new(), backend::content_doubt(Harness::Pi))));
            }
            Some((
                Vec::new(),
                // The emitted message uses the stop reason rather than provider text.
                BackendTerminal::Failed(BackendError {
                    class: subprocess::classify_failure_text(provider_text),
                    retry_after_secs: subprocess::retry_after_secs_in_text(provider_text),
                    message: match reason {
                        "error" if subprocess::names_lost_connection(provider_text) => {
                            subprocess::connection_lost(Harness::Pi, provider_text)
                        }
                        // What Pi's Bedrock client writes for an answer without a body, whatever its status.
                        "error" if provider_text == "Unknown: UnknownError" => {
                            "pi reported an error without a reason".to_owned()
                        }
                        "error" => backend::PI_PROVIDER_ERROR_MESSAGE.to_owned(),
                        _ => format!("pi assistant stopped with reason \"{reason}\""),
                    },
                    provider_code: None,
                }),
            ))
        }
        Some(_) => {
            return Err(format!("unknown stop reason at line {line_no}"));
        }
    };
    Ok(decision.map(|(mut events, terminal)| {
        // Pi can put opening stream counts on an error message. Beside the filter's own stop above,
        // take a report only from a successful deciding message with written text, before the
        // replay-charged answer.
        if matches!(&terminal, BackendTerminal::Completed { .. })
            && events.iter().any(|event| {
                matches!(event, BackendEvent::AssistantText { text, .. } if !text.is_empty())
            })
            && let Some(usage) = message_usage(message)
        {
            events.insert(0, BackendEvent::ReportedUsage(usage));
        }
        (events, terminal)
    }))
}

/// Bedrock fills the initially empty tally from ConverseStream metadata; Responses fills it from
/// the terminal response. A filter's structured stop plus a complete tally suffices for those
/// adapters. Some others can carry opening counts right through a stop with no new usage.
fn filter_counts_are_final(message: &serde_json::Value, raw_stop_reason: Option<&str>) -> bool {
    match message.get("api").and_then(serde_json::Value::as_str) {
        Some("bedrock-converse-stream") => matches!(
            raw_stop_reason,
            Some("content_filtered" | "guardrail_intervened")
        ),
        Some("openai-responses" | "openai-codex-responses" | "azure-openai-responses") => {
            raw_stop_reason == Some("incomplete.content_filter")
        }
        _ => false,
    }
}

fn message_usage(message: &serde_json::Value) -> Option<TokenUsage> {
    message.get("usage").and_then(TokenUsage::from_pi)
}

/// `content` must be an array; an explicitly empty array is a valid empty answer. Each `text` block must carry a string `text`; other block kinds are skipped, since this executor never publishes them.
fn assistant_text(message: &serde_json::Value, line_no: usize) -> Result<String, String> {
    let content = message
        .get("content")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("assistant content is missing or not an array at line {line_no}"))?;
    let mut text = String::new();
    for block in content {
        let kind = block
            .get("type")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("assistant content block has no type at line {line_no}"))?;
        if kind == "text" {
            let part = block
                .get("text")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| format!("assistant text block has no text at line {line_no}"))?;
            text.push_str(part);
        }
    }
    Ok(text)
}

/// `stop` is non-terminal when `message_requests_tools(message)` is true because this executor does not execute tools.
fn message_requests_tools(message: &serde_json::Value) -> bool {
    message
        .get("content")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|content| {
            content.iter().any(|block| {
                block.get("type").and_then(serde_json::Value::as_str) == Some("toolCall")
            })
        })
}

/// How a run ends on an error of its provider, for a caller's test of what it makes of it. Pi has the status in the text alone.
#[cfg(any(test, feature = "test-support"))]
pub fn provider_error_end(is_stop: bool, text: &str) -> BackendTerminal {
    let message = serde_json::json!({
        "role": "assistant", "stopReason": "error", "errorMessage": text, "content": [],
        "rawStopReason": if is_stop { "content_filtered" } else { "error" }
    });
    let end = assistant_message_terminal(&message, 1).expect("a known stop reason");
    end.expect("an error ends the run").1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_well_formed_ignored_events_are_discardable() {
        for line in [
            r#"{"type":"message_update","message":{"role":"assistant","content":[]}}"#,
            r#"{"type":"turn_end","message":{},"toolResults":[]}"#,
            r#"{"type":"session","version":3}"#,
            r#"  {"type":"message_\u0075pdate"}"#,
        ] {
            assert!(pi_line_discardable(line.as_bytes()), "{line}");
        }
        for line in [
            r#"{"type":"message_end","message":{}}"#,
            r#"{"type":"agent_end","messages":[]}"#,
            r#"{"type":"message_update","message":"#,
            r#"{"type":"message_update","type":"message_end"}"#,
            r#"{"type":7}"#,
            r#"{"message":{}}"#,
            r#"{"type":"message_update"} trailing"#,
            "",
        ] {
            assert!(!pi_line_discardable(line.as_bytes()), "{line}");
        }
        assert!(!pi_line_discardable(&[0xFF, b'{']));
        let deep = format!(
            r#"{{"type":"message_update","n":{}0{}}}"#,
            "[".repeat(200),
            "]".repeat(200)
        );
        assert!(!pi_line_discardable(deep.as_bytes()));
    }

    #[test]
    fn opening_counts_on_a_pi_error_or_abort_are_not_final_usage() {
        for reason in ["error", "aborted"] {
            let message = serde_json::json!({
                "role": "assistant",
                "stopReason": reason,
                "errorMessage": "the stream ended early",
                "content": [{ "type": "text", "text": "partial" }],
                "usage": { "input": 12, "output": 1, "cacheRead": 0, "cacheWrite": 0 }
            });
            let (events, terminal) = assistant_message_terminal(&message, 1).unwrap().unwrap();
            assert!(events.is_empty(), "{reason}: {events:?}");
            assert!(
                matches!(terminal, BackendTerminal::Failed(_)),
                "{terminal:?}"
            );
        }
    }

    /// The filter's own stop carries the provider's last counts and no text. The same counts beside a
    /// filter that only the error text names, a lost connection, or an abort are the opening's.
    #[test]
    fn a_pi_filter_stop_hands_on_its_final_counts_and_no_text() {
        let usage =
            serde_json::json!({ "input": 12, "output": 7, "cacheRead": 4, "cacheWrite": 0 });
        let told = "Provider stopped with: content_filtered";
        let bedrock = "bedrock-converse-stream";
        let filtered = Some("content_filtered");
        let tally = TokenUsage::from_wire(&serde_json::json!({
            "input": 12, "output": 7, "cache_read": 4, "cache_write": 0
        }))
        .unwrap();
        for (api, reason, raw, text, reported) in [
            (bedrock, "error", filtered, told, true),
            (
                "openai-responses",
                "error",
                Some("incomplete.content_filter"),
                "Response incomplete: content_filter",
                true,
            ),
            (
                "anthropic-messages",
                "error",
                Some("refusal"),
                "The model refused to complete the request",
                false,
            ),
            (bedrock, "error", None, told, false),
            (bedrock, "error", Some("end_turn"), told, false),
            (bedrock, "error", filtered, "socket hang up", false),
            (bedrock, "aborted", filtered, told, false),
        ] {
            let message = serde_json::json!({
                "role": "assistant",
                "api": api,
                "stopReason": reason,
                "rawStopReason": raw,
                "errorMessage": text,
                "content": [{ "type": "text", "text": "withheld" }],
                "usage": usage
            });
            let (events, terminal) = assistant_message_terminal(&message, 1).unwrap().unwrap();
            let expected = reported.then_some(BackendEvent::ReportedUsage(tally));
            assert_eq!(events, Vec::from_iter(expected), "{reason} {raw:?} {text}");
            assert!(
                matches!(terminal, BackendTerminal::Failed(_)),
                "{terminal:?}"
            );
        }
        // Bedrock's counts come behind its stop: a stream that broke between them has none.
        let message = serde_json::json!({
            "role": "assistant",
            "api": bedrock,
            "stopReason": "error",
            "rawStopReason": "content_filtered",
            "errorMessage": told,
            "content": [],
            "usage": { "input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0 }
        });
        let (events, _) = assistant_message_terminal(&message, 1).unwrap().unwrap();
        assert!(events.is_empty(), "{events:?}");
    }

    /// A Pi 1.8.0 print-mode run records its system message, ends with `agent_settled` after
    /// `agent_end`, and appends an `entry_appended` line when it omits a failed attempt; the
    /// final assistant message still decides the run.
    #[test]
    fn a_pi_1_8_transcript_settles_on_its_final_answer() {
        let usage = r#"{"input":4,"output":1,"cacheRead":0,"cacheWrite":0,"totalTokens":5}"#;
        let answer = format!(
            r#"{{"role":"assistant","content":[{{"type":"text","text":"ok"}}],"provider":"amazon-bedrock","model":"global.anthropic.claude-haiku-5-5","usage":{usage},"stopReason":"stop","timestamp":3}}"#
        );
        let system = r#"{"role":"system","content":"","sections":{"preamble":"p"},"timestamp":1}"#;
        let user = r#"{"role":"user","content":[{"type":"text","text":"q"}],"timestamp":2}"#;
        let transcript = [
            r#"{"type":"session","version":3,"id":"s","timestamp":"t","cwd":"/w"}"#.to_owned(),
            r#"{"type":"agent_start"}"#.to_owned(),
            r#"{"type":"turn_start"}"#.to_owned(),
            format!(r#"{{"type":"message_start","message":{system}}}"#),
            format!(r#"{{"type":"message_end","message":{system}}}"#),
            format!(r#"{{"type":"message_start","message":{user}}}"#),
            format!(r#"{{"type":"message_end","message":{user}}}"#),
            r#"{"type":"entry_appended","entry":{"type":"context_edit","id":"e","parentId":"p","timestamp":"t","targetId":"a","replacement":null}}"#.to_owned(),
            format!(r#"{{"type":"message_end","message":{answer}}}"#),
            format!(r#"{{"type":"turn_end","message":{answer},"toolResults":[]}}"#),
            format!(r#"{{"type":"agent_end","messages":[{system},{user},{answer}]}}"#),
            r#"{"type":"agent_settled","aborted":false}"#.to_owned(),
        ]
        .join("\n");
        let (events, terminal) =
            parse_pi_transcript(transcript.as_bytes()).expect("a Pi 1.8 transcript parses");
        assert_eq!(
            events,
            [
                BackendEvent::ReportedUsage(
                    TokenUsage::from_wire(&serde_json::json!({
                        "input": 4, "output": 1, "cache_read": 0, "cache_write": 0
                    }))
                    .unwrap()
                ),
                BackendEvent::AnsweringModel {
                    model: "global.anthropic.claude-haiku-5-5".to_owned(),
                },
                BackendEvent::AssistantText {
                    text: "ok".to_owned(),
                    finish_reason: None,
                },
            ]
        );
        assert_eq!(
            terminal,
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed,
            }
        );
        assert!(pi_line_discardable(
            br#"{"type":"agent_settled","aborted":false}"#
        ));
        assert_eq!(
            pi_terminal_probe(transcript.as_bytes()),
            pi_terminal_probe(transcript.rsplit_once('\n').unwrap().0.as_bytes())
        );
    }

    fn errored(text: &str) -> String {
        format!(
            r#"{{"role":"assistant","content":[],"stopReason":"error","errorMessage":"{text}","timestamp":1}}"#
        )
    }

    /// Pi 1.8.0's order for a length stop whose compaction the payload hook cancels, as a run
    /// of `pi --print --mode json` with the hook printed it: `agent_end`, `entry_appended`,
    /// `compaction_start`, an aborted `compaction_end`, and `agent_settled`. The three summary
    /// retry lines are literals of the tolerated vocabulary, which a cancelled compaction does
    /// not write. The length answer stands after all of them.
    #[test]
    fn a_cancelled_length_recovery_keeps_the_length_answer() {
        let answer = r#"{"role":"assistant","content":[{"type":"text","text":"Rivers carve"}],"stopReason":"length","timestamp":1}"#;
        let transcript = [
            r#"{"type":"agent_start"}"#.to_owned(),
            format!(r#"{{"type":"message_end","message":{answer}}}"#),
            format!(r#"{{"type":"agent_end","messages":[{answer}]}}"#),
            r#"{"type":"entry_appended","entry":{"type":"context_edit","id":"e","parentId":"p","timestamp":"t","targetId":"a","replacement":null}}"#.to_owned(),
            r#"{"type":"compaction_start","reason":"overflow"}"#.to_owned(),
            r#"{"type":"summarization_retry_scheduled","attempt":1,"maxAttempts":3,"delayMs":10,"errorMessage":"overloaded"}"#.to_owned(),
            r#"{"type":"summarization_retry_attempt_start","source":"compaction","reason":"overflow"}"#.to_owned(),
            r#"{"type":"summarization_retry_finished"}"#.to_owned(),
            r#"{"type":"compaction_end","reason":"overflow","aborted":true,"willRetry":false}"#.to_owned(),
            r#"{"type":"agent_settled","aborted":false}"#.to_owned(),
        ]
        .join("\n");
        let (events, terminal) = parse_pi_transcript(transcript.as_bytes()).expect("parses");
        assert_eq!(
            events,
            [BackendEvent::AssistantText {
                text: "Rivers carve".to_owned(),
                finish_reason: Some(FinishReason::Length),
            }]
        );
        assert_eq!(
            terminal,
            BackendTerminal::Completed {
                finish_reason: FinishReason::Length,
            }
        );
        for line in transcript.lines().skip(3) {
            assert!(pi_line_discardable(line.as_bytes()), "{line}");
            assert_eq!(
                pi_line_probe_signal(line.as_bytes()),
                ProbeSignal::Quiet,
                "{line}"
            );
        }
    }

    /// Pi writes `auto_retry_end` after the exhausted run's `agent_end`, so the last attempt's
    /// provider failure decides the run; `auto_retry_start` still clears a superseded attempt.
    #[test]
    fn an_exhausted_retry_reports_the_last_attempts_failure() {
        for (first, last, class, retry_after) in [
            (
                "ThrottlingException: rate limit, retry after 7 seconds",
                "ThrottlingException: rate limit, retry after 9 seconds",
                ErrorClass::Transient,
                Some(9),
            ),
            (
                "ThrottlingException: rate limit",
                "401 unauthorized",
                ErrorClass::AuthRequired,
                None,
            ),
        ] {
            let transcript = [
                r#"{"type":"agent_start"}"#.to_owned(),
                format!(r#"{{"type":"message_end","message":{}}}"#, errored(first)),
                r#"{"type":"auto_retry_start","attempt":1,"maxAttempts":1,"delayMs":10,"errorMessage":"e"}"#.to_owned(),
                format!(r#"{{"type":"message_end","message":{}}}"#, errored(last)),
                format!(r#"{{"type":"agent_end","messages":[{}]}}"#, errored(last)),
                r#"{"type":"auto_retry_end","success":false,"attempt":1,"finalError":"e"}"#.to_owned(),
                r#"{"type":"agent_settled","aborted":false}"#.to_owned(),
            ]
            .join("\n");
            let (events, terminal) = parse_pi_transcript(transcript.as_bytes()).expect(last);
            assert!(events.is_empty(), "{events:?}");
            let BackendTerminal::Failed(error) = terminal else {
                panic!("{last}: {terminal:?}");
            };
            assert_eq!(
                (error.class, error.retry_after_secs),
                (class, retry_after),
                "{last}"
            );
        }
        // A successful retry writes `auto_retry_end` after its winning message; that message
        // decides, and the retry's end does not revoke the drain the answer armed.
        let won = r#"{"role":"assistant","content":[{"type":"text","text":"won"}],"stopReason":"stop","timestamp":2}"#;
        let end = r#"{"type":"auto_retry_end","success":true,"attempt":1}"#;
        let transcript = [
            format!(r#"{{"type":"message_end","message":{}}}"#, errored("overloaded")),
            r#"{"type":"auto_retry_start","attempt":1,"maxAttempts":3,"delayMs":10,"errorMessage":"e"}"#.to_owned(),
            format!(r#"{{"type":"message_end","message":{won}}}"#),
            end.to_owned(),
            format!(r#"{{"type":"agent_end","messages":[{won}]}}"#),
        ]
        .join("\n");
        let won_events = [BackendEvent::AssistantText {
            text: "won".to_owned(),
            finish_reason: None,
        }];
        let completed = BackendTerminal::Completed {
            finish_reason: FinishReason::Completed,
        };
        let (events, terminal) = parse_pi_transcript(transcript.as_bytes()).expect("parses");
        assert_eq!(
            (events.as_slice(), &terminal),
            (won_events.as_slice(), &completed)
        );
        // Without the later `agent_end`, only the winning `message_end` can decide, so a retry's
        // end that cleared it would leave no terminal.
        let cut = transcript.rsplit_once('\n').unwrap().0;
        assert!(cut.ends_with(end));
        let (events, terminal) = parse_pi_transcript(cut.as_bytes()).expect("parses");
        assert_eq!(
            (events.as_slice(), &terminal),
            (won_events.as_slice(), &completed)
        );
        assert_eq!(pi_line_probe_signal(end.as_bytes()), ProbeSignal::Quiet);
    }

    /// A run whose first request got an answer that Pi sends again reports the tokens of the last request alone, or none.
    /// Rejects a sum of the two and the first request's counts beside the second's end. The cut first answer reports
    /// tokens where it stands alone.
    #[test]
    fn a_request_sent_again_reports_the_last_ones_tokens_or_none() {
        let message = |stop: &str, text: &str, input: u64, output: u64| {
            format!(
                r#"{{"role":"assistant","content":[{{"type":"text","text":"{text}"}}],"stopReason":"{stop}","errorMessage":"overloaded","usage":{{"input":{input},"output":{output},"cacheRead":0,"cacheWrite":0}},"timestamp":1}}"#
            )
        };
        let tally = |input: u64, output: u64| {
            let counts = serde_json::json!({
                "input": input, "output": output, "cache_read": 0, "cache_write": 0
            });
            TokenUsage::from_wire(&counts).unwrap()
        };
        let end = |message: &str| format!(r#"{{"type":"message_end","message":{message}}}"#);
        let retry = r#"{"type":"auto_retry_start","attempt":1,"maxAttempts":1,"delayMs":10,"errorMessage":"e"}"#;
        let tallies = |lines: &[String]| -> Vec<TokenUsage> {
            let (events, _) = parse_pi_transcript(lines.join("\n").as_bytes()).expect("parses");
            events
                .iter()
                .filter_map(|event| match event {
                    BackendEvent::ReportedUsage(tally) => Some(*tally),
                    _ => None,
                })
                .collect()
        };
        let cut = message("length", "cut", 31, 17);
        assert_eq!(tallies(&[end(&cut)]), [tally(31, 17)]);
        for first in [cut, message("error", "cut", 31, 17)] {
            for (last, reported) in [
                (message("stop", "won", 12, 5), Some(tally(12, 5))),
                (message("stop", "won", 0, 0), None),
                (message("error", "cut", 12, 5), None),
            ] {
                let agent_end = format!(r#"{{"type":"agent_end","messages":[{last}]}}"#);
                let run = [end(&first), retry.to_owned(), end(&last), agent_end];
                assert_eq!(tallies(&run), Vec::from_iter(reported), "{first} {last}");
            }
        }
    }

    /// A producer holds an answer to the model its request named, so a completed answer carries the model id its message reports, ahead of the text.
    #[test]
    fn a_completed_answer_names_the_model_its_message_reports() {
        let line = |model: serde_json::Value| {
            serde_json::json!({
                "type": "message_end",
                "message": {
                    "role": "assistant",
                    "stopReason": "stop",
                    "model": model,
                    "content": [{"type": "text", "text": "answer"}],
                },
            })
            .to_string()
        };
        let text = BackendEvent::AssistantText {
            text: "answer".to_owned(),
            finish_reason: None,
        };
        let (events, terminal) = parse_pi_transcript(line("prov-model-1".into()).as_bytes())
            .expect("a clean transcript");
        assert_eq!(
            events,
            [
                BackendEvent::AnsweringModel {
                    model: "prov-model-1".to_owned(),
                },
                text.clone(),
            ]
        );
        assert_eq!(
            terminal,
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed,
            }
        );
        // An id of exactly the bound is published.
        let longest = "m".repeat(protocol::MAX_ANSWERING_MODEL_BYTES);
        let (events, _) = parse_pi_transcript(line(longest.clone().into()).as_bytes())
            .expect("a clean transcript");
        assert_eq!(
            events,
            [
                BackendEvent::AnsweringModel { model: longest },
                text.clone()
            ]
        );
        // A message that reports no usable id publishes its text alone; the producer decides what an unnamed answer is worth.
        for unnamed in [
            serde_json::Value::Null,
            "".into(),
            "m".repeat(protocol::MAX_ANSWERING_MODEL_BYTES + 1).into(),
        ] {
            let (events, _) =
                parse_pi_transcript(line(unnamed).as_bytes()).expect("a clean transcript");
            assert_eq!(events, std::slice::from_ref(&text));
        }
        // Pi stores the requested model id in `model` and a differing provider-reported id in `responseModel`. A nonempty `responseModel` string names the answer up to `protocol::MAX_ANSWERING_MODEL_BYTES` bytes; a longer string leaves the answer unnamed. The parser falls back to `model` when `responseModel` is absent, empty, or not a string.
        let reported = |response_model: serde_json::Value| {
            let line = serde_json::json!({
                "type": "message_end",
                "message": {
                    "role": "assistant",
                    "stopReason": "stop",
                    "model": "requested",
                    "responseModel": response_model,
                    "content": [{"type": "text", "text": "answer"}],
                },
            })
            .to_string();
            parse_pi_transcript(line.as_bytes())
                .expect("a clean transcript")
                .0
        };
        let named = |model: &str| {
            vec![
                BackendEvent::AnsweringModel {
                    model: model.to_owned(),
                },
                text.clone(),
            ]
        };
        let longest = "r".repeat(protocol::MAX_ANSWERING_MODEL_BYTES);
        assert_eq!(reported("other".into()), named("other"));
        assert_eq!(reported(longest.clone().into()), named(&longest));
        assert_eq!(
            reported("r".repeat(protocol::MAX_ANSWERING_MODEL_BYTES + 1).into()),
            std::slice::from_ref(&text)
        );
        for absent in [serde_json::Value::Null, "".into(), 7.into()] {
            assert_eq!(reported(absent), named("requested"));
        }
    }

    /// A response the provider completed under its own stop, with no answer, is reported as a provider stop in each spelling Pi gives it; a provider error of another kind keeps the plain error message.
    #[test]
    fn a_response_the_provider_stopped_is_reported_as_a_provider_stop() {
        let terminal = |error_message: &str| {
            let message = serde_json::json!({
                "role": "assistant",
                "stopReason": "error",
                "errorMessage": error_message,
                "content": [],
            });
            let Some((events, BackendTerminal::Failed(error))) =
                assistant_message_terminal(&message, 1).expect("a known stop reason")
            else {
                panic!("expected a failed terminal");
            };
            assert!(events.is_empty());
            error
        };
        for (stopped, by_a_filter) in [
            ("Provider stopped with: content_filtered", true),
            ("Provider stopped with: guardrail_intervened", true),
            ("Provider stopped with: sensitive", true),
            ("Provider stopped with: IMAGE_PROHIBITED_CONTENT", true),
            ("Provider finish_reason: content_filter", true),
            ("Response incomplete: content_filter", true),
            ("The model refused to complete the request", true),
            ("Google prompt blocked: SAFETY", true),
            ("Google prompt blocked: BLOCKLIST. No credential.", true),
            // A second try can pass each of these.
            ("Provider stopped with: malformed_model_output", false),
            ("Provider stopped with: OTHER", false),
            ("Provider stopped with: IMAGE_OTHER", false),
            ("An unknown error occurred", false),
        ] {
            let error = terminal(stopped);
            assert_eq!(error.class, ErrorClass::Permanent, "{stopped}");
            assert!(backend::is_provider_stop(&error.message), "{stopped}");
            assert_eq!(
                backend::is_content_filter(&error.message),
                by_a_filter,
                "{stopped}"
            );
            assert!(backend::is_provider_answer(&error.message), "{stopped}");
            assert!(!backend::is_provider_reported_failure(&error.message));
        }
        // Claude's own explanation is Pi's error text, and can name what another class of failure is known by.
        let explained = |raw: &str, text: &str| {
            let message = serde_json::json!({
                "role": "assistant",
                "stopReason": "error",
                "rawStopReason": raw,
                "errorMessage": text,
                "content": [],
            });
            match assistant_message_terminal(&message, 1).expect("a known stop reason") {
                Some((_, BackendTerminal::Failed(error))) => error,
                other => panic!("expected a failed terminal, got {other:?}"),
            }
        };
        let text = "This request asks for a credential.";
        for raw in [
            "refusal",
            "incomplete.content_filter",
            "content_filter.refusal",
            "RECITATION",
        ] {
            let error = explained(raw, text);
            assert!(backend::is_content_filter(&error.message), "{raw}");
            assert_eq!(error.class, ErrorClass::Permanent, "{raw}");
            // The stop's word came, and then the connection broke off: the stop is the end.
            let lost = explained(raw, "Anthropic stream ended before message_stop");
            assert_eq!(lost, error, "{raw}");
        }
        for raw in ["other", "incomplete.other", "failed", "content_filters"] {
            assert_eq!(
                explained(raw, text).class,
                ErrorClass::AuthRequired,
                "{raw}"
            );
        }
        // These can be about the content, and no word of theirs is known for the filter's stop. Behind a 401 or a 403 a policy alone is a fault of the key or the account, and a word of the content itself is a doubt as behind each other status.
        for doubted in [
            "400: Made up: against the policy. Please try again with another prompt.",
            "403: Made up: your input was flagged",
            "403: Made up: your request was rejected: content policy violation",
            r#"400 {"type":"error","error":{"message":"Made up: blocked"}}"#,
            "OpenAI API error (400): Made up: blocked",
            r#"{"error":{"message":"Made up: blocked"}}"#,
            "Error Code made_up: Made up: blocked",
            "ValidationException: Made up: blocked",
            "Validation error: Made up: blocked",
        ] {
            let error = terminal(doubted);
            assert_eq!(error.class, ErrorClass::Permanent, "{doubted}");
            assert!(backend::is_content_doubt(&error.message), "{doubted}");
            assert!(!backend::is_provider_stop(&error.message), "{doubted}");
            assert!(backend::is_provider_answer(&error.message), "{doubted}");
        }
        // Pi writes the same prefixes for a failure a second request can pass, and other texts only resemble the fixed ones.
        for other in [
            "Google prompt blocked: OTHER",
            "Google prompt blocked: unknown reason",
            "model not found: prov/typo",
            "429 rate limit exceeded",
            "Provider finish_reason: some_new_reason",
            "Provider stopped with: error (server error)",
            "Provider stopped with: ",
            "An unknown error occurred while connecting",
            // Pi can have these words by itself, so they are no doubt.
            "upstream: Provider stopped with: content_filtered",
            "The model refused to complete the request for policy reasons",
            "undefined is not an object (evaluating 'messages.filter')",
            // A refusal in the provider's own words keeps the plain error message.
            "I cannot help with this request.",
        ] {
            let error = terminal(other);
            assert!(!backend::is_provider_stop(&error.message), "{other}");
            assert!(!backend::is_content_doubt(&error.message), "{other}");
            assert!(backend::is_provider_answer(&error.message), "{other}");
        }
        // Pi's own names for a failure that the same request can pass.
        let malformed = terminal("Provider stopped with: MALFORMED_RESPONSE");
        assert_eq!(malformed.class, ErrorClass::Transient);
        assert_eq!(malformed.message, backend::PI_PROVIDER_ERROR_MESSAGE);
        assert!(!backend::is_provider_stop(&malformed.message));
        // Bedrock's words for a request that a wrong clock signed, with and without the status that would name the credential.
        for refused in [
            "InvalidSignatureException: Signature expired: 20260101T000000Z is now earlier than 20260101T000500Z",
            "InvalidSignatureException: 403: Signature not yet current: 20260101T001000Z is still later than 20260101T000500Z",
        ] {
            let error = terminal(refused);
            assert_eq!(error.class, ErrorClass::Permanent, "{refused}");
            assert!(
                error.message.contains("clock of this computer"),
                "{refused}"
            );
            assert!(!backend::is_provider_answer(&error.message), "{refused}");
        }
        // The same exception for a wrong key says nothing of the clock.
        let wrong_key = terminal(
            "InvalidSignatureException: The request signature we calculated does not match",
        );
        assert_eq!(wrong_key.message, backend::PI_PROVIDER_ERROR_MESSAGE);
        for lost in [
            "Connection error.",
            "fetch failed",
            "terminated",
            "read ECONNRESET",
            "write EPIPE",
            "Connection closed.",
            "Stream closed with error code NGHTTP2_INTERNAL_ERROR",
            "The pending stream has been canceled (caused by: )",
            "http2 request did not get a response",
            "other side closed",
            "Provider finish_reason: network_error",
            // What each provider of Pi 1.10.0 writes where its stream ends early.
            "Anthropic stream ended before message_stop",
            "Anthropic stream ended without a stop reason",
            "Azure OpenAI Responses stream ended without a stop reason",
            "Bedrock stream ended without a stop reason",
            "Google stream ended without a finish reason after receiving 3 chunks",
            "Google stream ended before interaction.completed",
            "Google Vertex stream ended without a finish reason after receiving 1 chunk",
            "Mistral stream ended without a finish reason",
            "Codex stream ended without a stop reason",
            "WebSocket stream closed before response.completed",
            "WebSocket closed",
            "Stream ended without finish_reason",
            "OpenAI Responses stream ended before a terminal response event",
            "OpenAI Responses stream ended without a stop reason",
            "openai stream ended without a terminal event",
        ] {
            let error = terminal(lost);
            assert_eq!(error.class, ErrorClass::Permanent, "{lost}");
            assert_eq!(
                error.message, "pi connection to the provider failed or broke off",
                "{lost}"
            );
            assert!(!backend::is_provider_answer(&error.message), "{lost}");
        }
        // Pi puts the deepest cause behind its client's own words.
        for unreached in [
            "Connection error.: getaddrinfo ENOTFOUND api.example.com",
            "Connection error.: getaddrinfo EAI_AGAIN api.example.com",
            "connect ECONNREFUSED 127.0.0.1:9",
            "connect ETIMEDOUT 203.0.113.1:443",
        ] {
            let error = terminal(unreached);
            assert_eq!(error.message, "pi could not reach the provider");
            assert!(backend::is_provider_unreached(&error.message));
            assert!(!backend::is_provider_answer(&error.message));
        }
        for answered in [
            "Your account was terminated",
            "ResourceNotFoundException: 404: made-up model text",
            "Unknown: UnknownError: no",
            "Interaction ended with status failed",
        ] {
            assert!(
                backend::is_provider_answer(&terminal(answered).message),
                "{answered}"
            );
        }
        // Pi's Bedrock client drops the status of an answer without a body, so nobody knows whether it was a refusal.
        let unexplained = terminal("Unknown: UnknownError");
        assert_eq!(unexplained.class, ErrorClass::Permanent);
        assert!(!backend::is_provider_answer(&unexplained.message));
        assert!(backend::is_provider_stop(&format!(
            "{}; additionally cleanup failed",
            backend::PI_PROVIDER_STOP_MESSAGE
        )));
        assert!(!backend::is_provider_stop(&format!(
            "{} later",
            backend::PI_PROVIDER_STOP_MESSAGE
        )));
    }

    /// The emitted message drops `errorMessage`, so a content refusal and a model the provider does not know arrive as the same string; neither can count against the chunk.
    #[test]
    fn a_pi_error_stop_is_not_a_content_rejection() {
        for (stop_reason, error_message) in [
            ("error", "Output blocked by content filtering policy"),
            ("error", "model not found: prov/typo"),
            ("aborted", "Output blocked by content filtering policy"),
        ] {
            let message = serde_json::json!({
                "role": "assistant",
                "stopReason": stop_reason,
                "errorMessage": error_message,
                "content": [],
            });
            let Some((_, BackendTerminal::Failed(error))) =
                assistant_message_terminal(&message, 1).expect("a known stop reason")
            else {
                panic!("expected a failed terminal for {stop_reason}");
            };
            assert_eq!(error.class, ErrorClass::Permanent);
            assert!(
                !backend::is_provider_reported_failure(&error.message),
                "{}",
                error.message
            );
        }
    }

    /// The user changes the names of the configuration more often than the record has places. The latest one is held each
    /// time, with the model that Pi would have used, and a name that stands there already empties nothing.
    #[test]
    fn a_name_refused_behind_a_full_record_is_held() {
        let refused = RefusedModels::default();
        let name = |index: usize| format!("openai/gpt-{index}");
        for index in 0..MAX_REFUSED_MODELS {
            refused.record(&name(index), "openai/other");
        }
        refused.record(&name(0), "openai/another");
        assert_eq!(
            refused.taken_for(&name(0)).as_deref(),
            Some("openai/another")
        );
        assert_eq!(refused.taken_for(&name(1)).as_deref(), Some("openai/other"));

        let latest = name(MAX_REFUSED_MODELS);
        refused.record(&latest, "openai/other");
        assert_eq!(refused.taken_for(&latest).as_deref(), Some("openai/other"));
        assert_eq!(refused.taken_for(&name(1)), None, "the record began anew");
        refused.record(&name(1), "openai/other");
        assert!(refused.taken_for(&name(1)).is_some() && refused.taken_for(&latest).is_some());
    }
}
