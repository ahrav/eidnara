//! The daemon's embedding model on the connection of a [`Route`]: the method `embed.query` of the module
//! `local_embeddings`, which Section 7.5 of `docs/host-wire-protocol.md` states. Opening its route asks the daemon to load
//! the model, which it then holds until it stops.

use std::sync::Arc;
use std::time::Duration;

use host_runtime::local_embeddings::LOCAL_EMBEDDINGS_MODULE_ID;
use host_runtime::local_embeddings::inference::validate_unit_vector;
use host_runtime::{Client, ClientRoute, RequestOptions, RouteTarget, TargetKind};
use serde_json::{Value, json};

use super::{Route, identity_of};

/// How long the route is asked for while the model loads: longer than the 90 s that `release/production-inputs.lock.json`
/// gives the load. An open waits 30 s by itself, so the last one can end as much later.
const LOAD_WAIT: Duration = Duration::from_secs(120);

/// The time that one text may take, a wait behind other callers of the model included.
const TEXT_WAIT: Duration = Duration::from_secs(30);

/// Why the semantic way did not run: a word, and a sentence for the operator.
pub(crate) type NotRun = (&'static str, &'static str);

const MISSING: NotRun = (
    "model_missing",
    "the daemon's build holds no embedding model; the package @eidnara/host-linux-x64-gnu of each release holds it (gte-modernbert-base-f32, 596 MB) with ONNX Runtime",
);
const LOADING: NotRun = (
    "model_loading",
    "the daemon did not have the embedding model ready within two minutes; run the command again",
);
const FAILED: NotRun = (
    "model_failed",
    "the embedding model did not load or gave no answer; the daemon's log names a load that failed",
);

/// The model's route, with the members by which each request names the model.
pub(crate) struct Model {
    client: Arc<Client>,
    route: ClientRoute,
    named: Value,
    dims: usize,
}

impl Model {
    /// The model of the daemon that `route` reaches, once it is loaded.
    pub(crate) async fn beside(route: &Route) -> Result<Self, NotRun> {
        let client = Arc::clone(&route.client);
        let asked = tokio::time::Instant::now();
        loop {
            let target = RouteTarget {
                module_id: LOCAL_EMBEDDINGS_MODULE_ID.to_owned(),
                kind: TargetKind::ManagementSurface,
            };
            let identity = identity_of(&route.project_root, &route.session, None);
            match client.open_route(target, identity).await {
                Ok(route) => {
                    let named = json!({"allow_equivalent": false, "accept_declared": false});
                    let mut model = Self {
                        client,
                        route,
                        named,
                        dims: 0,
                    };
                    let listed = model.ask("models.list", json!({})).await?;
                    let listed = listed.pointer("/models/0").ok_or(FAILED)?;
                    model.named["model"] = listed["model"].clone();
                    model.named["required_fingerprint"] = listed["fingerprint"].clone();
                    model.named["required_epoch"] = listed["table_epoch"].clone();
                    model.dims =
                        serde_json::from_value(listed["dims"].clone()).map_err(|_| FAILED)?;
                    return Ok(model);
                }
                Err(error) => {
                    let status = client.host_status().await.map_err(|_| FAILED)?;
                    let module = &status.metrics["components"][LOCAL_EMBEDDINGS_MODULE_ID];
                    let state = &module["metrics"]["local_embeddings_state"];
                    if let Some(not_run) = settled(error.code(), state) {
                        return Err(not_run);
                    }
                }
            }
            if asked.elapsed() > LOAD_WAIT {
                return Err(LOADING);
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }

    /// The vector of `text`, whose length is 1. Of a text longer than 512 tokens the model reads the first 512.
    pub(crate) async fn embed(&self, text: &str) -> Result<Vec<f32>, NotRun> {
        let mut params = self.named.clone();
        params["text"] = json!(text);
        params["deadline_ms"] = json!(TEXT_WAIT.as_millis() as u64);
        vector_of(&self.ask("embed.query", params).await?, self.dims)
    }

    async fn ask(&self, method: &str, params: Value) -> Result<Value, NotRun> {
        let body = json!({"method": method, "params": params}).to_string();
        let asked = tokio::time::Instant::now();
        loop {
            let timeout = TEXT_WAIT.saturating_sub(asked.elapsed());
            let options = RequestOptions {
                timeout,
                ..RequestOptions::default()
            };
            match self
                .client
                .request(self.route, body.clone().into_bytes(), options)
                .await
            {
                Ok(answer) => {
                    let answer: Value = serde_json::from_slice(&answer.body).map_err(|_| FAILED)?;
                    return Ok(answer["result"].clone());
                }
                // Other callers hold each place of the model's queue.
                Err(error) if error.code() == "host.queue_full" => {
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                Err(_) => return Err(FAILED),
            }
        }
    }
}

/// What the refusal `code` of an open says where the host's last look at the module found it in `state`; `None` where the
/// model can still come. The client tries an open again while the model loads and ends it with its own deadline. The
/// host's first look comes behind its start, so there can be no state yet.
fn settled(code: &str, state: &Value) -> Option<NotRun> {
    if matches!(code, "host.module_reloading" | "deadline_expired") || state.is_null() {
        return None;
    }
    Some(if state == "unsupported" {
        MISSING
    } else {
        FAILED
    })
}

/// The one vector of an answer of `embed.query`, as the model's list says that each is.
fn vector_of(answer: &Value, dims: usize) -> Result<Vec<f32>, NotRun> {
    let vector = answer.pointer("/vectors/0/vector").ok_or(FAILED)?;
    let vector: Vec<f32> = serde_json::from_value(vector.clone()).map_err(|_| FAILED)?;
    validate_unit_vector(dims, &vector).map_err(|_| FAILED)?;
    Ok(vector)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By hand: an open that its own deadline ended says nothing of the model, which can take 90 s to load, and so does a host
    /// that has not looked yet. A refusal beside a state is the end.
    ///
    /// Fails on a build that calls a slow load a failure, and on one that calls a missing model one.
    #[test]
    fn a_slow_load_is_waited_for_and_a_missing_model_is_named() {
        for (code, state, said) in [
            ("host.module_reloading", json!("starting"), None),
            ("deadline_expired", json!("starting"), None),
            ("deadline_expired", json!("idle"), None),
            ("host.artifact_invalid", Value::Null, None),
            ("host.artifact_invalid", json!("unsupported"), Some(MISSING)),
            ("host.artifact_invalid", json!("degraded"), Some(FAILED)),
            // The host looks every 30 s at a module that rests, so the state can be older than the refusal.
            ("host.artifact_invalid", json!("idle"), Some(FAILED)),
        ] {
            assert_eq!(settled(code, &state), said, "{code}, {state}");
        }
    }

    /// Fails on a build that panics at an answer of another form, or that compares a vector of another length.
    #[test]
    fn an_answer_without_a_whole_vector_is_a_failure() {
        let answer = |vector: Value| json!({"vectors": [{"vector": vector}]});
        assert_eq!(vector_of(&answer(json!([0.0, 1.0])), 2), Ok(vec![0.0, 1.0]));
        for broken in [
            Value::Null,
            json!([]),
            json!({"vectors": {}}),
            json!({"vectors": []}),
            json!({"vectors": [[1.0, 0.0]]}),
            answer(Value::Null),
            answer(json!([])),
            answer(json!([1.0])),
            answer(json!([1.0, 0.0, 0.0])),
            answer(json!([1.0, 1.0])),
            answer(json!([1.0, "0"])),
        ] {
            assert_eq!(vector_of(&broken, 2), Err(FAILED), "{broken}");
        }
    }
}
