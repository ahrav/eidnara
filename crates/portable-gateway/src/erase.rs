//! The erase of one memory: an operator's `kernel.commit` of one `erase_decision`, for the workspace or the existing
//! project a Bind names. It is no operation of the contract. `docs/host-wire-protocol.md` states the operation and
//! its answers in Section 7.16.

use portable_contract::{BindRequest, CONTRACT_VERSION, Refusal};
use serde_json::{Value, json};

use crate::delete::{DEADLINE_MS, names_another, refused_another};
use crate::identity::{Identity, tagged_digest};
use crate::route::{self, Cause, Failure, Route, Wire};
use crate::seed::{Intent, SOURCE_KIND, WITHHELD, commit_within, committed, rejection, worded};
use crate::{AVAILABLE, GatewayConfig, MEMORY_SOURCE, word};

/// The domain tag of the digest an erase's operation key is taken from.
const ERASE_TAG: &[u8] = b"eidnara.erase.v1";

/// The producer of an erase, and the principal of its Bind where the erase names none.
const PRODUCER: &str = "eidnara-host";

/// The audit cause of an erase, and the host session and the request id of its Bind.
const CAUSE: &str = "workspace_erase_record";

/// One erase, as an operator orders it. It has no `Debug`, since no log line may hold its values.
pub struct RecordErase {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// A directory of an existing project, which alone then names the project.
    pub directory: Option<String>,
    /// The object id of any revision of the memory.
    pub key: String,
    /// Who ordered the erase, in 1 to 512 bytes that are not all blank; the daemon stores it.
    pub operator: String,
    /// The principal whose own memories the erase reaches beside the workspace's, in 1 to 256 bytes with no NUL.
    /// It is a claim of the operator's, which nothing checks. The operation key leaves it out, and yet it is a part of what
    /// makes an erase the same: the daemon keeps the receipts of each principal's route apart, so a memory of the workspace
    /// that is erased again under another principal, or none, takes one more commit, which changes no row. Behind an erase
    /// that was `done` and left no evidence live, the daemon changes no row after that commit either, but for the address
    /// that an earlier release's erase left, which it overwrites.
    pub principal: Option<String>,
    /// Whether each record that the answer names under `quotes` is erased too, by its own key and as one that the operator ordered.
    pub with_quotes: bool,
}

impl RecordErase {
    /// Sends the erase over a route of its own and returns the member `erase` of the daemon's answer, which says
    /// `done` or `pending` of an applied erase. The error is the operator's line for every other end: it says whether
    /// this call wrote nothing or its outcome is unknown, and settles nothing of an earlier call's. It holds
    /// none of the erase's values; a reason of the daemon's stands in it only where it is a word and no such value. The same erase is the same
    /// request on each call, so the daemon applies it once and answers anew. The connection is as a [`seed`](crate::seed)
    /// call's: a busy connect is tried again, and the return starts the connection's end.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Value, String> {
        let refused = |refusal: &Refusal| refused_with(&word(refusal));
        let bind = BindRequest {
            request_id: CAUSE.to_owned(),
            versions: vec![CONTRACT_VERSION],
            workspace: self.workspace.clone(),
            principal: self.principal.as_deref().unwrap_or(PRODUCER).to_owned(),
            host_session: CAUSE.to_owned(),
            sources: vec![MEMORY_SOURCE.to_owned()],
            operations: vec!["read".to_owned()],
            directory: self.directory.clone(),
            existing_project: self.directory.is_some(),
        };
        let identity = match self.principal {
            Some(_) => Identity::named(&bind),
            None => Identity::of(&bind),
        };
        let identity = identity.map_err(|_| refused(&Refusal::MalformedRequest))?;
        let daemon = Wire::new(config.connection_file());
        let (route, root) = route::open(&daemon, config, &identity).await.map_err(
            |(refusal, cause)| match cause {
                Some(cause @ Cause::AnotherBuild) => refused_with(&word(&cause)),
                _ => refused(&refusal),
            },
        )?;
        if self.directory.is_some() && names_another(&self.workspace, &root) {
            route.close().await;
            return Err(refused_another("erase", &root));
        }
        let erased = self.erase(&route).await;
        route.close().await;
        erased
    }

    async fn erase(&self, route: &Route) -> Result<Value, String> {
        let answer = self.erase_one(route, &self.key).await?;
        let quotes = answer["quotes"].as_array().filter(|_| self.with_quotes);
        let keys: Vec<_> = quotes
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        if keys.is_empty() {
            return Ok(answer);
        }
        for key in keys {
            let taken = self.erase_one(route, key).await;
            taken.map_err(|line| {
                format!("the erase is applied, and not that of each quote: {line}")
            })?;
        }
        // The answer to the first speaks of what every one of them left.
        self.erase_one(route, &self.key).await
    }

    async fn erase_one(&self, route: &Route, key: &str) -> Result<Value, String> {
        let operation = json!({
            "op": "erase_decision",
            "object_id": key,
            "operator_id": self.operator,
        });
        let digest = tagged_digest(ERASE_TAG, &[key, &self.operator]);
        let intent = Intent {
            producer: PRODUCER,
            operation_key: &format!("erase-{digest}"),
            actor: "operator",
            cause: CAUSE,
        };
        let deadline = Some(DEADLINE_MS);
        let answer = commit_within(route, &intent, SOURCE_KIND, vec![operation], deadline).await;
        let mut values = vec![&*self.workspace, key, &self.operator];
        values.extend(self.principal.as_deref());
        applied(answer, &values, self.directory.is_some())
    }
}

