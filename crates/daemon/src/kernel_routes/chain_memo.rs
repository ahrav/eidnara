//! What `kernel.chain` has walked, kept in the daemon's memory and in no
//! store: for an object of a project, where its backward walk ends and what
//! that walk charges, and for a first id, a member further along its chain. A
//! later lookup replays these facts in place of the walks they came from, so
//! looking up a record whose chain was walked once reads a few rows.
//!
//! The facts hold for good on a store the kernel's writers wrote. The
//! registry is append-only: a row's link and its invalidating commit are each
//! set once, and no row is deleted. A writer links from a live row, in the
//! commit that invalidates it, to a row that is live or that the same commit
//! creates. So the rows that link to an object are fixed once it is
//! invalidated, the ones its creating commit superseded are fixed when that
//! commit closes, and a chain grows only forward from a live head. No writer
//! changes the scope a typed row names. A restore installs another history,
//! and the memo gives up what it learned under the one before.
//!
//! A replay answers what the walk would answer and charges what it would
//! charge. It runs only where each scope the walk tested still names the
//! bound project in the request's snapshot, where the rows the replay itself
//! reads (the object a walk starts at or goes on from, and the rows that link
//! to it) agree with the fact and pass the scope test, and where the walk
//! would stay inside its hop bound; and it spends the walk's rows from the
//! request's total. A replay does not read the members between those rows
//! again: a store in which a typed row was given another scope outside the
//! kernel's writers is outside what a replay sees. A fact is kept under its
//! project, so one project's walk never answers on another project's route.
//!
//! A walk charges one row for each object it steps onto, one for each row
//! whose link names an object its backward part stands on, a row folded in
//! later among them, and one for each predecessor of a merge that ends it;
//! it tests for scope the named id, each object it steps onto and each such
//! predecessor, and a row folded in later it counts and does not test.

#[cfg(test)]
use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use kernel::{CommitReadIncarnation, Preview};

use super::project::ProjectBinding;

/// Facts of each kind the memo holds before the oldest learned is given up.
pub(crate) const MEMO_ENTRIES: usize = 4_096;

/// The longest object id or scope id a fact may hold, in its key or in its
/// value: the longest key the portable contract names. A fact that would hold
/// a longer one is not kept; an id the walk only crossed does not count.
pub(crate) const MEMO_ID_BYTES: usize = 512;

/// The distinct scopes a fact may rest on; a fact resting on more is not
/// kept.
pub(crate) const MEMO_SCOPES: usize = 4;

/// The hops from its start within which a backward walk asks the memo about
/// the object it stands on. A head corrected since its chain was walked is
/// that many links or fewer past the head the memo knows in the usual case:
/// the failed-command recorder adds at most 64 links to a record in one
/// session. A walk that finds nothing within them goes on without the memo.
/// The 64 hops bound where a walk asks and not what it takes: a fact found
/// within them is replayed whatever the hops and rows of the walk it holds.
pub(crate) const MEMO_PROBE_HOPS: usize = 64;

/// Bytes one fact may retain, as the sizes its allocations ask for on a
/// 64-bit target, allocator rounding left out: its key, the project's digest
/// and an object id behind one shared header; four map buckets of an entry
/// and a control byte each, which a table that is full and churning grows
/// to; two slots of the eviction order; the id in its value; and its scopes.
const FACT_BYTES_MAX: u64 = (16
    + 64
    + MEMO_ID_BYTES
    + 4 * (16 + 64 + 1)
    + 2 * 16
    + MEMO_ID_BYTES
    + MEMO_SCOPES * (24 + MEMO_ID_BYTES)) as u64;

/// Resident bytes the memo may hold with both kinds of fact at capacity.
pub(crate) const RETAINED_BYTES_BOUND: u64 = 2 * MEMO_ENTRIES as u64 * FACT_BYTES_MAX;

/// Where the backward walk from an object ends and what it costs, fixed once
/// the object's creating commit closes.
#[derive(Debug, Clone)]
pub(crate) struct Back {
    pub(crate) first_id: String,
    /// Hops from the object to `first_id`.
    pub(crate) hops: usize,
    /// Rows the walk charges after the rows that link to the object itself:
    /// a live object can still gain such a row, so a replay reads them again.
    pub(crate) rows: usize,
    /// The scopes of the objects the walk stepped onto and of the merge
    /// predecessors it met. A list of more than [`MEMO_SCOPES`] is cut short
    /// (see [`note_scope`]) and stands for a walk of this request alone,
    /// whose scopes the request has tested already.
    pub(crate) scopes: Vec<String>,
}

