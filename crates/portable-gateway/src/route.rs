//! The gateway's one way to the daemon: a route on a client of its own, opened for a workspace's identity.

use std::path::{Path, PathBuf};

use host_runtime::{
    Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, SendOutcome, TargetKind,
};
use portable_contract::{BindRequest, Refusal};
use serde_json::Value;

use crate::GatewayConfig;
use crate::identity::{Identity, internal_session, reserved_path_present};

/// The module every route of the gateway is opened on.
const MODULE: &str = "context";

/// The harness every route of the gateway is bound with, as any command-line client binds.
const HARNESS: &str = "cli";

/// Why a request through a route gave no answer to read.
pub(crate) enum Failure {
    /// The request was not sent, or the daemon answered it with an error: it took no effect.
    NoEffect(String),
    /// The request may have reached the daemon and taken effect.
    Unknown(String),
}

/// One route to the daemon, bound to a workspace's root and session. The client inside holds the daemon's key,
/// and nothing here hands the client out.
pub(crate) struct Route {
    client: Client,
    route: ClientRoute,
    project_root: PathBuf,
    session: String,
}

impl Route {
    /// Derives the root and the session `request` names and opens a route with them on the daemon at the
    /// configured connection file. It answers Bind's refusals for the identity first, then `daemon_unreachable`
    /// when the connection or the route fails.
    ///
    /// For an unmapped workspace the reserved path is probed once more behind the daemon's resolution, and the
    /// route is closed and refused where it is present, so a directory that appeared during the open is caught
    /// unless it also left again.
    pub(crate) async fn open(
        config: &GatewayConfig,
        request: &BindRequest,
    ) -> Result<Self, Refusal> {
        let identity = Identity::of(request)?;
        let project_root = identity.project_root(config)?;
        let session = internal_session(
            &request.workspace,
            &request.principal,
            &request.host_session,
        );
        let client = Client::connect(&config.connection_file)
            .await
            .map_err(|_| Refusal::DaemonUnreachable)?;
        let target = RouteTarget {
            module_id: MODULE.to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route_identity = RouteIdentity {
            project_root: project_root.clone(),
            harness: HARNESS.to_owned(),
            session: session.clone(),
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
        };
        let route = match client.open_route(target, route_identity).await {
            Ok(route) => route,
            Err(_) => {
                let _ = client.close().await;
                return Err(Refusal::DaemonUnreachable);
            }
        };
        let route = Self {
            client,
            route,
            project_root,
            session,
        };
        if identity.is_unmapped() && reserved_path_present(config.reserved_probe()) {
            route.close().await;
            return Err(Refusal::ReservedPathPresent);
        }
        Ok(route)
    }

    /// The root the route was opened with.
    pub(crate) fn project_root(&self) -> &Path {
        &self.project_root
    }

    /// The session the route was opened with.
    pub(crate) fn session(&self) -> &str {
        &self.session
    }

    /// Sends one request body and decodes its JSON answer. A failure names the client's code and whether the
    /// request may have taken effect.
    pub(crate) async fn request(&self, body: &Value) -> Result<Value, Failure> {
        let response = self
            .client
            .request(
                self.route,
                body.to_string().into_bytes(),
                RequestOptions::default(),
            )
            .await
            .map_err(|error| match error.outcome() {
                SendOutcome::OutcomeUnknown => Failure::Unknown(error.code().to_owned()),
                SendOutcome::NotSent | SendOutcome::Terminal => {
                    Failure::NoEffect(error.code().to_owned())
                }
            })?;
        serde_json::from_slice(&response.body)
            .map_err(|_| Failure::Unknown("unparsed_answer".to_owned()))
    }

    /// Ends the route and its client.
    pub(crate) async fn close(self) {
        let _ = self.client.close().await;
    }
}
