//! The gateway's one way to the daemon: a route on a client of its own, opened for a workspace's identity.

use std::path::{Path, PathBuf};

use host_runtime::{
    Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, SendOutcome, TargetKind,
};
use portable_contract::{BindRequest, Refusal};
use serde_json::Value;

use crate::GatewayConfig;
use crate::identity::{Identity, internal_session};

/// The module every route of the gateway is opened on.
const MODULE: &str = "context";

/// The harness every route of the gateway is bound with, as any command-line client binds.
pub const HARNESS: &str = "cli";

/// The host's error codes that the wire defines as answered before any dispatch.
const NOT_DISPATCHED: [&str; 2] = ["host.server_busy", "host.unknown_channel"];

/// Why a request through a route gave no answer to read.
pub(crate) enum Failure {
    /// The request was not sent, or the host refused it before dispatching it: it took no effect.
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
    /// Opens a route on the daemon at the configured connection file with the root and the session `request`
    /// derives, `identity` being its statement. It answers Bind's refusals for the identity first, then
    /// `daemon_unreachable` when the connection or the route fails.
    ///
    /// The identity is derived once more behind the daemon's resolution, and the route is closed and refused where
    /// it no longer stands: for an unmapped workspace while anything stands at the reserved path, and for a mapped
    /// one where its directory no longer resolves to the root the route was opened with. A change that comes and
    /// goes between the two resolutions is the residual the crate's documentation names.
    pub(crate) async fn open(
        config: &GatewayConfig,
        identity: &Identity<'_>,
        request: &BindRequest,
    ) -> Result<Self, Refusal> {
        identity.check_reserved(config)?;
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
        config.between_resolutions();
        let again = identity
            .check_reserved(config)
            .and_then(|()| identity.project_root(config));
        match again {
            Ok(again) if again.as_os_str() == route.project_root.as_os_str() => Ok(route),
            again => {
                route.close().await;
                Err(again.err().unwrap_or(Refusal::DirectoryUnresolved))
            }
        }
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
            .map_err(|error| failure_of(error.outcome(), error.code()))?;
        serde_json::from_slice(&response.body)
            .map_err(|_| Failure::Unknown("unparsed_answer".to_owned()))
    }

    /// Ends the route and its client.
    pub(crate) async fn close(self) {
        let _ = self.client.close().await;
    }
}

/// A request the client did not send, or one the host refused before dispatching it, took no effect; every other
/// failure may have.
fn failure_of(outcome: SendOutcome, code: &str) -> Failure {
    if outcome == SendOutcome::NotSent || NOT_DISPATCHED.contains(&code) {
        Failure::NoEffect(code.to_owned())
    } else {
        Failure::Unknown(code.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_unsent_or_undispatched_request_took_no_effect() {
        let cases = [
            (SendOutcome::NotSent, "client_closed", true),
            (SendOutcome::NotSent, "deadline_expired", true),
            (SendOutcome::Terminal, "host.server_busy", true),
            (SendOutcome::Terminal, "host.unknown_channel", true),
            (SendOutcome::Terminal, "host.invalid_params", false),
            (SendOutcome::Terminal, "handler_failed", false),
            (SendOutcome::OutcomeUnknown, "connection_lost", false),
        ];
        for (outcome, code, no_effect) in cases {
            let failure = failure_of(outcome, code);
            let (Failure::NoEffect(named) | Failure::Unknown(named)) = &failure;
            assert_eq!(named, code);
            assert_eq!(
                matches!(failure, Failure::NoEffect(_)),
                no_effect,
                "{outcome:?} {code}"
            );
        }
    }
}