/// A member `hops` links along the forward walk from a first id: the head a
/// lookup last found from it. A chain only grows, so the member stays on that
/// walk, and a lookup walks on from it over the links added since.
#[derive(Debug, Clone)]
pub(crate) struct Ahead {
    pub(crate) to: String,
    pub(crate) hops: usize,
    /// The tip of the snapshot that walked there. A reader of an older
    /// snapshot may not hold the walk's last links, and does not use it.
    pub(crate) known_at: i64,
    /// The union of the scopes the lookup that learned it rested on: those
    /// of the objects its forward walk stepped onto, `to` among them, the
    /// named id's own, those of its backward walk, and those of the fact it
    /// went on from; so the scope of each member from the first id to `to`.
    /// Cut short like [`Back::scopes`], and then never kept.
    pub(crate) scopes: Vec<String>,
}

/// Adds `scope_id` to the scopes a walk rests on. Past [`MEMO_SCOPES`] one
/// more is kept and the rest are left out: a list that long marks a walk
/// whose fact is not kept.
pub(crate) fn note_scope(scopes: &mut Vec<String>, scope_id: Option<&str>) {
    if let Some(scope_id) = scope_id
        && scopes.len() <= MEMO_SCOPES
        && !scopes.iter().any(|held| held == scope_id)
    {
        scopes.push(scope_id.to_string());
    }
}

/// Whether a fact holding these ids and scopes is small enough to keep.
fn keepable(ids: [&str; 2], scopes: &[String]) -> bool {
    let short = |id: &str| id.len() <= MEMO_ID_BYTES;
    ids.into_iter().all(short)
        && scopes.len() <= MEMO_SCOPES
        && scopes.iter().all(|scope_id| short(scope_id))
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
    /// Holds `value` under `key`, in place of the key's fact where it has
    /// one, else after giving up the oldest learned at `capacity`.
    fn put(&mut self, key: String, value: V, capacity: usize) {
        if let Some(held) = self.held.get_mut(key.as_str()) {
            *held = value;
            return;
        }
        while self.order.len() >= capacity
            && let Some(oldest) = self.order.pop_front()
        {
            self.held.remove(&oldest);
        }
        let key: Arc<str> = key.into();
        self.held.insert(Arc::clone(&key), value);
        self.order.push_back(key);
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

    /// The memo's facts of `project` for the request that reads `preview`,
    /// for as long as it reads it. The memo follows the history that preview
    /// reads: where it held facts of another history, as after a restore or
    /// under another store, it gives them up first. The preview's reader
    /// keeps a restore out until the request ends.
    pub(crate) fn of<'a>(
        &'a self,
        project: &'a ProjectBinding,
        preview: &'a Preview<'_>,
    ) -> ProjectMemo<'a> {
        let history = preview.incarnation();
        if let Ok(mut state) = self.state.lock()
            && state.history != Some(history)
        {
            *state = State {
                history: Some(history),
                ..State::default()
            };
            // Each table is built at its final size, the one `FACT_BYTES_MAX`
            // counts, so none is ever copied into a larger one beside it.
            state.backs.held.reserve(2 * self.capacity);
            state.backs.order.reserve(self.capacity);
            state.aheads.held.reserve(2 * self.capacity);
            state.aheads.order.reserve(self.capacity);
        }
        ProjectMemo {
            memo: self,
            project: project.digest(),
            history,
            #[cfg(test)]
            replays: Cell::new(0),
        }
    }
}

/// One project's facts for one request. A fact is read and learned only while
/// the memo stands in the request's history: a request on another store can
/// have moved it since.
pub(crate) struct ProjectMemo<'a> {
    memo: &'a ChainMemo,
    /// The project's digest, of one length for every project.
    project: &'a str,
    history: CommitReadIncarnation,
    /// The walks this request replayed from facts of the memo.
    #[cfg(test)]
    replays: Cell<usize>,
}

