//! (R3, R28).
//!

pub mod aws_helper;
pub mod aws_profile;
pub mod aws_refresh;
pub mod aws_source;
pub mod aws_transaction;
pub mod backend;
pub mod bedrock;
pub mod breaker;
pub mod config;
pub mod network;
pub mod opencode;
pub mod pi;
pub mod protocol;
pub mod provider_address;
pub mod source_claim;
pub mod source_health;
pub mod subprocess;
pub mod supervisor;
pub mod usage;

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use crate::composite::{CompositeComponent, SecondaryComponent, ShutdownError};
use crate::handler::{
    AddressDifference, AddressDifferences, BindOutcome, CredentialDifference,
    CredentialDifferences, HealthReport, HealthStatus, InitError, ManifestSnapshot, RequestCtx,
    RequestOutcome, ResourceDeclaration, RouteClass, RouteDifferences, RouteHandle, RouteIdentity,
    RunnerQuestion,
};

use aws_refresh::SourceOwner;
use aws_source::AwsProfileSource;
use backend::{Harness, LlmExecutionBackend};
use bedrock::BedrockEndpoint;
use network::NetworkSettings;
use protocol::{Request, RequestError};
use source_claim::ClaimKey;
use source_health::{SourceHealthCell, SourceKind, SourceObservation, SourceState};
use subprocess::EnvSnapshot;
use subprocess::group_registry::StateRoot;
use supervisor::{SessionKey, Supervisor};

pub const MODEL_EXECUTION_MODULE_ID: &str = "model_execution";

pub struct ModelExecutionComponent {
    supervisor: Arc<Supervisor>,
    /// Each route handle maps to the session key validated at bind time.
    /// The map resolves body-less `subscribe` and `delete` requests to their session scope.
    routes: Arc<Mutex<HashMap<RouteHandle, SessionKey>>>,
    route_shown: Arc<Mutex<HashMap<RouteHandle, RouteShown>>>,
    credential_verifier: Option<Arc<CredentialVerifier>>,
    first_shown: Mutex<FirstShown>,
    /// See [`Self::taking_moved_claims`].
    takes_moved_claims: bool,
    source_health: SourceHealthCell,
    /// The selected profile source's owner, closed and joined with the runs at shutdown.
    aws_owner: Option<SourceOwner>,
    /// Whether the host was started without a credential for a model.
    is_keyless: bool,
    /// [`BedrockEndpoint::shown`] of the address the Pi children get.
    bedrock_endpoint: Option<String>,
    /// The settings whose [`NetworkSettings::report`] the health shows. Two empty members mean a
    /// start without settings. `None` means the component was built without them, and the report is
    /// `null`.
    network: Option<Arc<NetworkSettings>>,
    /// The same root the backends write crash-ownership records to; `initialize` sweeps it.
    state_root: StateRoot,
    /// The startup sweep, which outlives an `initialize` that is dropped; `shutdown` joins it once `initialize` has ended. The blocking job holds the tracker's token, so a runtime that shuts down does not end that wait under a running sweep.
    sweeps: tokio_util::task::TaskTracker,
}

