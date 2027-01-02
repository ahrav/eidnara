//! Which of the sessions of one id a named person's route is answered by.
//!
//! A harness names a session by an id, and the daemon keeps the first session of an id under that name. Where a route that
//! names another person made it, or one of another project did and the route's own pass shows another conversation, the
//! route's session is another one: the daemon keeps it under a name of its own ([`memory_store::own_session`]). Each store
//! and each map that goes by a session's name then holds two sessions. The route is bound to that name from then on, each
//! request of it is given the name ahead of its handler, and what leaves the daemon has the harness's id.
//!
//! What the capture queue holds goes by the harness's id alone, for a person's own session too.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use host_runtime::handler::RouteHandle;
use memory_store::{MemoryStore, harness_session, own_session};
use serde_json::Value;

use crate::transform::TransformRequest;
use crate::{
    HandlerCore, LINEAGE_WAIT, PageApplyGuard, SessionBinding, kernel_routes, refuses_person,
};

/// What keeps the bytes of a pass's window counted while a job reads it.
pub(crate) type WindowHold = (
    Arc<[host_runtime::wire::ByteCharge]>,
    Option<Arc<PageApplyGuard>>,
);

/// What is asked of a route's session.
#[derive(Clone, Copy)]
pub(crate) enum Asks<'a> {
    /// The anchors of its summaries, by `transform.boundary`. A root asks for them ahead of its first transform, so the
    /// question goes by the person alone: it resolves no root and proves none.
    Discovery,
    Request,
    Pass(&'a TransformRequest, &'a WindowHold),
}

/// The methods that go by no session of the daemon's. A `transform` is settled by its window, behind its decode.
const BY_NO_SESSION: [&str; 5] = [
    "kernel.",
    "retrieval.",
    "review.",
    "search.",
    "memory.capture",
];

impl SessionBinding {
    /// The id that the harness gives the route's session.
    pub(crate) fn harness_session(&self) -> &str {
        harness_session(&self.session).0
    }
}

impl HandlerCore {
    /// Gives `named`, the session id of a request on `channel`, the name of the route's session where the two are the
    /// harness's id and a session of the person's own. Any other value stays, and the handlers refuse it as ever.
    pub(crate) fn name_session(&self, channel: RouteHandle, named: &mut String) {
        let bindings = self.bindings.lock().expect("bindings mutex");
        if let Some(binding) = bindings.get(&channel)
            && let (id, Some(_)) = harness_session(&binding.session)
            && id == named
        {
            named.clone_from(&binding.session);
        }
    }

    /// `request` as its handler reads it: behind [`Self::settle_session`] where its method goes by a session, with the name
    /// of the route's session in the place of the harness's id.
    pub(crate) async fn by_its_session(&self, channel: RouteHandle, mut request: Value) -> Value {
        let method = request.get("method").or_else(|| request.get("kind"));
        let method = method.and_then(Value::as_str).unwrap_or_default();
        if method != "transform"
            && !BY_NO_SESSION
                .iter()
                .any(|family| method.starts_with(family))
        {
            let asks = match method {
                "transform.boundary" => Asks::Discovery,
                _ => Asks::Request,
            };
            self.settle_session(channel, asks).await;
        }
        if let Some(Value::String(named)) = request.get_mut("session_id") {
            self.name_session(channel, named);
        }
        request
    }

    /// Binds the route of a named person to the session that answers it, and gives that session's name. The choice stands
    /// while this process holds the session proven on the route's root with that person's mark there, and is made anew
    /// ahead of each other request. A question that fails, or that another person's first pass overtakes, leaves the
    /// route as it is: the handler asks the lineage rule again and answers by it.
    pub(crate) async fn settle_session(
        &self,
        channel: RouteHandle,
        asks: Asks<'_>,
    ) -> Option<String> {
        let binding = {
            let bindings = self.bindings.lock().expect("bindings mutex");
            let binding = bindings.get(&channel)?;
            binding.principal.as_ref()?;
            binding.clone()
        };
        let reader = binding.reader();
        if self.process_serves(&binding.session, &reader, true) {
            return Some(binding.session);
        }
        let name = (self.session_of(binding.harness_session(), &reader, asks)).await?;
        if name != binding.session {
            let mut bindings = self.bindings.lock().expect("bindings mutex");
            bindings.move_route(&channel, &binding.session, &name);
        }
        Some(name)
    }