impl ProjectMemo<'_> {
    /// Whether this memo was taken for the history `preview` reads. A lookup
    /// consults a memo for its own preview alone.
    pub(crate) fn reads(&self, preview: &Preview<'_>) -> bool {
        self.history == preview.incarnation()
    }

    /// A fact's key: the project's digest, then the object id; `None` for an
    /// id no fact can hold.
    fn key(&self, object_id: &str) -> Option<String> {
        (object_id.len() <= MEMO_ID_BYTES).then(|| [self.project, object_id].concat())
    }

    fn read<T>(&self, object_id: &str, read: impl FnOnce(&State, &str) -> Option<T>) -> Option<T> {
        let key = self.key(object_id)?;
        let state = self.memo.state.lock().ok()?;
        (state.history == Some(self.history))
            .then(|| read(&state, &key))
            .flatten()
    }

    fn learn(&self, object_id: &str, learn: impl FnOnce(&mut State, String, usize)) {
        if let Some(key) = self.key(object_id)
            && let Ok(mut state) = self.memo.state.lock()
            && state.history == Some(self.history)
        {
            learn(&mut state, key, self.memo.capacity);
        }
    }

    pub(crate) fn back(&self, object_id: &str) -> Option<Back> {
        self.read(object_id, |state, key| state.backs.held.get(key).cloned())
    }

    pub(crate) fn ahead(&self, first_id: &str) -> Option<Ahead> {
        self.read(first_id, |state, key| state.aheads.held.get(key).cloned())
    }

    /// Keeps `back` for `object_id` unless the memo holds its backward walk
    /// already, which never changes.
    pub(crate) fn learn_back(&self, object_id: &str, back: &Back) {
        if keepable([object_id, &back.first_id], &back.scopes) {
            self.learn(object_id, |state, key, capacity| {
                if !state.backs.held.contains_key(key.as_str()) {
                    state.backs.put(key, back.clone(), capacity);
                }
            });
        }
    }

    /// Keeps `ahead` for `first_id` unless the memo holds a member as far
    /// along.
    pub(crate) fn learn_ahead(&self, first_id: &str, mut ahead: Ahead) {
        if keepable([first_id, &ahead.to], &ahead.scopes) {
            ahead.to.shrink_to_fit();
            ahead.scopes.shrink_to_fit();
            self.learn(first_id, |state, key, capacity| {
                let as_far = |held: &Ahead| held.hops >= ahead.hops;
                if !state.aheads.held.get(key.as_str()).is_some_and(as_far) {
                    state.aheads.put(key, ahead, capacity);
                }
            });
        }
    }

    /// Counts, for the tests, one walk replayed from a fact of the memo.
    pub(crate) fn replayed(&self) {
        #[cfg(test)]
        self.replays.set(self.replays.get() + 1);
    }

    /// The walks this request replayed from facts of the memo.
    #[cfg(test)]
    pub(crate) fn replays(&self) -> usize {
        self.replays.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An id or a scope id of `bytes` bytes, of two-byte characters past its
    /// first, so its length in characters is about half its length in bytes.
    fn wide(tag: char, bytes: usize) -> String {
        assert!(tag.is_ascii() && bytes % 2 == 1);
        format!("{tag}{}", "\u{e9}".repeat((bytes - 1) / 2))
    }

    /// A fact is kept up to the memo's lengths and its scope count, each
    /// judged alone: the key's id, the value's id and each scope id may be
    /// 512 bytes and not 513, and the scopes four and not five.
    #[test]
    fn a_fact_is_kept_up_to_each_bound_alone() {
        let at = wide('a', MEMO_ID_BYTES - 1) + "b";
        let past = wide('a', MEMO_ID_BYTES + 1);
        assert_eq!((at.len(), past.len()), (MEMO_ID_BYTES, MEMO_ID_BYTES + 1));
        let scopes = |count: usize, last: &str| {
            let mut scopes: Vec<String> = (1..count).map(|index| format!("s{index}")).collect();
            scopes.push(last.to_string());
            scopes
        };
        assert!(keepable([&at, &at], &scopes(MEMO_SCOPES, &at)));
        assert!(!keepable([&past, "v"], &scopes(1, "s")));
        assert!(!keepable(["k", &past], &scopes(1, "s")));
        assert!(!keepable(["k", "v"], &scopes(MEMO_SCOPES, &past)));
        assert!(!keepable(["k", "v"], &scopes(MEMO_SCOPES + 1, "s")));
    }

    /// The bytes a `Facts` holds, as its allocations ask for them: the
    /// table's buckets, the order's slots, each key behind its shared header,
    /// and what each value owns, which `owned` gives.
    fn retained<V>(facts: &Facts<V>, owned: impl Fn(&V) -> usize) -> usize {
        // A table of this many entries that is full and churning holds four
        // buckets an entry: it keeps one bucket in eight free in a power of
        // two of them, and grows once more when deleted buckets fill it. The
        // table's own figure can understate what deleted buckets hold, so the
        // count takes the larger.
        let asked = (facts.held.capacity() * 8).div_ceil(7).next_power_of_two();
        let buckets = asked.max(4 * facts.held.len().next_power_of_two());
        let slot = std::mem::size_of::<(Arc<str>, V)>() + 1;
        let order = facts.order.capacity() * std::mem::size_of::<Arc<str>>();
        let entries: usize = facts
            .held
            .iter()
            .map(|(key, value)| 16 + key.len() + owned(value))
            .sum();
        buckets * slot + order + entries
    }

    fn strings(strings: &Vec<String>) -> usize {
        let slots = strings.capacity() * std::mem::size_of::<String>();
        slots + strings.iter().map(String::capacity).sum::<usize>()
    }

    /// A memo filled past its capacity three times over with facts at every
    /// bound, learned through the request's own calls, retains no more than
    /// the bound the daemon declares for it, and more than half of it, so the
    /// bound is no loose figure. The declaration names the bound.
    #[test]
    fn a_full_memo_retains_no_more_than_its_declared_bound() {
        let dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let memo = ChainMemo::new(MEMO_ENTRIES);
        let scopes: Vec<String> = ['s', 't', 'u', 'v']
            .map(|tag| wide(tag, MEMO_ID_BYTES - 1) + "x")
            .to_vec();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        store
            .preview(deadline, |preview| {
                let facts = memo.of(&project, preview);
                let sizes = || {
                    let state = memo.state.lock().unwrap();
                    let orders = [state.backs.order.capacity(), state.aheads.order.capacity()];
                    let held = [state.backs.held.capacity(), state.aheads.held.capacity()];
                    [held, orders].concat()
                };
                let built = sizes();
                for index in 0..3 * MEMO_ENTRIES {
                    let id = format!("{index:0>width$}", width = MEMO_ID_BYTES);
                    let back = Back {
                        first_id: id.clone(),
                        hops: index,
                        rows: index + 1,
                        scopes: scopes.clone(),
                    };
                    facts.learn_back(&id, &back);
                    let mut grown = Vec::with_capacity(4 * MEMO_SCOPES);
                    grown.extend(scopes.iter().cloned());
                    let ahead = Ahead {
                        to: id.clone(),
                        hops: index + 1,
                        known_at: 0,
                        scopes: grown,
                    };
                    facts.learn_ahead(&id, ahead);
                    assert!(sizes().iter().zip(&built).all(|(now, built)| now <= built));
                }
                Ok(())
            })
            .unwrap();
        let state = memo.state.lock().unwrap();
        assert_eq!(state.backs.held.len(), MEMO_ENTRIES);
        assert_eq!(state.aheads.held.len(), MEMO_ENTRIES);
        let bytes = retained(&state.backs, |back| {
            back.first_id.capacity() + strings(&back.scopes)
        }) + retained(&state.aheads, |ahead| {
            ahead.to.capacity() + strings(&ahead.scopes)
        });
        let bound = usize::try_from(RETAINED_BYTES_BOUND).unwrap();
        assert!(bytes <= bound && bytes > bound / 2, "{bytes} of {bound}");

        let (_, declaration) = include_str!("../lib.rs")
            .split_once("pub const DECLARED_RETAINED_RESIDENT_BYTES: u64 =")
            .expect("the daemon declares its retained resident bytes");
        let (declaration, _) = declaration.split_once(';').unwrap();
        assert!(
            declaration.contains("kernel_routes::chain_memo::RETAINED_BYTES_BOUND"),
            "{declaration}"
        );
    }
}
