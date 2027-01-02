//! What `memory.capture` offers on a route with transient tools ([`crate::transient`]), in a session that has withheld
//! something, or where the session has lineage on another root or for another person alone, until a pass has shown whose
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

use host_runtime::wire::ByteBudget;

use super::*;
use crate::codec::pi::given_files_place;
use crate::harness_sources::QUESTION_ANSWER_ID;
use crate::repeated_lines::{self, Lines, Words};
use crate::tool_vocabulary::QUESTION_TOOL;
use crate::transient::{FILE_TOOL, TransientTools};

/// The most that one route holds, in fragments and in the bytes of their texts and of what stands beside them.
const MAX_FRAGMENTS: usize = 64;
const MAX_BYTES: usize = 1024 * 1024;
/// The most that all routes hold, with what the passes have shown.
pub(super) const RETAINED_BYTES_BOUND: u64 = 32 * 1024 * 1024;
/// How many messages that have left the window a session's passes are remembered to have shown.
const MAX_KEPT_CLASSES: usize = 8 * 1024;

/// What all holds are charged to. Behind it no hold takes more, so none takes the room that a pass needs.
pub(crate) fn hold_budget() -> ByteBudget {
    ByteBudget::new(RETAINED_BYTES_BOUND)
}

/// One message of a request, with the charge for its time in the hold.
pub(super) struct Offered {
    pub(super) queue: Arc<Queue>,
    pub(super) message: CaptureMessage,
    pub(super) beside: OfferedBeside,
    pub(super) charge: Option<ByteCharge>,
}

impl Offered {
    /// Queues the message, but for what the passes have `shown` it to repeat, and nothing where no other word is left.
    pub(super) fn enqueue(
        &self,
        store: &MemoryStore,
        shown: &Shown,
    ) -> Result<Option<CaptureEnqueue>, memory_store::MemoryStoreError> {
        let (lead, text, tail) = (&self.beside.lead, &self.message.text, &self.beside.tail);
        // Nothing is cut out of what the person wrote, whatever id it has.
        let is_hers = self.message.role == CaptureRole::User;
        let words = keys_of(&self.message.id).filter_map(|key| shown.repeated.get(&key));
        let words = words.filter(|_| !is_hers).flat_map(|words| words.iter());
        let words: Vec<&str> = words.map(|word| &**word).collect();
        let cut = (!words.is_empty()).then(|| {
            let whole = [&**lead, text, tail].concat();
            let places = Lines::of_words(words.into_iter()).places_in(&whole);
            let at = lead.len()..lead.len() + text.len();
            repeated_lines::without(&places, &whole, at)
        });
        if cut.as_deref().is_some_and(repeated_lines::is_bare) {
            return Ok(None);
        }
        let enqueued = store.enqueue_memory_capture_fragment(
            CaptureSource {
                project: &self.queue.project,
                harness: &self.queue.harness,
                session_id: &self.queue.session,
                message_id: &self.message.id,
                role: match self.message.role {
                    CaptureRole::User => "user",
                    CaptureRole::Assistant => "assistant",
                },
                text: cut.as_ref().unwrap_or(text),
            },
            BesideFragment { lead, tail },
            self.beside.said_at_ms,
            now_ms(),
        );
        enqueued.map(Some)
    }

    /// Takes what was read of the files that the user gave with a message of Pi out of its text, where `tools` take it for a
    /// result, and answers whether words are left. A part has its own share taken out, where its lead begins with the message,
    /// as the files do: that is so for about the first 80 KiB, and a file that no closing in sight ends goes on behind them. A
    /// later part shows no opening, and what it holds is kept.
    pub(super) fn cut_given_files(&mut self, tools: &TransientTools) -> bool {
        let is_a_persons = self.queue.harness == "pi" && self.message.role == CaptureRole::User;
        if !is_a_persons || !tools.matches(FILE_TOOL) {
            return true;
        }
        let (lead, text, tail) = (&self.beside.lead, &mut self.message.text, &self.beside.tail);
        let (id, begins) = (&self.message.id, format!(":{}", lead.len()));
        if cite::is_hashed_source_id(id) && !id.ends_with(&begins) {
            return true;
        }
        // The plugin cuts the tail at the beginning of a character, so a full one can lack up to three bytes.
        let goes_on = tail.len() + 3 >= FRAGMENT_CONTEXT_BYTES;
        let Some(place) = given_files_place(&[lead, &**text, tail].concat(), goes_on) else {
            return true;
        };
        let share = |at: usize| at.saturating_sub(lead.len()).min(text.len());
        let share = share(place.start)..share(place.end);
        let is_left = share.len() < text.len();
        if let Some(cut) = crate::wire::with_its_size(text, &share) {
            *text = cut;
        }
        is_left
    }

