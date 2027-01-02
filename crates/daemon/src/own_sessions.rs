//! The one door at which a request gets its session.
//!
//! A harness names a session by an id. The daemon keeps the first session of an id under the id ([`first_session`]). Where
//! a route that names another person made that one, or one of another project did and the route's own pass shows another
//! conversation, the route's session is another one, which the daemon keeps under a name of its own ([`own_session`]).
//!
//! Each request is given that name ahead of its handler ([`HandlerCore::by_its_session`]), and a `transform` by its window
//! ([`HandlerCore::settle_session`]). Behind the door the name is the session: every handler, table, queue and memo takes it
//! as it is. An answer that names the route's session gives the harness's id back ([`SessionBinding::harness_session`]).

use std::collections::BTreeMap;
use std::sync::Arc;

use host_runtime::handler::RouteHandle;
use memory_store::{MemoryStore, first_session, harness_session, marked_root, own_session};
use serde_json::Value;

use crate::transform::TransformRequest;
use crate::{
    HandlerCore, LINEAGE_WAIT, PageApplyGuard, PreparedOutcome, SessionBinding, kernel_routes,
    refuses_person,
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
    /// question goes by the stored values alone: it resolves no root and proves none.
    Discovery,
    Request,
    /// A `session.delete`. It is refused, as it was, where the person has no session of the id and another person has the
    /// first: it would delete nothing, and its harness sends one that is refused once more, under the name of that time.
    Delete,
    /// A page of a `transform`, whose window is not whole yet.
    Page,
    Pass(&'a TransformRequest, &'a WindowHold),
}

/// The sessions that the store keeps for one id, each with the values of its lineage rows.
type Stored = BTreeMap<String, Vec<std::path::PathBuf>>;

impl SessionBinding {
    /// The id that the harness gives the route's session.
    pub(crate) fn harness_session(&self) -> &str {
        harness_session(&self.session).0
    }

    /// Whether the two routes can be of one session, as far as their binds tell. A route that names nobody is of the first
    /// session of its id alone.
    pub(crate) fn can_share_session(&self, other: &Self) -> bool {
        let is_own = |bound: &Self| harness_session(&bound.session).1.is_some();
        self.harness == other.harness
            && self.harness_session() == other.harness_session()
            && match (&self.principal, &other.principal) {
                (Some(one), Some(other)) => one == other,
                _ => !is_own(self) && !is_own(other),
            }
    }
}

/// Those of `stored` that are sessions of the person whose term is `person`.
pub(crate) fn sessions_of_person<'a>(
    stored: &'a Stored,
    person: &'a str,
) -> impl Iterator<Item = &'a String> {
    let is_theirs = move |(name, values): &(&String, &Vec<_>)| match harness_session(name).1 {
        Some(reader) => reader.ends_with(person),
        None => !refuses_person(&marks_of(values), person),
    };
    stored.iter().filter(is_theirs).map(|(name, _)| name)
}

fn marks_of(values: &[std::path::PathBuf]) -> Vec<std::path::PathBuf> {
    let marks = values
        .iter()
        .filter(|value| memory_store::marked_person(value).is_some());
    marks.cloned().collect()
}

impl HandlerCore {
    /// Gives `named`, the session id of a request on `channel`, the daemon's name of the route's session where it is the
    /// harness's id of it. Any other value stays, and the handlers refuse it as ever.
    pub(crate) fn name_session(&self, channel: RouteHandle, named: &mut String) {
        let bindings = self.bindings.lock().expect("bindings mutex");
        let bound = bindings.get(&channel);
        if let Some(bound) = bound.filter(|bound| bound.harness_session() == named) {
            named.clone_from(&bound.session);
        }
    }

    /// `request` as its handler reads it, with the daemon's name of the route's session in the place of the harness's id.
    pub(crate) async fn by_its_session(
        &self,
        channel: RouteHandle,
        mut request: Value,
    ) -> Result<Value, PreparedOutcome> {
        let method = request.get("method").or_else(|| request.get("kind"));
        let method = method.and_then(Value::as_str).unwrap_or_default();
        let asks = match method {
            // Its answer is the request.
            "echo" => return Ok(request),
            "transform" if !crate::has_transform_page_fields(&request) => None,
            "transform" => Some(Asks::Page),
            "transform.boundary" => Some(Asks::Discovery),
            "session.delete" => Some(Asks::Delete),
            // These answer also where no store does.
            "health" | "status" | "diagnostics" if request.get("session_id").is_none() => None,
            "kernel.commit" => Some(Asks::Request),
            _ => {
                let is_of =
                    |families: &[&str]| families.iter().any(|family| method.starts_with(family));
                // These go by no session, and the next ones are answered with no store read on a route whose memory is off.
                let goes_by_one = !is_of(&["kernel.", "retrieval.", "review.", "search."])
                    && (!is_of(&["memory_classifier.", "memory.capture"])
                        || self.reads_memory(channel));
                goes_by_one.then_some(Asks::Request)
            }
        };
        if let Some(asks) = asks {
            self.settle_session(channel, asks).await?;
        }
        if let Some(Value::String(named)) = request.get_mut("session_id") {
            self.name_session(channel, named);
        }
        Ok(request)
    }

    fn reads_memory(&self, channel: RouteHandle) -> bool {
        let bindings = self.bindings.lock().expect("bindings mutex");
        bindings.get(&channel).is_none_or(SessionBinding::memory_on)
    }

