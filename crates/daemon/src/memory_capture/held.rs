//! What `memory.capture` offers on a route with transient tools ([`crate::transient`]), until a pass has shown whose
//! words it holds.
//!
//! The model's first answer to a transient result is kept nowhere, and a plugin offers it as any other message. So an
//! assistant's fragment enters the queue only once a committed pass has shown its message to be no such answer. A
//! fragment of one is passed over, and one of a message that no pass has shown waits here, in memory alone. The hold is
//! the route's: it ends with it, with the session's delete and with the process.
//!
//! What a person typed into a listed `question` call of OpenCode stands in its result, so it is passed over too. A long
//! one comes in fragments whose ids are hashes, as those of a long message do, and no pass shows a message of that name.
//! So on a route that lists the tool a person's hashed fragment waits as an assistant's does.

use super::*;

/// The most that one route holds, in fragments and in the bytes of their texts and of what stands beside them.
const MAX_FRAGMENTS: usize = 64;
const MAX_BYTES: usize = 1024 * 1024;

/// OpenCode's tool that asks the person, and how the id of what they typed into it begins.
const QUESTION_TOOL: &str = "question";
const ANSWER_ID_PREFIX: &str = "opencode-question-answer#";

/// One message of a request, with the charge for its time in the hold.
pub(super) struct Offered {
    pub(super) message: CaptureMessage,
    pub(super) beside: OfferedBeside,
    pub(super) _charge: Option<ByteCharge>,
}

impl Offered {
    pub(super) fn enqueue(
        &self,
        store: &MemoryStore,
        queue: &Queue,
    ) -> Result<CaptureEnqueue, memory_store::MemoryStoreError> {
        store.enqueue_memory_capture_fragment(
            CaptureSource {
                project: &queue.project,
                harness: &queue.harness,
                session_id: &queue.session,
                message_id: &self.message.id,
                role: match self.message.role {
                    CaptureRole::User => "user",
                    CaptureRole::Assistant => "assistant",
                },
                text: &self.message.text,
            },
            BesideFragment {
                lead: &self.beside.lead,
                tail: &self.beside.tail,
            },
            now_ms(),
        )
    }

    fn bytes(&self) -> usize {
        self.message.text.len() + self.beside.lead.len() + self.beside.tail.len()
    }
}

/// Whose queue a route's fragments go into.
#[derive(Clone)]
pub(super) struct Queue {
    pub(super) project: String,
    pub(super) harness: String,
    pub(super) session: String,
}

struct RouteHold {
    queue: Queue,
    fragments: Vec<Arc<Offered>>,
}

/// What the last committed pass of a session showed of its messages.
#[derive(Default)]
struct Shown {
    /// Whether a message is a transient answer, by its id. A call of an answer stands here by its own id.
    is_transient: HashMap<String, bool>,
    /// When the newest of them was made.
    through_ms: Option<i64>,
}

impl Shown {
    fn is_transient(&self, id: &str) -> Option<bool> {
        if !cite::is_hashed_source_id(id) {
            return self.is_transient.get(id).copied();
        }
        let hash = id.split_once(':').map(|(hash, _)| hash)?;
        (self.is_transient.iter())
            .find(|(id, _)| crate::sha256_hex(id.as_bytes()) == hash)
            .map(|(_, is_transient)| *is_transient)
    }
}

#[derive(Default)]
pub(crate) struct HeldFragments {
    routes: HashMap<RouteHandle, RouteHold>,
    sessions: HashMap<String, Shown>,
}

impl HeldFragments {
    /// The part of `offered` that can be queued now. What is transient is passed over, and what no pass has shown is held for `route`.
    pub(super) fn sort(
        &mut self,
        route: RouteHandle,
        queue: &Queue,
        tools: &crate::transient::TransientTools,
        offered: Vec<Offered>,
    ) -> Vec<Offered> {
        let shown = self.sessions.entry(queue.session.clone()).or_default();
        let hold = self.routes.entry(route).or_insert_with(|| RouteHold {
            queue: queue.clone(),
            fragments: Vec::new(),
        });
        let asks = tools.matches(QUESTION_TOOL);
        let mut ready = Vec::with_capacity(offered.len());
        for fragment in offered {
            let id = fragment.message.id.as_str();
            if asks && id.starts_with(ANSWER_ID_PREFIX) {
                continue;
            }
            let needs_a_pass = match fragment.message.role {
                CaptureRole::Assistant => true,
                CaptureRole::User => asks && cite::is_hashed_source_id(id),
            };
            match shown.is_transient(id) {
                Some(true) if needs_a_pass => {}
                None if needs_a_pass => hold.take(fragment, shown.through_ms, route),
                _ => ready.push(fragment),
            }
        }
        ready
    }