    /// The name of the session with the harness's id `id` that the route of `reader` is answered by: the one that is proven
    /// on the route's root. Where none is, and the person has one on another root, that one answers a discovery and a pass
    /// whose window shows its conversation, and the lineage rule refuses it to every other request. A pass that shows
    /// another conversation, and each request where the person has none, goes to a session without lineage: the one with the
    /// id for its name, or the person's own in the route's project where that name is another session's.
    pub(crate) async fn session_of(
        &self,
        id: &str,
        reader: &kernel_routes::ProjectBinding,
        asks: Asks<'_>,
    ) -> Option<String> {
        let person = reader.principal_term()?;
        let stored = match self.store() {
            Some(store) => {
                let id = id.to_owned();
                let stored = kernel_routes::blocking(move || store.sessions_of_id(&id));
                stored.await.ok()?.ok()?
            }
            None => BTreeMap::new(),
        };
        let own = own_session(id, &reader.reader_key());
        let is_hers = |name: &&String| {
            let of = harness_session(name).1;
            **name != own && of.is_some_and(|key| key.ends_with(person))
        };
        let mut names: Vec<String> = stored.keys().filter(is_hers).cloned().collect();
        names.insert(0, own.clone());
        // The store's marks refuse by themselves, as in the lineage rule.
        let mut marks = stored.get(id).cloned().unwrap_or_default();
        let mut is_anothers = refuses_person(&marks, person);
        marks.extend(self.process_marks(id));
        is_anothers |= refuses_person(&marks, person);
        if !is_anothers {
            names.push(id.to_owned());
        }
        if let Asks::Discovery = asks {
            let is_known = |name: &String| name == id || stored.contains_key(name);
            return Some(names.into_iter().find(is_known).unwrap_or(own));
        }
        let (mut elsewhere, mut is_free) = (Vec::new(), false);
        for name in names {
            let is_stored = stored.contains_key(&name);
            let lineage = self.read_lineage(&name, reader, is_stored, LINEAGE_WAIT);
            match lineage.await.ok()? {
                Some(true) => return Some(name),
                Some(false) => elsewhere.push(name),
                None => is_free |= name == id,
            }
        }
        if let Asks::Pass(request, held) = asks {
            let store = self.store()?;
            for name in &elsewhere {
                if self.window_shows(&store, name, request, held).await.ok()? {
                    return Some(name.clone());
                }
            }
            elsewhere.clear();
        }
        let free = if is_free { id.to_owned() } else { own };
        Some(elsewhere.into_iter().next().unwrap_or(free))
    }

    /// Whether the window of `request` shows the conversation that `store` holds as the session `name`. `held` is what keeps
    /// the window's bytes counted: the job that reads it outlives a request that is dropped, so it holds a share until it
    /// is over.
    pub(crate) async fn window_shows(
        &self,
        store: &Arc<MemoryStore>,
        name: &str,
        request: &TransformRequest,
        held: &WindowHold,
    ) -> Result<bool, crate::PreparedOutcome> {
        let (store, name) = (Arc::clone(store), name.to_owned());
        let (messages, held) = (request.messages.clone(), held.clone());
        let shows = move || {
            let shown = crate::transform::window_shows_session(&store, &name, messages);
            drop(held);
            shown
        };
        let shown = kernel_routes::blocking(shows).await;
        shown
            .ok()
            .and_then(Result::ok)
            .ok_or_else(crate::store_unavailable_error)
    }

    /// Names in the descent of a person's pass the sessions that are the person's, as [`Self::session_of`] has them.
    pub(crate) async fn name_priors(
        &self,
        reader: &kernel_routes::ProjectBinding,
        request: &mut TransformRequest,
    ) {
        if !request.lineage_switched || reader.principal_term().is_none() {
            return;
        }
        let mut names = BTreeMap::new();
        let target = request.session_id.clone();
        names.insert(harness_session(&target).0.to_owned(), target.clone());
        let hops = request.constituents.iter();
        let ids: BTreeSet<String> = hops
            .flat_map(|(prior, next, _)| [prior, next])
            .chain([&request.prior_conversation_key])
            .cloned()
            .collect();
        for id in ids {
            if !names.contains_key(&id)
                && let Some(name) = self.session_of(&id, reader, Asks::Request).await
            {
                names.insert(id, name);
            }
        }
        let rename = |id: &mut String| {
            if let Some(name) = names.get(id) {
                id.clone_from(name);
            }
        };
        rename(&mut request.prior_conversation_key);
        for (prior, next, _) in &mut request.constituents {
            rename(prior);
            rename(next);
        }
    }
}