    /// Binds the route of a named person to the session that answers it, and gives that session's name. The choice stands
    /// while this process holds the session proven on the route's root with that person's mark there, and is made anew
    /// ahead of each other request. Where another person's first pass overtakes the question it leaves the route as it is:
    /// the handler asks the lineage rule again and refuses. A `session.delete` is refused here.
    pub(crate) async fn settle_session(
        &self,
        channel: RouteHandle,
        asks: Asks<'_>,
    ) -> Result<Option<String>, PreparedOutcome> {
        let bound = {
            let bindings = self.bindings.lock().expect("bindings mutex");
            bindings.get(&channel).cloned()
        };
        let Some(binding) = bound.filter(|bound| bound.principal.is_some()) else {
            return Ok(None);
        };
        let reader = binding.reader();
        if self.process_serves(&binding.session, &reader, true) {
            return Ok(Some(binding.session));
        }
        let name = match self
            .session_of(binding.harness_session(), &reader, asks)
            .await
        {
            Err(PreparedOutcome::Error { code, .. })
                if code == "session_unresolved" && !matches!(asks, Asks::Delete) =>
            {
                None
            }
            name => name?,
        };
        if let Some(name) = name.as_ref().filter(|name| **name != binding.session) {
            let mut bindings = self.bindings.lock().expect("bindings mutex");
            bindings.move_route(&channel, &binding.session, name);
        }
        Ok(name)
    }

    /// The name of the session with the harness's id `id` that the route of `reader`, a named person's, is answered by: the
    /// one that is proven on the route's root. Where none is, and the person has one on another root, that one answers a
    /// discovery and a pass whose window shows its conversation, and the lineage rule refuses it to every other request. A
    /// pass that shows another conversation, and each request where the person has none, goes to a session without lineage:
    /// the first one of the id, or the person's own in the route's project where the first one is another session.
    async fn session_of(
        &self,
        id: &str,
        reader: &kernel_routes::ProjectBinding,
        asks: Asks<'_>,
    ) -> Result<Option<String>, PreparedOutcome> {
        let Some(person) = reader.principal_term() else {
            return Ok(None);
        };
        let stored = match self.store() {
            Some(store) => {
                let id = id.to_owned();
                let stored = kernel_routes::blocking(move || store.sessions_of_id(&id)).await;
                (stored.ok().and_then(Result::ok)).ok_or_else(crate::store_unavailable_error)?
            }
            None => Stored::new(),
        };
        let (first, own) = (first_session(id), own_session(id, &reader.reader_key()));
        let mut names = vec![own.clone()];
        let theirs = sessions_of_person(&stored, person);
        names.extend(
            theirs
                .filter(|name| **name != own && **name != first)
                .cloned(),
        );
        // The store's marks refuse by themselves, as in the lineage rule.
        let mut marks = stored
            .get(&first)
            .map_or_else(Vec::new, |values| marks_of(values));
        let mut is_anothers = refuses_person(&marks, person);
        marks.extend(self.process_marks(&first));
        is_anothers |= refuses_person(&marks, person);
        if !is_anothers {
            names.push(first.clone());
        }
        if let Asks::Discovery = asks {
            let here = [
                reader.root().to_path_buf(),
                marked_root(reader.root(), person),
            ];
            let is_here = |name: &&String| {
                let values = stored.get(*name).into_iter().flatten();
                // By their bytes: paths that compare equal can be two values.
                let mut values = values.map(|value| value.as_os_str());
                values.any(|value| here.iter().any(|here| here.as_os_str() == value))
            };
            let is_known = |name: &&String| **name == first || stored.contains_key(*name);
            let found = names
                .iter()
                .find(is_here)
                .or_else(|| names.iter().find(is_known));
            return Ok(Some(found.cloned().unwrap_or(own)));
        }
        let (mut elsewhere, mut is_free) = (Vec::new(), false);
        for name in names {
            let is_stored = stored.contains_key(&name);
            match (self.read_lineage(&name, reader, is_stored, LINEAGE_WAIT)).await? {
                Some(true) => return Ok(Some(name)),
                Some(false) => elsewhere.push(name),
                None => is_free |= name == first,
            }
        }
        let goes_on_in = match (asks, self.store()) {
            (Asks::Pass(request, held), Some(store)) => {
                let mut shown = None;
                for name in elsewhere {
                    if self.window_shows(&store, &name, request, held).await? {
                        shown = Some(name);
                        break;
                    }
                }
                shown
            }
            (Asks::Page, _) => None,
            _ => elsewhere.into_iter().next(),
        };
        Ok(Some(match goes_on_in {
            Some(name) => name,
            None if stored.contains_key(&own) => own,
            None if is_free => first,
            None if matches!(asks, Asks::Delete) => return Err(crate::cross_root_lineage_error()),
            None => own,
        }))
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

    /// Gives the ids in the descent of a pass the names of the sessions that answer them on the route of `reader`.
    pub(crate) async fn name_priors(
        &self,
        reader: &kernel_routes::ProjectBinding,
        request: &mut TransformRequest,
    ) -> Result<(), PreparedOutcome> {
        if !request.lineage_switched {
            return Ok(());
        }
        let target = request.session_id.clone();
        let mut names = BTreeMap::from([(harness_session(&target).0.to_owned(), target)]);
        let hops = request.constituents.iter_mut();
        let ids = hops.flat_map(|(prior, next, _)| [prior, next]);
        for id in ids.chain([&mut request.prior_conversation_key]) {
            let name = match names.get(id) {
                Some(name) => name.clone(),
                None => {
                    let name = self.session_of(id, reader, Asks::Request).await?;
                    let name = name.unwrap_or_else(|| first_session(id));
                    names.insert(id.clone(), name.clone());
                    name
                }
            };
            *id = name;
        }
        Ok(())
    }
}
