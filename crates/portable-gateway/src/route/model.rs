//! The daemon's embedding model on the connection of a [`Route`]: the method `embed.query` of the module
//! `local_embeddings`, which Section 7.5 of `docs/host-wire-protocol.md` states. Opening its route asks the daemon to load
//! the model, which it then holds until it stops.

use std::sync::Arc;
use std::time::Duration;

use host_runtime::local_embeddings::LOCAL_EMBEDDINGS_MODULE_ID;
use host_runtime::{Client, ClientRoute, RequestOptions, RouteTarget, TargetKind};
use serde_json::{Value, json};

use super::{Route, identity_of};

/// How often the route is asked for while the model loads. The client waits 30 s in each open, so the wait is longer than
/// the 90 s that `release/production-inputs.lock.json` gives the load.
const OPENS: usize = 4;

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
    "the daemon still loads the embedding model; run the command again",
);
const FAILED: NotRun = (
    "model_failed",
    "the embedding model did not load or gave no answer; the daemon's log names the cause",
);

/// The model's route, with the members by which each request names the model.
pub(crate) struct Model {
    client: Arc<Client>,
    route: ClientRoute,
    named: Value,
}

impl Model {
    /// The model of the daemon that `route` reaches, once it is loaded.
    pub(crate) async fn beside(route: &Route) -> Result<Self, NotRun> {
        let client = Arc::clone(&route.client);
        for _ in 0..OPENS {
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
                    };
                    let listed = model.ask("models.list", json!({})).await?["models"][0].take();
                    model.named["model"] = listed["model"].clone();
                    model.named["required_fingerprint"] = listed["fingerprint"].clone();
                    model.named["required_epoch"] = listed["table_epoch"].clone();
                    return Ok(model);
                }
                Err(error) if error.code() == "host.module_reloading" => {}
                Err(_) => {
                    let status = client.host_status().await.map_err(|_| FAILED)?;
                    let module = &status.metrics["components"][LOCAL_EMBEDDINGS_MODULE_ID];
                    let state = &module["metrics"]["local_embeddings_state"];
                    return Err(if state == "unsupported" {
                        MISSING
                    } else {
                        FAILED
                    });
                }
            }
        }
        Err(LOADING)
    }

    /// The vector of `text`, whose length is 1. Of a text longer than 512 tokens the model reads the first 512.
    pub(crate) async fn embed(&self, text: &str) -> Result<Vec<f32>, NotRun> {
        let mut params = self.named.clone();
        params["text"] = json!(text);
        params["deadline_ms"] = json!(TEXT_WAIT.as_millis() as u64);
        let vector = self.ask("embed.query", params).await?["vectors"][0]["vector"].take();
        serde_json::from_value(vector).map_err(|_| FAILED)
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
                    let answer = serde_json::from_slice::<Value>(&answer.body);
                    return answer.map(|mut it| it["result"].take()).map_err(|_| FAILED);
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