    fn bytes(&self) -> usize {
        self.message.text.len() + self.beside.lead.len() + self.beside.tail.len()
    }
}

/// Whose queue a route's fragments go into, and by which word of the user's.
pub(super) struct Queue {
    pub(super) project: String,
    /// [`capture_queues`] of the route: `project`, and behind its directory's removal the queue of the directory's own name.
    pub(super) queues: Vec<String>,
    pub(super) harness: String,
    pub(super) session: String,
    pub(super) consent: UserConsent<CaptureWord>,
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

/// What a pass shows of its messages once it has committed, and what earlier ones showed of those that its window has no more.
#[derive(Default)]
pub(crate) struct Shown {
    /// Whether an assistant's or a person's message is a transient answer, by [`key`] of its id.
    is_transient: HashMap<u128, bool>,
    /// What those of the model's repeat of a transient result, by the same keys.
    repeated: HashMap<u128, Words>,
    /// What the pass's look for repeated lines found, for the next one.
    pub(crate) looked: Arc<repeated_lines::Looked>,
    /// When the oldest message of the window was made. No later pass shows one from before it.
    from_ms: Option<i64>,
    _charge: Option<ByteCharge>,
}

/// The first half of the SHA-256 of an id, which stands in the id of a fragment of a long message.
fn key(hash: &str) -> u128 {
    u128::from_str_radix(&hash[..32], 16).expect("32 hex digits")
}

/// The keys of the messages that `id` can name: its own, and that of the message of which it names a part.
fn keys_of(id: &str) -> impl Iterator<Item = u128> {
    let whole = id.split_once(':').filter(|_| cite::is_hashed_source_id(id));
    let own = key(&crate::sha256_hex(id.as_bytes()));
    std::iter::once(own).chain(whole.map(|(hash, _)| key(hash)))
}

impl Shown {
    /// Where `budget` has no room, the pass shows nothing, and what is offered waits for a later one.
    pub(crate) fn of(
        request: &crate::transform::TransformRequest,
        budget: &ByteBudget,
        earlier: &Self,
    ) -> Self {
        let answers = &request.transient_answers;
        let entries = request.messages.len() + earlier.is_transient.len().min(MAX_KEPT_CLASSES);
        let said = request.messages.iter();
        let said = said.filter(|message| message.ck.role == "assistant");
        let said = said.filter_map(|message| {
            let words = answers.words_of(&message.mid)?;
            Some((
                key(&crate::sha256_hex(message.mid.as_bytes())),
                Arc::clone(words),
            ))
        });
        let mut repeated: HashMap<_, _> = said.collect();
        for (id, words) in earlier.repeated.iter().take(MAX_KEPT_CLASSES) {
            repeated.entry(*id).or_insert_with(|| Arc::clone(words));
        }
        let words = repeated.values().map(repeated_lines::heap_bytes_of);
        let bytes = entries * 2 * size_of::<(u128, bool)>()
            + repeated.len() * 2 * size_of::<(u128, Words)>()
            + words.sum::<usize>()
            + repeated_lines::heap_bytes(&answers.looked);
        let Some(charge) = budget.try_charge(bytes) else {
            return Self::default();
        };
        let made = request.messages.iter();
        let made = made.filter_map(|message| message.ck.meta.created_at_ms);
        let mut is_transient = HashMap::with_capacity(entries);
        for message in &request.messages {
            let id = key(&crate::sha256_hex(message.mid.as_bytes()));
            let is_an_answer = answers.is_an_answer(&message.mid);
            // A message whose step has not ended can still come to hold an answer.
            if is_an_answer || !answers.is_not_ended(&message.mid) {
                is_transient.insert(id, is_an_answer);
            }
        }
        for (id, was_transient) in earlier.is_transient.iter().take(MAX_KEPT_CLASSES) {
            is_transient.entry(*id).or_insert(*was_transient);
        }
        Self {
            is_transient,
            repeated,
            looked: Arc::clone(&answers.looked),
            from_ms: made.min(),
            _charge: Some(charge),
        }
    }

