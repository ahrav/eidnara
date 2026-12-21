//! What `kernel.chain` has walked, kept in the daemon's memory and in no
//! store: for an object of a project, where its backward walk ends and what
//! that walk charges, and for a first id, a member further along its chain. A
//! later lookup replays these facts in place of the walks they came from, so
//! looking up a record whose chain was walked once reads a few rows.
//!
//! The facts hold for good on a store its kernel wrote. The registry is
//! append-only: a row's link and its invalidating commit are each set once,
//! and no row is deleted. A link is written from a live row, by the commit
//! that invalidates it, to a row that is live or that the same commit
//! creates. So the rows that link to an object are fixed once it is
//! invalidated, the ones its creating commit superseded are fixed when that
//! commit closes, and a chain grows only forward from a live head. A typed
//! row never changes its scope. A restore installs another history, and the
//! memo gives up what it learned under the one before.
//!
//! A replay answers what the walk would answer and charges what it would
//! charge. It runs only where each scope the walk tested still names the
//! bound project in the request's snapshot and the walk would stay inside its
//! hop bound, and it spends the walk's rows from the request's total. A fact
//! is kept under its project, so one project's walk never answers on another
//! project's route.

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use kernel::applicability::EvalBudget;
use kernel::{CommitReadIncarnation, KernelStore};

/// Facts of each kind the memo holds before the oldest learned is given up.
pub(crate) const MEMO_ENTRIES: usize = 4_096;

/// The longest object id or scope id a fact may hold, in its key or in its
/// value: the longest key the portable contract names. A walk over a longer
/// one is not remembered.
pub(crate) const MEMO_ID_BYTES: usize = 512;

/// The distinct scopes a fact may rest on; a walk over more is not
/// remembered.
pub(crate) const MEMO_SCOPES: usize = 4;

/// Bytes one fact may retain: its key, the project's digest and an object id,
/// held once for the map and the eviction order; the id in its value; its
/// scopes; and the fixed-size fields and node overhead.
const FACT_BYTES_MAX: u64 =
    (64 + MEMO_ID_BYTES + MEMO_ID_BYTES + MEMO_SCOPES * MEMO_ID_BYTES + 256) as u64;

/// Resident bytes the memo may hold with both kinds of fact at capacity.
pub(crate) const RETAINED_BYTES_BOUND: u64 = 2 * MEMO_ENTRIES as u64 * FACT_BYTES_MAX;

/// Where the backward walk from an object ends and what it costs, fixed once
/// the object's creating commit closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Back {
    pub(crate) first_id: String,
    /// Hops from the object to `first_id`.
    pub(crate) hops: usize,
    /// Rows the walk charges after the rows that link to the object itself:
    /// a live object can still gain such a row, so a replay reads them again.
    pub(crate) rows: usize,
    /// The scopes of the objects the walk stepped onto and of the merge
    /// predecessors it met, up to one more than [`MEMO_SCOPES`].
    pub(crate) scopes: Vec<String>,
}

/// A member `hops` links along the forward walk from a first id: the head a
/// lookup last found from it. A chain only grows, so the member stays on that
/// walk, and a lookup walks on from it over the links added since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Ahead {
    pub(crate) to: String,
    pub(crate) hops: usize,
    /// The tip of the snapshot that walked there. A reader of an older
    /// snapshot may not hold the walk's last links, and does not use it.
    pub(crate) known_at: i64,
    /// The scopes of the objects the walk stepped onto, `to` among them.
    pub(crate) scopes: Vec<String>,
}

/// Adds `scope_id` to the scopes a walk rests on. Past [`MEMO_SCOPES`] one
/// more is kept, which marks the walk as one not to remember.
pub(crate) fn note_scope(scopes: &mut Vec<String>, scope_id: Option<&str>) {
    if let Some(scope_id) = scope_id
        && scopes.len() <= MEMO_SCOPES
        && !scopes.iter().any(|held| held == scope_id)
    {
        scopes.push(scope_id.to_string());
    }
}

/// Whether a fact with these ids and scopes is small enough to keep.
fn keepable(ids: [&str; 2], scopes: &[String]) -> bool {
    let short = |id: &&str| id.len() <= MEMO_ID_BYTES;
    ids.iter().all(short)
        && scopes.len() <= MEMO_SCOPES
        && scopes
            .iter()
            .map(String::as_str)
            .all(|scope_id| short(&scope_id))
}

/// Facts of one kind by key, the oldest learned given up first.
struct Facts<V> {
    held: HashMap<Arc<str>, V>,
    order: VecDeque<Arc<str>>,
}

impl<V> Default for Facts<V> {
    fn default() -> Self {
        Self {
            held: HashMap::new(),
            order: VecDeque::new(),
        }
    }
}