/// The expected claim, or the subreason that refuses it, for each provider in
/// [`EnvSnapshot::SUPPORTED_PROVIDERS`] order.
type ProviderClaims = [Result<String, &'static str>; EnvSnapshot::SUPPORTED_PROVIDERS.len()];

struct ClaimTable {
    opencode: ProviderClaims,
    pi: ProviderClaims,
}

impl ClaimTable {
    fn row(&self, harness: Harness) -> &ProviderClaims {
        match harness {
            Harness::OpenCode => &self.opencode,
            Harness::Pi => &self.pi,
        }
    }
}

/// What an open route showed of its harness, kept for its model calls.
#[derive(Clone, Default)]
struct RouteShown {
    claims: BTreeMap<String, String>,
    /// The providers of which it states an address, and whether that is [`provider_address::NOT_MOVED`]. The host calls no
    /// provider at another one, so it keeps none of a route.
    stated: BTreeMap<String, bool>,
}

/// What the first accepted routes of each harness showed for each provider, kept in memory for as long as the host runs.
/// Both members stand under one lock, so of two first routes at once the one whose claim takes its place also states the
/// address.
#[derive(Default)]
struct FirstShown {
    /// The first claim for a provider that the host holds no credential for. It stands in the place of the host's own,
    /// so two routes with different credentials are told apart there as well.
    claims: HashMap<(Harness, &'static str), String>,
    /// The first entry of `identity.provider_addresses` that came under the host's own claim, or under the one that
    /// stands in its place. That claim can come ahead of it, on a route that states nothing.
    addresses: HashMap<(Harness, &'static str), String>,
}

impl FirstShown {
    /// Whether the claim in `presented` for `provider` is the first one, which it is where none came before.
    fn is_first_claim(
        &mut self,
        harness: Harness,
        provider: &'static str,
        presented: &BTreeMap<String, String>,
    ) -> bool {
        let Some(claim) = presented.get(provider) else {
            return false;
        };
        let first = self
            .claims
            .entry((harness, provider))
            .or_insert_with(|| claim.clone());
        source_claim::presented_claim_matches(first, presented, provider)
    }

    /// Whether the host keeps another address than `entry`, which it keeps itself where it has none and `can_be_first`.
    fn keeps_another_address(
        &mut self,
        harness: Harness,
        provider: &'static str,
        entry: &str,
        can_be_first: bool,
    ) -> bool {
        let place = (harness, provider);
        if can_be_first {
            self.addresses
                .entry(place)
                .or_insert_with(|| entry.to_owned());
        }
        self.addresses.get(&place).is_some_and(|kept| kept != entry)
    }

    fn keeps_not_moved(&self, harness: Harness, provider: &'static str) -> bool {
        self.addresses
            .get(&(harness, provider))
            .is_some_and(|kept| kept == provider_address::NOT_MOVED)
    }

    /// The kept addresses as [`provider_address::shown`] has them, by harness and provider.
    fn shown_addresses(&self) -> serde_json::Value {
        let mut shown = serde_json::json!({});
        for ((harness, provider), entry) in &self.addresses {
            shown[harness.as_str()][provider] = provider_address::shown(entry).into();
        }
        shown
    }
}

/// Whether `presented` has [`source_claim::MOVED_CLAIM`] for `provider`.
fn is_moved(presented: &BTreeMap<String, String>, provider: &str) -> bool {
    presented
        .get(provider)
        .is_some_and(|claim| claim == source_claim::MOVED_CLAIM)
}

struct CredentialVerifier {
    env: EnvSnapshot,
    aws_source: Option<AwsProfileSource>,
    /// See [`ModelExecutionComponent::taking_moved_claims`].
    takes_moved_claims: bool,
    /// The verifier caches claims under the first installed connection key; `env` and
    /// `aws_source` stay fixed for its lifetime.
    claims: OnceLock<ClaimTable>,
}

impl CredentialVerifier {
    fn install(&self, connection_key: &[u8; 32]) {
        self.claims.get_or_init(|| {
            let key = ClaimKey::new(connection_key);
            let derive = |harness: Harness| {
                EnvSnapshot::SUPPORTED_PROVIDERS.map(|provider| {
                    self.env
                        .source_claim_under(
                            &key,
                            harness.as_str(),
                            provider,
                            self.aws_source.as_ref(),
                        )
                        .map_err(|error| error.subreason())
                })
            };
            ClaimTable {
                opencode: derive(Harness::OpenCode),
                pi: derive(Harness::Pi),
            }
        });
    }

    /// Whether the claim in `presented` for `provider` is `held`, the host's own.
    fn holds(&self, held: &str, presented: &BTreeMap<String, String>, provider: &str) -> bool {
        source_claim::presented_claim_matches(held, presented, provider)
            || (self.takes_moved_claims && is_moved(presented, provider))
    }

    /// `None` before the connection key is installed, and so before any route binds.
    fn differences(
        &self,
        harness: Harness,
        presented: &BTreeMap<String, String>,
    ) -> Option<CredentialDifferences> {
        let held = self.claims.get()?.row(harness);
        let difference = |(provider, held): (&'static str, &Result<String, &'static str>)| {
            let difference = match (held, presented.contains_key(provider)) {
                (Ok(_), false) => CredentialDifference::AbsentOnRoute,
                (Err(_), true) => CredentialDifference::AbsentOnHost,
                (Ok(held), true) if !self.holds(held, presented, provider) => {
                    CredentialDifference::Differs
                }
                _ => return None,
            };
            Some((provider, difference))
        };
        Some(
            EnvSnapshot::SUPPORTED_PROVIDERS
                .into_iter()
                .zip(held)
                .filter_map(difference)
                .collect(),
        )
    }

    /// The provider that a call for `provider` goes to, where the route's claim for it is the host's own.
    fn verify(
        &self,
        harness: Harness,
        provider: &str,
        presented: &BTreeMap<String, String>,
    ) -> Result<&'static str, &'static str> {
        let claims = self.claims.get().ok_or("credential_snapshot_mismatch")?;
        let canonical = subprocess::canonical_provider(harness.as_str(), provider)
            .map_err(|error| error.subreason())?;
        let slot = EnvSnapshot::SUPPORTED_PROVIDERS
            .iter()
            .position(|supported| *supported == canonical)
            .ok_or("provider_unsupported")?;
        let expected = claims.row(harness)[slot]
            .as_deref()
            .map_err(|reason| *reason)?;
        if self.holds(expected, presented, canonical) {
            Ok(canonical)
        } else {
            Err("credential_snapshot_mismatch")
        }
    }
}

impl ModelExecutionComponent {
    pub fn new(backend: Arc<dyn LlmExecutionBackend>, state_root: StateRoot) -> Self {
        Self {
            supervisor: Arc::new(Supervisor::new(backend)),
            routes: Arc::new(Mutex::new(HashMap::new())),
            route_shown: Arc::new(Mutex::new(HashMap::new())),
            credential_verifier: None,
            first_shown: Mutex::default(),
            takes_moved_claims: false,
            source_health: SourceHealthCell::new(SourceObservation::unknown(SourceKind::None)),
            aws_owner: None,
            is_keyless: false,
            bedrock_endpoint: None,
            network: None,
            state_root,
            sweeps: tokio_util::task::TaskTracker::new(),
        }
    }

    /// Says that the host was started without a credential, so each model call ends as `credential_missing` and the
    /// health reports no harness as ready.
    #[must_use]
    pub fn without_credentials(mut self) -> Self {
        self.is_keyless = true;
        self
    }

    /// A profile source installs the verifier when `env` is empty.
    ///
    /// The backend runs behind [`breaker::ProviderBreakerBackend`]: a host with a credential reaches a provider, and a
    /// provider that refuses one run is not asked again by the next one until the breaker's pause has passed.
    pub fn new_with_credentials(
        backend: Arc<dyn LlmExecutionBackend>,
        env: EnvSnapshot,
        aws_source: Option<AwsProfileSource>,
        state_root: StateRoot,
    ) -> Self {
        let initial = initial_source_health(&env, aws_source.is_some());
        let backend: Arc<dyn LlmExecutionBackend> =
            Arc::new(breaker::ProviderBreakerBackend::new(backend));
        Self {
            supervisor: Arc::new(Supervisor::new(backend)),
            routes: Arc::new(Mutex::new(HashMap::new())),
            route_shown: Arc::new(Mutex::new(HashMap::new())),
            source_health: SourceHealthCell::new(initial),
            credential_verifier: Some(Arc::new(CredentialVerifier {
                env,
                aws_source,
                takes_moved_claims: false,
                claims: OnceLock::new(),
            })),
            first_shown: Mutex::default(),
            takes_moved_claims: false,
            aws_owner: None,
            is_keyless: false,
            bedrock_endpoint: None,
            network: None,
            state_root,
            sweeps: tokio_util::task::TaskTracker::new(),
        }
    }

    /// Takes `source_claim::MOVED_CLAIM` for a credential like another, and for the host's own where the host has one, and
    /// has no word for the address of a provider that a route claims so and states no entry for.
    /// It is for a test whose harness and host both call the test's own peers. A session of a harness that calls a
    /// provider elsewhere differs from every other host, so that host calls no model for it and keeps none of its text
    /// for one.
    #[must_use]
    pub fn taking_moved_claims(mut self) -> Self {
        self.takes_moved_claims = true;
        if let Some(verifier) = self.credential_verifier.as_mut().and_then(Arc::get_mut) {
            verifier.takes_moved_claims = true;
        }
        self
    }

    /// Reports in this component's health where the Pi children's Bedrock calls go.
    #[must_use]
    pub fn with_bedrock_endpoint(mut self, endpoint: Option<&BedrockEndpoint>) -> Self {
        self.bedrock_endpoint = endpoint.map(BedrockEndpoint::shown);
        self
    }

    /// Reports by name which of `settings` the children get.
    #[must_use]
    pub fn with_network(mut self, settings: Arc<NetworkSettings>) -> Self {
        self.network = Some(settings);
        self
    }

    /// Reports a profile source owner's observation as this component's source health and
    /// joins the owner's refresh at shutdown.
    #[must_use]
    pub fn with_source_owner(mut self, owner: Option<SourceOwner>) -> Self {
        if let Some(owner) = &owner {
            self.source_health = owner.health();
        }
        self.aws_owner = owner;
        self
    }

    pub fn supervisor(&self) -> Arc<Supervisor> {
        Arc::clone(&self.supervisor)
    }

    pub fn source_health(&self) -> SourceHealthCell {
        self.source_health.clone()
    }

    /// Whether the host calls `provider`, whose claim is its own, by what the route showed of the address: only where the
    /// route states that its harness has not moved it and the kept entry says the same. A host of a test that takes moved
    /// claims ([`Self::taking_moved_claims`]) calls it for the zeros without an entry as well.
    fn verify_address(
        &self,
        harness: Harness,
        provider: &'static str,
        shown: &RouteShown,
    ) -> Result<(), &'static str> {
        let first = self.first_shown.lock();
        let first = first.unwrap_or_else(PoisonError::into_inner);
        let agrees = match shown.stated.get(provider) {
            Some(is_not_moved) => *is_not_moved && first.keeps_not_moved(harness, provider),
            None => self.takes_moved_claims && is_moved(&shown.claims, provider),
        };
        agrees.then_some(()).ok_or("provider_address_mismatch")
    }

    fn key_of_route(&self, route: RouteHandle) -> Option<SessionKey> {
        self.routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get(&route)
            .cloned()
    }
}

/// The startup observation: a selected profile is unknown until the refresh owner
/// observes it, and an environment Bedrock row is a usable local row. Both harnesses map
/// Bedrock to the same canonical row, so one probe answers for both.
fn initial_source_health(env: &EnvSnapshot, profile_selected: bool) -> SourceObservation {
    if profile_selected {
        SourceObservation::unknown(SourceKind::Profile)
    } else if env
        .provider_row(Harness::OpenCode.as_str(), source_claim::PROFILE_PROVIDER)
        .is_ok()
    {
        SourceObservation {
            state: SourceState::Ready,
            ..SourceObservation::unknown(SourceKind::Environment)
        }
    } else {
        SourceObservation::unknown(SourceKind::None)
    }
}

fn request_error(error: RequestError) -> RequestOutcome {
    RequestOutcome::error(error.code, error.message)
}

fn app_error(code: &str, message: &str) -> RequestOutcome {
    RequestOutcome::error(code, message)
}

async fn respond(ctx: &RequestCtx, body: Vec<u8>) -> RequestOutcome {
    let Ok(mut output) = ctx.reserve_output(body.len()).await else {
        return app_error("internal_error", "output reservation failed");
    };
    if output.extend_from_slice(&body).is_err() {
        return app_error("internal_error", "output reservation too small");
    }
    RequestOutcome::Response {
        body: output,
        binary: false,
    }
}

impl CompositeComponent for ModelExecutionComponent {
    fn install_connection_key(&self, key: [u8; 32], _daemon_id: [u8; 16]) {
        if let Some(verifier) = &self.credential_verifier {
            verifier.install(&key);
        }
    }

    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: MODEL_EXECUTION_MODULE_ID.to_owned(),
            module_version: env!("CARGO_PKG_VERSION").to_owned(),
            provides: vec![serde_json::json!({"role": "management_surface"})],
            control_ops: Vec::new(),
        }
    }

    fn resources(&self) -> ResourceDeclaration {
        // These constants declare the product contract independently of the supervisor limit.
        ResourceDeclaration {
            reserved_handler_tasks: config::RESERVED_HANDLER_TASKS,
            reserved_pending_requests: config::RESERVED_PENDING_REQUESTS,
            retained_resident_bytes: config::DECLARED_RETAINED_RESIDENT_BYTES,
            general_task_hold_bound: 0,
            route_class: RouteClass::Reserved,
        }
    }

    /// A component without a verifier was started without credentials, so the host lacks every credential that the
    /// route claims. Where the host lacks one and another route of the harness claimed another one first, the route reads
    /// as one that differs from the host. So does one whose harness calls the provider elsewhere, whether the host has a
    /// credential or not, and that claim takes no place of a first one.
    ///
    /// A route's address for a provider is compared with the kept one behind that, whatever the word for its claim is.
    fn route_differences(&self, identity: &RouteIdentity) -> Option<RouteDifferences> {
        let harness = Harness::parse(&identity.harness)?;
        let presented = &identity.credential_fingerprints;
        let mut credentials: CredentialDifferences = match &self.credential_verifier {
            Some(verifier) => verifier.differences(harness, presented)?,
            None => EnvSnapshot::SUPPORTED_PROVIDERS
                .into_iter()
                .filter(|provider| presented.contains_key(*provider))
                .map(|provider| (provider, CredentialDifference::AbsentOnHost))
                .collect(),
        };
        let mut first = self
            .first_shown
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        for (provider, difference) in &mut credentials {
            if *difference == CredentialDifference::AbsentOnHost
                && ((is_moved(presented, provider) && !self.takes_moved_claims)
                    || !first.is_first_claim(harness, provider, presented))
            {
                *difference = CredentialDifference::Differs;
            }
        }
        let mut addresses = AddressDifferences::new();
        for provider in EnvSnapshot::SUPPORTED_PROVIDERS {
            let Some(entry) = identity.provider_addresses.get(provider) else {
                if !(self.takes_moved_claims && is_moved(presented, provider)) {
                    addresses.insert(provider, AddressDifference::AbsentOnRoute);
                }
                continue;
            };
            // Behind the loop above, `AbsentOnHost` is the word for the first claim alone.
            let claims_as_the_host = presented.contains_key(provider)
                && matches!(
                    credentials.get(provider),
                    None | Some(CredentialDifference::AbsentOnHost)
                );
            if first.keeps_another_address(harness, provider, entry, claims_as_the_host) {
                addresses.insert(provider, AddressDifference::Differs);
            }
        }
        Some(RouteDifferences {
            credentials,
            addresses,
        })
    }

    fn harness_unavailable(&self, identity: &RouteIdentity) -> Option<RunnerQuestion> {
        self.supervisor
            .missing_runner(Harness::parse(&identity.harness)?)
    }

    async fn bind(&self, route: RouteHandle, identity: RouteIdentity) -> BindOutcome {
        // Route claims scope runs but grant no authority.
        // Request validation requires only fields needed to construct the supervisor key.
        // Messages carry no authority-bearing values.
        if identity.project_root.as_os_str().is_empty() || !identity.project_root.is_absolute() {
            return BindOutcome::Reject {
                code: "invalid_identity".to_owned(),
                message: "project_root must be a nonempty absolute path".to_owned(),
            };
        }
        if identity.session.is_empty() {
            return BindOutcome::Reject {
                code: "invalid_identity".to_owned(),
                message: "session must be nonempty".to_owned(),
            };
        }
        let Some(harness) = Harness::parse(&identity.harness) else {
            return BindOutcome::Reject {
                code: "invalid_identity".to_owned(),
                message: "harness must be \"opencode\" or \"pi\"".to_owned(),
            };
        };
        let key = SessionKey {
            project_root: identity.project_root,
            harness,
            session: identity.session,
        };
        let entries = identity.provider_addresses.into_iter();
        let shown = RouteShown {
            claims: identity.credential_fingerprints,
            stated: entries
                .map(|(provider, entry)| (provider, entry == provider_address::NOT_MOVED))
                .collect(),
        };
        let mut routes = self
            .routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Binding beyond `MAX_BOUND_ROUTES` retains bytes outside the reservation when the host route limit is higher.
        if routes.len() >= config::MAX_BOUND_ROUTES && !routes.contains_key(&route) {
            return BindOutcome::Reject {
                code: "queue_full".to_owned(),
                message: "model_execution route capacity is exhausted".to_owned(),
            };
        }
        routes.insert(route, key);
        self.route_shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(route, shown);
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        let Some(key) = self.key_of_route(ctx.route) else {
            return app_error(
                "internal_error",
                "route is not bound to a model_execution session",
            );
        };
        // The handler reserves `ctx.body.len() + 512` bytes before parsing so parser allocations count against resident capacity.
        let Some(scratch) = ctx.try_reserve_resident(ctx.body.len() + 512) else {
            return app_error(
                "queue_full",
                "resident capacity for request handling is exhausted",
            );
        };
        let request = match protocol::parse_request(&ctx.body, ctx.binary) {
            Ok(request) => request,
            Err(error) => return request_error(error),
        };
        match request {
            Request::Send(send) => {
                // Outcomes fixed by the session's existing state resolve before any admission gate: a client recovering a lost response, or one that must see `idempotency_conflict`/`session_deleted`, is not masked by a harness that became unavailable after the run started.
                if let Some(outcome) = self.supervisor.existing_session_outcome(&key, &ctx.body) {
                    return match outcome {
                        Ok(run_id) => respond(&ctx, protocol::send_response_body(&run_id)).await,
                        Err(error) => request_error(error),
                    };
                }
                // The handler checks harness availability before credentials because descriptor failures take precedence over credential failures.
                // The probe opens, hashes, and stats closure nodes, so it runs on the blocking pool like the execution-path resolution; a stalled closure store must not occupy runtime workers.
                // It keeps the backend alone: one that outlasts its budget is waited for by nobody, and the supervisor ends ahead of the instance lock.
                let backend = self.supervisor.backend();
                let harness = key.harness;
                // The probe also races request cancellation and a fixed budget so stalled sends cannot pin the reserved handler slots.
                let probe = tokio::select! {
                    biased;
                    () = ctx.cancelled() => {
                        return app_error("cancelled", "the request was cancelled");
                    }
                    probe = tokio::time::timeout(
                        config::AVAILABILITY_PROBE_BUDGET,
                        subprocess::off_runtime(move || backend.unavailable_reason(harness)),
                    ) => probe,
                };
                match probe {
                    Ok(Ok(None)) => {}
                    Ok(Ok(Some(reason))) => return app_error("harness_unavailable", reason),
                    Ok(Err(_)) | Err(_) => {
                        return app_error("harness_unavailable", "closure_unverified");
                    }
                }
                if let Some(verifier) = &self.credential_verifier {
                    let shown = self
                        .route_shown
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .get(&ctx.route)
                        .cloned()
                        .unwrap_or_default();
                    let verified = verifier
                        .verify(key.harness, &send.provider, &shown.claims)
                        .and_then(|provider| self.verify_address(key.harness, provider, &shown));
                    if let Err(reason) = verified {
                        return app_error(protocol::CREDENTIAL_UNAVAILABLE_CODE, reason);
                    }
                }
                match self.supervisor.send(&key, send, &ctx.body) {
                    Ok(run_id) => respond(&ctx, protocol::send_response_body(&run_id)).await,
                    Err(error) => request_error(error),
                }
            }
            Request::Status { run_id } => match self.supervisor.status(&key, &run_id) {
                Ok(state) => respond(&ctx, protocol::status_response_body(&run_id, state)).await,
                Err(error) => request_error(error),
            },
            Request::Cancel { run_id } => match self.supervisor.cancel(&key, &run_id).await {
                Ok(()) => respond(&ctx, protocol::ok_response_body()).await,
                Err(error) => request_error(error),
            },
            Request::Delete => match self.supervisor.delete(&key).await {
                Ok(()) => respond(&ctx, protocol::ok_response_body()).await,
                Err(error) => request_error(error),
            },
            Request::Subscribe => {
                // `Subscribe` carries no parsed payload, and its streaming loop can hold this
                // request open for minutes; releasing the parse reservation here keeps resident
                // capacity scaled to in-flight parses rather than live subscriptions.
                drop(scratch);
                let mut subscription = match self.supervisor.subscribe(&key) {
                    Ok(subscription) => subscription,
                    Err(error) => return request_error(error),
                };
                loop {
                    let unit = tokio::select! {
                        biased;
                        // Cancelling a request drops its `Subscription` without cancelling the run.
                        // Dropping the `Subscription` detaches the waiter without cancelling the run.
                        // continues untouched.
                        () = ctx.cancelled() => break,
                        unit = subscription.next() => unit,
                    };
                    let Some(unit) = unit else { break };
                    let Ok(mut item) = ctx.reserve_output(unit.len()).await else {
                        break;
                    };
                    if item.extend_from_slice(&unit).is_err() {
                        break;
                    }
                    if ctx.stream(item, false).await.is_err() {
                        // Route closure and TCP loss drop the `Subscription` without cancelling the run.
                        break;
                    }
                }
                RequestOutcome::Streamed
            }
        }
    }

    async fn route_gone(&self, route: RouteHandle) {
        // After route shutdown, the handler removes only the identity mapping; dropped `Subscription` waiters do not cancel runs.
        // Runs outlive their routes.
        self.routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&route);
        self.route_shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(&route);
    }

    async fn health(&self) -> HealthReport {
        // The wire contract admits `ready | unavailable`; `unavailable` means no supported harness can run.
        // A harness whose descriptor resolves but whose snapshot holds no usable credential rejects every send at `CredentialVerifier::verify`, so it cannot run either.
        // A closure that stands is not read for this answer. One that does not is opened and hashed, so the questions
        // run on the blocking pool; one that cannot complete reads as unavailable.
        // The probe is bounded well under the host's lifecycle callback deadline so a stalled closure store degrades ModelExecution instead of making the health callback host-fatal.
        // Each harness has a job and a budget of its own: while the pool has a slot, one whose closure is still opening does
        // not hide one that runs.
        let probe = |harness| {
            let backend = self.supervisor.backend();
            tokio::time::timeout(
                config::AVAILABILITY_PROBE_BUDGET,
                subprocess::off_runtime(move || backend.standing_reason(harness).is_some()),
            )
        };
        let (opencode, pi) = tokio::join!(probe(Harness::OpenCode), probe(Harness::Pi));
        let descriptor_unavailable =
            [opencode, pi].map(|answer| answer.ok().and_then(Result::ok).unwrap_or(true));
        let source = self.source_health.get();
        let owner_runnable = self.aws_owner.is_some() && source.state != SourceState::Invalid;
        let unavailable = [Harness::OpenCode, Harness::Pi]
            .into_iter()
            .zip(descriptor_unavailable)
            .all(|(harness, descriptor_unavailable)| {
                descriptor_unavailable
                    || (!owner_runnable
                        && (self.is_keyless
                            || self.credential_verifier.as_ref().is_some_and(|verifier| {
                                !verifier.env.any_credential_available(harness.as_str())
                            })))
            });
        let (status, state) = if unavailable {
            (HealthStatus::Degraded, "unavailable")
        } else {
            (HealthStatus::Ok, "ready")
        };
        let mut metrics = serde_json::json!({
            "model_execution_state": state,
            source_health::AWS_CREDENTIALS_KEY: source.to_json(),
            network::NETWORK_KEY: self.network.as_ref().map(|network| network.report()),
        });
        if let Some(shown) = &self.bedrock_endpoint {
            metrics[bedrock::BEDROCK_ENDPOINT_KEY] = shown.as_str().into();
        }
        let first = self.first_shown.lock();
        let first = first.unwrap_or_else(PoisonError::into_inner);
        if !first.addresses.is_empty() {
            metrics[provider_address::PROVIDER_ADDRESSES_KEY] = first.shown_addresses();
        }
        HealthReport {
            status,
            detail: None,
            metrics: Some(metrics),
        }
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        // The host may release the instance lock once this returns, so the sweep of an abandoned `initialize` ends first. The wait has no deadline. It covers every sweep because the caller has ended `initialize`; a closed tracker still takes jobs.
        self.sweeps.close();
        self.sweeps.wait().await;
        // One run can leave several residue classes at once; suppressing any of them would hide
        // caller-private material or registry state, so all are aggregated into one error.
        // The registry wait and the drain share one settle deadline.
        let settle_ends = tokio::time::Instant::now() + RESIDUE_SETTLE_GRACE;
        // The verdicts counted before this shutdown stops any run or refresh.
        let earlier = (
            self.supervisor.cleanup_unresolved_runs(),
            self.record_verdicts(),
        );
        // Closing the owner signals its refresh before either join begins; the supervisor
        // cancels every run before it waits.
        if let Some(owner) = &self.aws_owner {
            owner.close();
        }
        let source = async {
            match &self.aws_owner {
                Some(owner) => owner.join().await,
                None => true,
            }
        };
        let (unresolved, source_settled) = tokio::join!(self.supervisor.shutdown(), source);
        self.routes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        self.route_shown
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        let mut failures = Vec::new();
        // Teardown failures lead because a provider descendant may still be running.
        if unresolved > 0 {
            failures.push(format!(
                "{unresolved} run(s) ended without confirming harness \
                 process-group teardown; provider work may still be running"
            ));
        }
        if !source_settled {
            failures.push(
                "the AWS credential refresh ended without proving its helper teardown".to_owned(),
            );
        }
        let counted = (
            self.supervisor.cleanup_unresolved_runs(),
            self.record_verdicts(),
        );
        let (residue, records) = if counted == earlier {
            // Every verdict was counted before this shutdown stopped the runs. The removals behind them have had the time since to finish, so the registry decides what they left.
            self.residue_on_disk(counted, settle_ends).await
        } else {
            // A run or refresh that this shutdown stopped has just reported a removal. The shutdown is non-graceful whatever the registry holds a moment later, so the verdicts stand as counted and the wait for the registry is left out.
            counted
        };
        // A removal that returned an error or was never attempted may have left its directory in place, under the directory's name or another. The count is read after the registry check, which can be left out or can end beside a job still running. One run can appear in both numbers, so the larger one is reported.
        let residue = residue.max(self.state_root.removal_errors());
        // Cleanup residue outranks a clean report: caller-private prompt material may remain on disk.
        if residue > 0 {
            failures.push(format!(
                "{residue} run(s) could not remove their private run files; \
                 caller-private prompt material may remain on disk"
            ));
        }
        // A retained crash-ownership record remains in the registry for a successor to sweep.
        if records > 0 {
            failures.push(format!(
                "{records} crash-ownership record(s) could not be removed; \
                 the registry retains them for a later sweep"
            ));
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(ShutdownError(failures.join("; ")))
        }
    }
}