fn refused_with(word: &str) -> String {
    format!("erase refused with {word}; nothing was written")
}

/// The member `erase` of an answer that applied the erase, or the operator's line. The daemon decides `invalid` and
/// `conflict` before it writes; an `unavailable` answer can stand behind a commit, and so can an answer of any other
/// form, so each of those leaves the outcome unknown. So does an answer that lacks a part of an applied erase's. A reason or
/// a code that is spelled as one of `values` is withheld, a code also where it is so behind the client's `host.`.
/// `mapped` says whether the erase gave a directory; where it did not, the refusal of a key that is no memory names
/// `--directory`.
fn applied(answer: Result<Value, Failure>, values: &[&str], mapped: bool) -> Result<Value, String> {
    let said = |text: &str| {
        let code = text.strip_prefix("host.").unwrap_or(text);
        worded(if values.contains(&text) || values.contains(&code) {
            WITHHELD
        } else {
            text
        })
    };
    let unknown = |kind: &str, reason: &str| {
        let reason = said(reason);
        format!(
            "erase outcome unknown ({kind}: {reason}); the erase may be applied, so run the same command again"
        )
    };
    let mut answer = answer.map_err(|failure| match failure {
        Failure::NoEffect(code) if code == "host.invalid_params" => {
            format!("erase rejected ({}); nothing was written", said(&code))
        }
        Failure::NoEffect(code) => refused_with(&said(&code)),
        Failure::Unknown(code) => unknown(&said(&code), WITHHELD),
    })?;
    if let Some((kind, reason)) = rejection(&answer) {
        return Err(if (kind, reason) == ("invalid", "not_found") {
            // Each line is the same whether or not another principal's memory has the key.
            let line = if mapped {
                "no memory of that workspace or project has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>"
            } else {
                "no memory of that workspace has that key where this command reaches; nothing was written; a memory kept for one principal is reached only with --principal <name>. For a memory of a project that a harness works in, add --directory with a directory of that project."
            };
            line.to_owned()
        } else {
            let reason = said(reason);
            format!("erase rejected ({kind}: {reason}); nothing was written")
        });
    }
    let state = &answer["state"];
    let erase = &answer["erase"];
    let joined = erase["joined"].as_array();
    let whole = committed(&answer).is_some()
        && joined.is_some_and(|joined| joined.iter().all(Value::is_string))
        && (erase["state"] == "done" || erase["state"] == "pending" && erase["cause"].is_string());
    match state["kind"].as_str() {
        Some(AVAILABLE) if whole => Ok(answer["erase"].take()),
        Some(kind @ ("unavailable" | "invalid" | "conflict")) => {
            Err(unknown(kind, state["reason"].as_str().unwrap_or(WITHHELD)))
        }
        _ => Err(unknown("unrecognized_answer", WITHHELD)),
    }
}