    /// Takes in what a committed pass over `request` shows, and gives what is held for its session and can be queued now.
    pub(super) fn show(
        &mut self,
        request: &crate::transform::TransformRequest,
    ) -> Vec<(Queue, Arc<Offered>)> {
        let answers = &request.transient_answers;
        let native = request.native_messages.as_deref().unwrap_or_default();
        let mut shown = Shown::default();
        for (index, message) in request.messages.iter().enumerate() {
            shown.through_ms = shown.through_ms.max(message.ck.meta.created_at_ms);
            // A message whose step has not ended can still come to hold an answer.
            if message.ck.role == "assistant"
                && native
                    .get(index)
                    .is_some_and(|row| crate::transient::is_not_ended(row))
            {
                continue;
            }
            let is_transient = answers.include(&message.mid);
            shown.is_transient.insert(message.mid.clone(), is_transient);
            let calls = message.ck.content().iter().filter(|_| is_transient);
            let calls = calls.filter_map(|block| match block.kind() {
                memory_store::BlockKind::ToolCall { id, .. } => Some(id.clone()),
                _ => None,
            });
            shown.is_transient.extend(calls.map(|id| (id, true)));
        }
        let mut ready = Vec::new();
        for hold in self.routes.values_mut() {
            if hold.queue.session != request.session_id {
                continue;
            }
            hold.fragments.retain(|fragment| {
                let is_transient = shown.is_transient(&fragment.message.id);
                if is_transient == Some(false) {
                    ready.push((hold.queue.clone(), Arc::clone(fragment)));
                }
                is_transient != Some(true)
            });
        }
        self.sessions.insert(request.session_id.clone(), shown);
        ready
    }

    /// Lets go of a fragment that the queue has taken.
    fn release(&mut self, taken: &Arc<Offered>) {
        for hold in self.routes.values_mut() {
            hold.fragments.retain(|held| !Arc::ptr_eq(held, taken));
        }
    }

    /// Whether `id` names a transient answer of `session`, or a call that stands in one.
    pub(crate) fn is_of_an_answer(&self, session: &str, id: &str) -> bool {
        let shown = self.sessions.get(session);
        shown.and_then(|shown| shown.is_transient(id)) == Some(true)
    }

    pub(crate) fn end_route(&mut self, route: RouteHandle) {
        self.routes.remove(&route);
    }

    pub(crate) fn end_session(&mut self, session: &str) {
        self.sessions.remove(session);
        self.routes.retain(|_, hold| hold.queue.session != session);
    }
}

impl HandlerCore {
    /// Queues what is held for the session of a pass and what the pass has shown to be no transient answer. A fragment that the queue does not take, or that comes while the user's file says nothing, waits for the next pass.
    pub(crate) fn queue_shown_fragments(
        &self,
        binding: &SessionBinding,
        request: &crate::transform::TransformRequest,
    ) {
        let held = Arc::clone(&self.held_fragments);
        let ready = (held.lock().unwrap_or_else(PoisonError::into_inner)).show(request);
        let Some(store) = self.store().filter(|_| !ready.is_empty()) else {
            return;
        };
        let gate = Arc::clone(&self.capture_commit_gate);
        let consent = (self.capture_consent).for_session(&binding.config.session_keys);
        let _ = self.admission().spawn_blocking(move || {
            // A look can last, so it stands ahead of the gate that a deletion waits for.
            let word = consent.word();
            let deleted = gate.lock().unwrap_or_else(PoisonError::into_inner);
            for (queue, fragment) in ready {
                let is_done = match &word {
                    CaptureWord::Yes { read_from, .. } => {
                        deleted.contains(&queue.session)
                            || !read_from.takes(fragment.beside.said_at_ms)
                            || matches!(
                                fragment.enqueue(&store, &queue),
                                Ok(CaptureEnqueue::Accepted { .. })
                            )
                    }
                    CaptureWord::No { .. } => true,
                    _ => false,
                };
                if is_done {
                    let mut held = held.lock().unwrap_or_else(PoisonError::into_inner);
                    held.release(&fragment);
                }
            }
        });
    }
}

impl RouteHold {
    /// Holds `fragment`, in the place of an earlier offer of it. A full hold first gives up what stands behind the session's window, which no pass shows any more, and then `fragment` itself.
    fn take(&mut self, fragment: Offered, shown_through_ms: Option<i64>, route: RouteHandle) {
        (self.fragments).retain(|held| held.message.id != fragment.message.id);
        let has_room = |fragments: &[Arc<Offered>]| {
            let held: usize = fragments.iter().map(|held| held.bytes()).sum();
            fragments.len() < MAX_FRAGMENTS && held + fragment.bytes() <= MAX_BYTES
        };
        if !has_room(&self.fragments) {
            self.fragments.retain(|held| {
                let said_at_ms = held.beside.said_at_ms;
                said_at_ms.is_none_or(|said| Some(said) > shown_through_ms)
            });
        }
        if has_room(&self.fragments) {
            self.fragments.push(Arc::new(fragment));
        } else {
            reportln!(
                "daemon: the hold of memory.capture is full on route {}:{}; a fragment that no pass has shown is dropped",
                route.channel,
                route.epoch
            );
        }
    }
}