/// The settle grace starts at shutdown, once an abandoned startup sweep has ended, so time spent draining runs counts toward the grace for outstanding filesystem jobs.
const RESIDUE_SETTLE_GRACE: Duration = Duration::from_secs(5);
const RESIDUE_POLL_INTERVAL: Duration = Duration::from_millis(50);
/// After runs stop, the registry read gets at least one second even if draining exhausted the settle grace.
const RESIDUE_READ_FLOOR: Duration = Duration::from_secs(1);

impl ModelExecutionComponent {
    /// The crash-ownership records whose removal outlasted its bounded wait: one per run and one per credential refresh that reported it.
    fn record_verdicts(&self) -> usize {
        self.supervisor.record_unresolved_runs()
            + self
                .aws_owner
                .as_ref()
                .map_or(0, SourceOwner::records_retained)
    }

    /// The private run directories and crash-ownership records this host still holds once every run has returned.
    ///
    /// `counted` holds the removals of private run files and of records that outlasted their bounded wait. Each count is a verdict reached when its run or refresh ended, and the job it waited on keeps running, so shutdown reads the registry: an entry that still names this process is residue, and a clear registry read once every filesystem job of this process has returned shows that each removal has returned and that no entry is still to be written. A removal that returned an error or was never attempted is counted apart, and `shutdown` reports that count beside this answer. The read repeats until then or until [`RESIDUE_SETTLE_GRACE`] ends, which gives a job still in flight the time to finish. A clear registry beside a job still running at the end of the grace proves nothing, so the counted verdicts stand. A read that fails, or that the deadline cuts short, changes nothing: what the last whole read answered stands, and the counted verdicts where there was none.
    ///
    /// Shutdown reserves at least [`RESIDUE_READ_FLOOR`] for the registry check even if the drain consumes the grace.
    async fn residue_on_disk(
        &self,
        counted: (usize, usize),
        grace_ends: tokio::time::Instant,
    ) -> (usize, usize) {
        if counted == (0, 0) {
            return counted;
        }
        let now = tokio::time::Instant::now();
        let deadline = grace_ends.max(now + RESIDUE_READ_FLOOR);
        let read_deadline = std::time::Instant::now() + (deadline - now);
        // What the last whole read answered.
        let mut answer = counted;
        loop {
            // Read before the registry, so a job that finishes between the two has its entry on disk for the read.
            let idle = subprocess::filesystem_jobs_idle();
            let state_root = self.state_root.clone();
            // The read runs on its own thread outside the job slots that `filesystem_jobs_idle` observes. At `read_deadline`, `within` ends the blocking job's wait even if the filesystem read remains blocked.
            let read = tokio::task::spawn_blocking(move || {
                let left = read_deadline.saturating_duration_since(std::time::Instant::now());
                subprocess::within(left, move || {
                    subprocess::group_registry::own_residue(&state_root)
                })
            });
            let Ok(Ok(Ok(found))) = tokio::time::timeout_at(deadline, read).await else {
                return answer;
            };
            // The registry read is authoritative once all jobs return. While a job is running, its entry may appear after the read, so `counted` supplies a lower bound for each residue class.
            answer = if idle {
                (found.run_dirs, found.records)
            } else {
                (counted.0.max(found.run_dirs), counted.1.max(found.records))
            };
            // `counted` holds a verdict here, so only a clear registry with every job returned answers `(0, 0)`.
            if answer == (0, 0) || tokio::time::Instant::now() + RESIDUE_POLL_INTERVAL >= grace_ends
            {
                return answer;
            }
            tokio::time::sleep(RESIDUE_POLL_INTERVAL).await;
        }
    }
}