    /// An id can be a message's own or, in the form of one, a part's of the message whose hash it holds. The answer among the two counts.
    fn is_transient(&self, id: &str) -> Option<bool> {
        let classes = keys_of(id).filter_map(|key| self.is_transient.get(&key).copied());
        classes.max()
    }
}

impl Hold {
    /// An empty hold for another route of the session and the same list, which knows what the passes have shown.
    pub(crate) fn beside(&self) -> RouteHold {
        Arc::new(Mutex::new(Self {
            fragments: Vec::new(),
            shown: Arc::clone(&self.shown),
        }))
    }

    pub(crate) fn shown(&self) -> Arc<Shown> {
        Arc::clone(&self.shown)
    }

    /// Drops what is held for the queues of `project`, those of its principals among them.
    pub(crate) fn drop_of(&mut self, project: &str) {
        self.fragments.retain(|held| {
            let rest = held.queue.project.strip_prefix(project);
            !rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
        });
    }

    #[cfg(test)]
    pub(crate) fn held_ids(&self) -> Vec<String> {
        let held = self.fragments.iter();
        held.map(|held| held.message.id.clone()).collect()
    }

    /// The part of `offered` that can be queued now. What is transient is passed over, and what no pass has shown is held.
    pub(super) fn sort(
        &mut self,
        route: RouteHandle,
        tools: &crate::transient::TransientTools,
        budget: &ByteBudget,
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
                Some(true) => {}
                None if needs_a_pass => self.take(fragment, route, budget),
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

    /// Holds `fragment`, in the place of an earlier offer of it. A full hold first gives up what was said before the oldest message of the session's window, which no pass shows any more, and then `fragment` itself.
    fn take(&mut self, mut fragment: Offered, route: RouteHandle, budget: &ByteBudget) {
        let is_another = |held: &Arc<Offered>| held.message.id != fragment.message.id;
        let has_room = |fragments: &[Arc<Offered>]| {
            let others = fragments.iter().filter(|held| is_another(held));
            let (count, held) = others.fold((0, 0), |(count, bytes), held| {
                (count + 1, bytes + held.bytes())
            });
            count < MAX_FRAGMENTS && held + fragment.bytes() <= MAX_BYTES
        };
        if !has_room(&self.fragments) {
            let shown = &self.shown;
            self.fragments.retain(|held| {
                let said_at_ms = held.beside.said_at_ms;
                shown.is_transient(&held.message.id).is_some()
                    || said_at_ms.is_none_or(|said| Some(said) >= shown.from_ms)
            });
        }
        let ids = fragment.message.id.len() + fragment.queue.bytes();
        let bytes = fragment.bytes() + ids + std::mem::size_of::<Offered>();
        let charge = has_room(&self.fragments).then(|| budget.try_charge(bytes));
        if let Some(Some(charge)) = charge {
            self.fragments.retain(is_another);
            fragment.charge = Some(charge);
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

impl Queue {
    fn bytes(&self) -> usize {
        let keys = self.project.len() + self.queues.iter().map(String::len).sum::<usize>();
        keys + self.harness.len() + self.session.len() + std::mem::size_of::<Self>()
    }
}

impl HandlerCore {
    /// Whether something waits for a pass on a route of the session of `binding` that has the same list and person.
    pub(crate) fn holds_a_fragment(&self, binding: &SessionBinding) -> bool {
        let bindings = self.bindings.lock().expect("bindings mutex");
        let holds = bindings.holds_of(binding);
        holds
            .iter()
            .any(|hold| !lock_hold(hold).fragments.is_empty())
    }

    /// Queues what is held for the session of a pass and what the pass has `shown`, or an earlier one where it did not commit, to be no transient answer, on each route of the same list and person. A fragment that the queue has no room for, or that comes while the user's file says nothing, waits for the next pass.
    pub(crate) fn queue_shown_fragments(&self, binding: &SessionBinding, shown: Option<Shown>) {
        let shown = shown.map(Arc::new);
        let session = binding.session.clone();
        let is_on = capture_enabled(binding);
        let mut ready = Vec::new();
        {
            // A route that binds meanwhile waits here, and then begins with what is shown now.
            let bindings = self.bindings.lock().expect("bindings mutex");
            for hold in bindings.holds_of(binding) {
                let mut held = lock_hold(&hold);
                let by = shown.clone().unwrap_or_else(|| held.shown());
                let shown = held.show(&by);
                if !is_on {
                    held.fragments
                        .retain(|held| !shown.iter().any(|shown| Arc::ptr_eq(held, shown)));
                } else if !shown.is_empty() {
                    drop(held);
                    ready.push((hold, by, shown));
                }
            }
        }
        let Some(store) = self.store().filter(|_| !ready.is_empty()) else {
            return;
        };
        // A drain of these queues waits for the task.
        let pins: Vec<_> = {
            let mut memo = self.capture_memo.lock().expect("capture memo mutex");
            let projects = ready
                .iter()
                .map(|(.., shown)| shown[0].queue.project.clone());
            projects
                .map(|project| {
                    memo.admit(&project);
                    MemoPin {
                        epoch: memo.epoch(&session_in(&project, &session)),
                        memo: Arc::clone(&self.capture_memo),
                        session: session.clone(),
                        project,
                    }
                })
                .collect()
        };
        let gate = Arc::clone(&self.capture_commit_gate);
        let routes = Arc::clone(&self.bindings);
        let _ = self.admission().spawn_blocking(move || {
            let _pins = pins;
            // A look can last, so each stands ahead of the gate that a deletion waits for. A hold is one route's, of one word.
            let ready: Vec<_> = ready
                .into_iter()
                .map(|(hold, by, shown)| (shown[0].queue.consent.word(), hold, by, shown))
                .collect();
            let deleted = gate.lock().unwrap_or_else(PoisonError::into_inner);
            for (word, hold, by, shown) in ready {
                let read_from = match word {
                    CaptureWord::Yes { read_from, .. } => Some(read_from),
                    CaptureWord::No { .. } => None,
                    CaptureWord::Unanswered | CaptureWord::Failed => continue,
                };
                // Under the gate, as at an offer: what was said ahead of the last restore of the fragments' own project is
                // passed over. A route of another project can hold them, and the project's digest opens the queue's name.
                let digest = shown[0].queue.project.split(':').next().unwrap_or_default();
                let last_restore = switch::LastRestore {
                    bindings: Arc::clone(&routes),
                    digest: digest.to_owned(),
                };
                let read_from = read_from.and_then(|from| last_restore.floor(from));
                // Behind the user's word and the floor: a mark that cannot be read keeps nothing that a no ends.
                let queues = &shown[0].queue.queues;
                let keeps_out = read_from.map(|_| deleted.keeps_out(&store, &session, queues));
                let Ok(keeps_out) = keeps_out.transpose() else {
                    reportln!("daemon: memory capture could not read a deletion's mark; what a route holds waits for the next pass");
                    continue;
                };
                for fragment in shown {
                    let is_it = |held: &Arc<Offered>| Arc::ptr_eq(held, &fragment);
                    // An end of the route, an erase of the project or a task ahead of this one can have taken it.
                    if !lock_hold(&hold).fragments.iter().any(is_it) {
                        continue;
                    }
                    let said_at_ms = fragment.beside.said_at_ms;
                    let is_read = read_from.is_some_and(|from| from.takes(said_at_ms));
                    let is_kept_out = (keeps_out.as_ref()).is_some_and(|keeps| keeps(said_at_ms));
                    let is_done = match is_read && !is_kept_out {
                        true => match fragment.enqueue(&store, &by) {
                            Ok(Some(CaptureEnqueue::Full)) => return,
                            enqueued => enqueued.is_ok(),
                        },
                        false => true,
                    };
                    if is_done {
                        lock_hold(&hold).fragments.retain(|held| !is_it(held));
                    }
                }
            }
        });
    }
}
