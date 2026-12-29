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

use std::borrow::Cow;

use super::*;
use crate::harness_sources::{QUESTION_ANSWER_ID, QUESTION_TOOL};

/// The most that one route holds, in fragments and in the bytes of their texts and of what stands beside them.
const MAX_FRAGMENTS: usize = 64;
const MAX_BYTES: usize = 1024 * 1024;

/// One message of a request, with the charge for its time in the hold.
pub(super) struct Offered {
    pub(super) queue: Arc<Queue>,
    pub(super) message: CaptureMessage,
    pub(super) beside: OfferedBeside,
    pub(super) _charge: Option<ByteCharge>,
}

impl Offered {
    pub(super) fn enqueue(
        &self,
        store: &MemoryStore,
    ) -> Result<CaptureEnqueue, memory_store::MemoryStoreError> {
        store.enqueue_memory_capture_fragment(
            CaptureSource {
                project: &self.queue.project,
                harness: &self.queue.harness,
                session_id: &self.queue.session,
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
pub(super) struct Queue {
    pub(super) project: String,
    pub(super) harness: String,
    pub(super) session: String,
}

/// The hold of one bound route. Only the route's own entry keeps it, so a hand-in that outlives the route leaves nothing.
pub(crate) type RouteHold = Arc<Mutex<Hold>>;

pub(crate) fn lock_hold(hold: &RouteHold) -> std::sync::MutexGuard<'_, Hold> {
    hold.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
pub(crate) struct Hold {
    fragments: Vec<Arc<Offered>>,
    /// What the newest committed pass of the session showed.
    shown: Arc<Shown>,
}

/// What a pass shows of its messages once it has committed.
#[derive(Default)]
pub(crate) struct Shown {
    session: String,
    /// Whether an assistant's or a person's message is a transient answer, by [`key`] of its id. A call of an answer stands here by its own id.
    is_transient: HashMap<u128, bool>,
    /// When the newest of them was made.
    through_ms: Option<i64>,
    _charge: Option<ByteCharge>,
}

/// The first half of the SHA-256 of an id, which stands in the id of a fragment of a long message.
fn key(id: &str) -> u128 {
    let hash = match id.split_once(':') {
        Some((hash, _)) if cite::is_hashed_source_id(id) => Cow::Borrowed(hash),
        _ => Cow::Owned(crate::sha256_hex(id.as_bytes())),
    };
    u128::from_str_radix(&hash[..32], 16).expect("32 hex digits")
}

impl Shown {
    /// Where `reserve` has no room for each message, the answers alone are kept, and what is offered of another waits for a later pass.
    pub(crate) fn of(
        request: &crate::transform::TransformRequest,
        reserve: &dyn ResidentReserve,
    ) -> Self {
        let answers = &request.transient_answers;
        let mut shown = Self {
            session: request.session_id.clone(),
            _charge: reserve
                .try_reserve(request.messages.len() * 2 * std::mem::size_of::<(u128, bool)>()),
            ..Self::default()
        };
        for message in &request.messages {
            shown.through_ms = shown.through_ms.max(message.ck.meta.created_at_ms);
            let is_transient = answers.include(&message.mid);
            // A message whose step has not ended can still come to hold an answer.
            if !is_transient && (shown._charge.is_none() || answers.is_not_ended(&message.mid)) {
                continue;
            }
            shown.is_transient.insert(key(&message.mid), is_transient);
            let calls = message.ck.content().iter().filter(|_| is_transient);
            let calls = calls.filter_map(|block| match block.kind() {
                memory_store::BlockKind::ToolCall { id, .. } => Some((key(id), true)),
                _ => None,
            });
            shown.is_transient.extend(calls);
        }
        shown
    }

    fn is_transient(&self, id: &str) -> Option<bool> {
        self.is_transient.get(&key(id)).copied()
    }
}

impl Hold {
    /// An empty hold for another route of the session, which knows what the passes have shown.
    pub(crate) fn beside(&self) -> RouteHold {
        Arc::new(Mutex::new(Self {
            fragments: Vec::new(),
            shown: Arc::clone(&self.shown),
        }))
    }

    /// The part of `offered` that can be queued now. What is transient is passed over, and what no pass has shown is held.
    pub(super) fn sort(
        &mut self,
        route: RouteHandle,
        tools: &crate::transient::TransientTools,
        offered: Vec<Offered>,
    ) -> Vec<Offered> {
        let asks = tools.matches(QUESTION_TOOL);
        let mut ready = Vec::with_capacity(offered.len());
        for fragment in offered {
            let id = fragment.message.id.as_str();
            if asks && id.starts_with(QUESTION_ANSWER_ID) {
                continue;
            }
            let needs_a_pass = match fragment.message.role {
                CaptureRole::Assistant => true,
                CaptureRole::User => asks && cite::is_hashed_source_id(id),
            };
            match self.shown.is_transient(id) {
                Some(true) if needs_a_pass => {}
                None if needs_a_pass => self.take(fragment, route),
                _ => ready.push(fragment),
            }
        }
        ready
    }

    /// Takes in what a committed pass has shown, and gives what is held and can be queued now.
    fn show(&mut self, shown: &Arc<Shown>) -> Vec<Arc<Offered>> {
        self.shown = Arc::clone(shown);
        let is_transient = |held: &Arc<Offered>| shown.is_transient(&held.message.id);
        (self.fragments).retain(|held| is_transient(held) != Some(true));
        let ready = self.fragments.iter();
        ready
            .filter(|held| is_transient(held) == Some(false))
            .cloned()
            .collect()
    }

    /// Whether `id` names a transient answer, or a call that stands in one.
    pub(crate) fn is_of_an_answer(&self, id: &str) -> bool {
        self.shown.is_transient(id) == Some(true)
    }

    /// Holds `fragment`, in the place of an earlier offer of it. A full hold first gives up what stands behind the session's window, which no pass shows any more, and then `fragment` itself.
    fn take(&mut self, fragment: Offered, route: RouteHandle) {
        (self.fragments).retain(|held| held.message.id != fragment.message.id);
        let has_room = |fragments: &[Arc<Offered>]| {
            let held: usize = fragments.iter().map(|held| held.bytes()).sum();
            fragments.len() < MAX_FRAGMENTS && held + fragment.bytes() <= MAX_BYTES
        };
        if !has_room(&self.fragments) {
            let shown = &self.shown;
            self.fragments.retain(|held| {
                let said_at_ms = held.beside.said_at_ms;
                shown.is_transient(&held.message.id).is_some()
                    || said_at_ms.is_none_or(|said| Some(said) > shown.through_ms)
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

impl HandlerCore {
    /// Queues what is held for the session of a committed pass and what the pass has shown to be no transient answer. A fragment that the queue has no room for, or that comes while the user's file says nothing, waits for the next pass.
    pub(crate) fn queue_shown_fragments(&self, binding: &SessionBinding, shown: Shown) {
        let shown = Arc::new(shown);
        let holds = (self.bindings.lock().expect("bindings mutex")).holds_of(&shown.session);
        let ready: Vec<_> = holds
            .into_iter()
            .flat_map(|hold| {
                let ready = lock_hold(&hold).show(&shown);
                ready.into_iter().map(move |held| (Arc::clone(&hold), held))
            })
            .collect();
        let Some(store) = self.store().filter(|_| !ready.is_empty()) else {
            return;
        };
        let gate = Arc::clone(&self.capture_commit_gate);
        let consent = (self.capture_consent).for_session(&binding.config.session_keys);
        let _ = self.admission().spawn_blocking(move || {
            // A look can last, so it stands ahead of the gate that a deletion waits for.
            let word = consent.word();
            let deleted = gate.lock().unwrap_or_else(PoisonError::into_inner);
            for (hold, fragment) in ready {
                let is_done = match &word {
                    CaptureWord::Yes { read_from, .. }
                        if !deleted.contains(&shown.session)
                            && read_from.takes(fragment.beside.said_at_ms) =>
                    {
                        match fragment.enqueue(&store) {
                            Ok(CaptureEnqueue::Full) => return,
                            enqueued => enqueued.is_ok(),
                        }
                    }
                    CaptureWord::Yes { .. } | CaptureWord::No { .. } => true,
                    _ => return,
                };
                if is_done {
                    (lock_hold(&hold).fragments).retain(|held| !Arc::ptr_eq(held, &fragment));
                }
            }
        });
    }
}