impl SecondaryComponent for ModelExecutionComponent {
    async fn initialize(&self) -> Result<(), InitError> {
        // The crash-ownership registry requires Linux `/proc` start times, boot IDs, and process-group scans to prove process identity.
        // The handler rejects unsupported platforms before attempting `/proc` reads.
        if cfg!(not(target_os = "linux")) {
            return Err(InitError(
                "model_execution requires Linux: crash-ownership records and sweeps \
                 depend on /proc process identity"
                    .to_owned(),
            ));
        }
        // Both sweeps walk `/proc` and may block for the member grace; the composite initializes siblings concurrently on one task, so the sweeps run on the blocking pool.
        let state_root = self.state_root.clone();
        // The job sweeps only with the tracker's token, sent once its spawn has returned. Where the pool has no thread at all and its first one cannot start, `spawn_blocking` panics and leaves the job queued: the panic drops `admit`, so that job sweeps nothing, and `shutdown` does not wait for it.
        let (admit, admitted) = std::sync::mpsc::channel();
        let job = tokio::task::spawn_blocking(move || {
            let Ok(_tracked) = admitted.recv() else {
                return Ok(());
            };
            subprocess::group_registry::sweep_orphaned_groups(&state_root).map_err(|err| {
                InitError(format!(
                    "model_execution could not sweep crash-orphaned process groups: {err}"
                ))
            })?;
            subprocess::group_registry::sweep_orphaned_run_dirs(&state_root).map_err(|err| {
                InitError(format!(
                    "model_execution could not sweep crash-orphaned run directories: {err}"
                ))
            })?;
            Ok(())
        });
        let _ = admit.send(self.sweeps.token());
        match job.await {
            Ok(result) => result,
            Err(join) => Err(InitError(format!(
                "model_execution crash-orphan sweep did not complete: {join}"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A backend for a component that runs nothing.
    struct NoRuns;

    impl LlmExecutionBackend for NoRuns {
        fn execute(
            &self,
            _: backend::BackendRequest,
            _: backend::EventSink,
            _: crate::CancellationToken,
        ) -> backend::BackendFuture {
            Box::pin(std::future::pending())
        }
    }

    /// Holds a filesystem job slot from a runtime of its own until `release` is sent or dropped, and returns once the job runs. A blocking job of the test's runtime would keep the paused clock from advancing by itself.
    fn park() -> (std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>) {
        let (started, running) = std::sync::mpsc::channel::<()>();
        let (release, parked) = std::sync::mpsc::channel::<()>();
        let job = std::thread::spawn(move || {
            tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("the job's runtime")
                .block_on(subprocess::off_runtime(move || {
                    started.send(()).expect("the test waits for the job");
                    let _ = parked.recv();
                }))
                .expect("job result");
        });
        running.recv().expect("the job runs");
        (release, job)
    }

    fn grace() -> tokio::time::Instant {
        tokio::time::Instant::now() + RESIDUE_SETTLE_GRACE
    }

    /// A creation that a run stopped waiting for is a filesystem job that still holds its slot. While one runs, a clear registry read says nothing about the entry the job will write, so the verdicts stand when the grace ends. Once the job has returned, the next clear read settles them.
    ///
    /// Each registry read is a blocking job of the test's runtime, so the paused clock stands while a read is out and jumps only between two reads. A slow host thus loses no read to the end of the grace.
    #[cfg(target_os = "linux")]
    #[tokio::test(start_paused = true)]
    async fn a_clear_registry_settles_the_verdicts_only_once_every_filesystem_job_has_returned() {
        let dir = tempfile::tempdir().expect("state root dir");
        let root = StateRoot::resolve(Some(dir.path())).expect("state root resolves");
        root.run_root().expect("run root");
        let component = ModelExecutionComponent::new(Arc::new(NoRuns), root.clone());
        assert_eq!(
            subprocess::group_registry::own_residue(&root).expect("registry reads"),
            subprocess::group_registry::OwnResidue::default()
        );
        let (release, job) = park();
        assert_eq!(
            component.residue_on_disk((1, 1), grace()).await,
            (1, 1),
            "a job still running at the end of the grace leaves the verdicts as counted"
        );
        // A run directory is on disk at the end of the grace and only a record verdict was counted. The entry is reported, and the record class keeps its verdict because the job may still write a record.
        let entry =
            subprocess::PrivateDir::create(&root, "model_execution-pi").expect("private run dir");
        assert_eq!(
            component.residue_on_disk((0, 1), grace()).await,
            (1, 1),
            "beside a running job each class reports the larger of its verdicts and its entries"
        );
        entry.cleanup().expect("private run dir removed");
        // The same holds with the classes exchanged: a record is on disk and only a run-directory verdict was counted.
        let nonce = subprocess::group_registry::new_group_nonce().expect("group nonce");
        let record = subprocess::group_registry::GroupRecord::record(
            &root,
            std::process::id() as i32,
            &nonce,
        )
        .expect("crash-ownership record");
        assert_eq!(
            component.residue_on_disk((1, 0), grace()).await,
            (1, 1),
            "beside a running job each class reports the larger of its verdicts and its entries"
        );
        // Both classes hold verdicts and entries at once: two run directories beside one verdict, and one record beside three. Each class reports the larger number, and a sum would count a run's entry and its verdict as two.
        let entries = [(); 2].map(|()| {
            subprocess::PrivateDir::create(&root, "model_execution-pi").expect("private run dir")
        });
        assert_eq!(
            component.residue_on_disk((1, 3), grace()).await,
            (2, 3),
            "beside a running job each class reports the larger of its verdicts and its entries"
        );
        for entry in entries {
            entry.cleanup().expect("private run dir removed");
        }
        record.remove().expect("record removed");
        release.send(()).expect("the job is released");
        job.join().expect("the job returns");

        let (release, job) = park();
        // The job returns a second into the grace. The slots are shared by every test of this process, so this waits until all of them are free before the settle wait samples them again.
        let returns = async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            release.send(()).expect("the job is released");
            for _ in 0..4_000 {
                if subprocess::filesystem_jobs_idle() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        let (settled, ()) = tokio::join!(component.residue_on_disk((1, 1), grace()), returns);
        assert_eq!(
            settled,
            (0, 0),
            "the clear registry settles the verdicts once the job has returned"
        );
        job.join().expect("the job returns");
    }

    /// A failed read stands for one that the deadline cuts short: both take the same way out. The reads before it found a run directory that no verdict counted.
    #[cfg(target_os = "linux")]
    #[tokio::test(start_paused = true)]
    async fn a_registry_read_that_fails_leaves_the_answer_of_the_last_whole_read() {
        let dir = tempfile::tempdir().expect("state root dir");
        let root = StateRoot::resolve(Some(dir.path())).expect("state root resolves");
        let runs = root.run_root().expect("run root");
        let component = ModelExecutionComponent::new(Arc::new(NoRuns), root.clone());
        let _entry =
            subprocess::PrivateDir::create(&root, "model_execution-pi").expect("private run dir");
        let _job = park();
        let moves = async {
            tokio::time::sleep(Duration::from_secs(1)).await;
            std::fs::rename(&runs, runs.with_file_name("moved-aside")).expect("the run root moves");
            assert!(subprocess::group_registry::own_residue(&root).is_err());
        };
        // The move comes first where both wake at once, so no read sees half of it.
        let ((), answer) = tokio::join!(biased; moves, component.residue_on_disk((0, 1), grace()));
        assert_eq!(answer, (1, 1));
    }

    const PROVIDERS: [&str; 7] = [
        "amazon-bedrock",
        "anthropic",
        "google",
        "openai",
        "openai-codex",
        "google-antigravity",
        "mistral",
    ];

    fn selector() -> AwsProfileSource {
        serde_json::from_value(serde_json::json!({
            "kind": "profile", "profile": "corp", "region": "us-east-1",
            "config_file": "/home/u/.aws/config", "credentials_file": "/home/u/.aws/credentials",
            "sso_cache_root": "/home/u/.aws/sso/cache",
        }))
        .expect("selector")
    }

    #[test]
    fn the_claim_table_answers_every_harness_and_provider_like_a_fresh_derivation() {
        let env = EnvSnapshot::capture_from([
            ("ANTHROPIC_API_KEY".into(), "sk-ant".into()),
            ("OPENAI_API_KEY".into(), "sk-openai".into()),
            ("GEMINI_API_KEY".into(), "".into()),
            ("AWS_ACCESS_KEY_ID".into(), "AKIA".into()),
            ("AWS_SECRET_ACCESS_KEY".into(), "s".repeat(17 * 1024).into()),
            ("AWS_REGION".into(), "us-west-2".into()),
        ])
        .expect("snapshot");
        let key = [0x42; 32];
        let other_key = [0x43; 32];
        for aws_source in [None, Some(selector())] {
            let verifier = CredentialVerifier {
                env: env.clone(),
                aws_source: aws_source.clone(),
                takes_moved_claims: false,
                claims: OnceLock::new(),
            };
            assert_eq!(
                verifier.verify(Harness::Pi, "anthropic", &BTreeMap::new()),
                Err("credential_snapshot_mismatch"),
                "no key, no claim"
            );
            verifier.install(&key);
            verifier.install(&other_key);
            for harness in [Harness::OpenCode, Harness::Pi] {
                for provider in PROVIDERS {
                    let fresh =
                        env.source_claim(&key, harness.as_str(), provider, aws_source.as_ref());
                    let Ok(canonical) = subprocess::canonical_provider(harness.as_str(), provider)
                    else {
                        assert_eq!(
                            verifier.verify(harness, provider, &BTreeMap::new()),
                            Err("provider_unsupported")
                        );
                        continue;
                    };
                    let claim_under = |key: &[u8; 32]| {
                        let claim = env
                            .source_claim(key, harness.as_str(), provider, aws_source.as_ref())
                            .unwrap_or_default();
                        BTreeMap::from([(canonical.to_owned(), claim)])
                    };
                    match fresh {
                        Ok(_) => {
                            assert_eq!(
                                verifier.verify(harness, provider, &claim_under(&key)),
                                Ok(canonical)
                            );
                            assert_eq!(
                                verifier.verify(harness, provider, &claim_under(&other_key)),
                                Err("credential_snapshot_mismatch"),
                                "the first installed key stays the only key"
                            );
                        }
                        Err(error) => assert_eq!(
                            verifier.verify(harness, provider, &claim_under(&key)),
                            Err(error.subreason())
                        ),
                    }
                }
            }
        }
    }
}