impl<V> Facts<V> {
    fn put(&mut self, key: String, value: V, capacity: usize) {
        if let Some(held) = self.held.get_mut(key.as_str()) {
            *held = value;
            return;
        }
        let key: Arc<str> = key.into();
        self.held.insert(Arc::clone(&key), value);
        self.order.push_back(key);
        while self.order.len() > capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.held.remove(&oldest);
            }
        }
    }
}

#[derive(Default)]
struct State {
    /// The Kernel history the facts were learned under.
    history: Option<CommitReadIncarnation>,
    backs: Facts<Back>,
    aheads: Facts<Ahead>,
}

/// The memo of one daemon. It starts empty with the daemon and holds at most
/// `capacity` facts of each kind.
pub(crate) struct ChainMemo {
    capacity: usize,
    state: Mutex<State>,
}

impl ChainMemo {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            capacity,
            state: Mutex::new(State::default()),
        }
    }

    /// The Kernel history the memo's facts stand in, for a request that waits
    /// for `kernel` until `deadline`: the one the memo holds while the Kernel
    /// still holds it, else the one a fresh read of the Kernel's tip names,
    /// under which the memo starts empty. `None` when that read fails or the
    /// memo's lock is poisoned; the request then walks without the memo.
    pub(crate) fn history(
        &self,
        kernel: &KernelStore,
        deadline: Instant,
    ) -> Option<CommitReadIncarnation> {
        let known = self.state.lock().ok()?.history;
        if known.is_some_and(|history| kernel.require_incarnation(history).is_ok()) {
            return known;
        }
        let budget = EvalBudget::new(Some(deadline), Arc::new(AtomicBool::new(false)));
        let history = crate::memory_capture::history_of(kernel, None, &budget).ok()?;
        let mut state = self.state.lock().ok()?;
        if state.history != Some(history) {
            *state = State {
                history: Some(history),
                ..State::default()
            };
        }
        Some(history)
    }

    /// The memo's facts of the project whose digest is `project`, for a
    /// request whose snapshot stands in `history`.
    pub(crate) fn of<'a>(
        &'a self,
        project: &'a str,
        history: CommitReadIncarnation,
    ) -> ProjectMemo<'a> {
        ProjectMemo {
            memo: self,
            project,
            history,
            replays: Cell::new(0),
        }
    }
}

/// One project's facts for one request. A fact is read and learned only while
/// the memo stands in the request's history.
pub(crate) struct ProjectMemo<'a> {
    memo: &'a ChainMemo,
    project: &'a str,
    history: CommitReadIncarnation,
    /// The walks this request replayed.
    replays: Cell<usize>,
}

impl ProjectMemo<'_> {
    /// A fact's key: the project's digest, of one length for every project,
    /// then the object id.
    fn key(&self, object_id: &str) -> String {
        [self.project, object_id].concat()
    }

    fn read<T>(&self, read: impl FnOnce(&State) -> Option<T>) -> Option<T> {
        let state = self.memo.state.lock().ok()?;
        (state.history == Some(self.history))
            .then(|| read(&state))
            .flatten()
    }

    fn learn(&self, learn: impl FnOnce(&mut State, usize)) {
        if let Ok(mut state) = self.memo.state.lock()
            && state.history == Some(self.history)
        {
            learn(&mut state, self.memo.capacity);
        }
    }

    pub(crate) fn back(&self, object_id: &str) -> Option<Back> {
        self.read(|state| state.backs.held.get(self.key(object_id).as_str()).cloned())
    }

    pub(crate) fn ahead(&self, first_id: &str) -> Option<Ahead> {
        self.read(|state| state.aheads.held.get(self.key(first_id).as_str()).cloned())
    }

    /// Keeps `back` for `object_id` unless the memo holds it already.
    pub(crate) fn learn_back(&self, object_id: &str, back: &Back) {
        if keepable([object_id, &back.first_id], &back.scopes) {
            self.learn(|state, capacity| {
                let key = self.key(object_id);
                if state.backs.held.get(key.as_str()) != Some(back) {
                    state.backs.put(key, back.clone(), capacity);
                }
            });
        }
    }

    /// Keeps `ahead` for `first_id` unless the memo holds a member as far
    /// along.
    pub(crate) fn learn_ahead(&self, first_id: &str, ahead: Ahead) {
        if keepable([first_id, &ahead.to], &ahead.scopes) {
            self.learn(|state, capacity| {
                let key = self.key(first_id);
                let as_far = |held: &Ahead| held.hops >= ahead.hops;
                if !state.aheads.held.get(key.as_str()).is_some_and(as_far) {
                    state.aheads.put(key, ahead, capacity);
                }
            });
        }
    }

    /// Counts one walk replayed from a fact.
    pub(crate) fn replayed(&self) {
        self.replays.set(self.replays.get() + 1);
    }

    /// The walks this request replayed.
    #[cfg(test)]
    pub(crate) fn replays(&self) -> usize {
        self.replays.get()
    }
}
