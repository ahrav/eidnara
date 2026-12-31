//! Outside seat h432, prototype: the order in which a work lists the stored rows that it offers, and where its
//! prompt can be cut for a host's prompt cache.
//!
//! A host's prompt cache reads what a request repeats of the request before it, from its first byte on. The tip
//! lists the rows in the order that the selection ranked them for the batch, and a compact request names them
//! `m1`, `m2`, ... by that order, so two works of one queue that offer nearly the same rows share almost none of
//! their prompt's leading bytes. Under an order of this prototype a row keeps its place from one work to the next
//! for as long as the selection still offers it, and the work's answer names the places at which a host can cut
//! the prompt for its cache (`prompt_cuts`, [`LastWorks::cuts`]).
//!
//! The order changes no row that is offered, except under [`ReferenceOrder::Held`], which holds a row of the last
//! work in the place of a row that the selection ranked last.

use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ReferenceOrder {
    /// As the selection ranked the rows for the batch: the tip's order.
    #[default]
    Ranked,
    /// By the commit that created each row, oldest first.
    Created,
    /// The rows that the queue's last work offered come first, in the order they had there. The others follow,
    /// oldest first.
    Carried,
    /// As `Carried`, and a row of the last work that the selection would leave out now is still offered, in its
    /// place, while it stands among the first `HELD_ROWS` of that work and the store still serves it. It takes the
    /// place of the row that the selection ranked last.
    Held,
}

/// The leading rows of a queue's last work that [`ReferenceOrder::Held`] keeps.
pub(super) const HELD_ROWS: usize = 32;
/// The queues whose last work is remembered. Past it all are forgotten, and the next work of each starts anew.
const MAX_QUEUES: usize = 64;
/// The places that one answer names at most.
const MAX_CUTS: usize = 32;
/// How long the rows of a queue's last work keep their places: the time for which a prompt cache keeps a request
/// where its host asks for nothing longer. Behind it no such cache holds the last work any more, so the next work
/// lists what the selection ranks for it, anew.
const KEEPS_FOR: Duration = Duration::from_secs(300);

impl ReferenceOrder {
    /// The order a daemon runs with: the tip's, unless its environment names another.
    pub(super) fn of_environment() -> Self {
        static ORDER: OnceLock<ReferenceOrder> = OnceLock::new();
        *ORDER.get_or_init(
            || match std::env::var("EIDNARA_CAPTURE_REFERENCE_ORDER").as_deref() {
                Ok("created") => Self::Created,
                Ok("carried") => Self::Carried,
                Ok("held") => Self::Held,
                _ => Self::Ranked,
            },
        )
    }
}

/// What is kept of the last extraction work of one queue.
#[derive(Default)]
struct LastWork {
    /// The ids of the rows it offered, in its order.
    ids: Vec<String>,
    /// A hash of the text of each row as its prompt held it, in its order.
    rows: Vec<u64>,
    /// When its rows were put in their order.
    at: Option<Instant>,
    /// When its answer named its places.
    cut_at: Option<Instant>,
    /// The places that its answer named ([`LastWorks::cuts`]).
    cuts: Vec<usize>,
}

/// The last extraction work of each queue. It holds ids and hashes, and no text.
#[derive(Default)]
pub(super) struct LastWorks {
    works: HashMap<LeaseKey, LastWork>,
    /// How far a test has set the clock of these works ahead.
    #[cfg(test)]
    pub(super) ahead_for_test: Duration,
}

impl LastWorks {
    fn now(&self) -> Instant {
        #[cfg(test)]
        return Instant::now() + self.ahead_for_test;
        #[cfg(not(test))]
        Instant::now()
    }

    fn of(&mut self, queue: &LeaseKey) -> &mut LastWork {
        if !self.works.contains_key(queue) && self.works.len() >= MAX_QUEUES {
            self.works.clear();
        }
        self.works.entry(queue.clone()).or_default()
    }

    /// The ids that the queue's last work offered, in its order, while a cache can still hold that work.
    pub(super) fn ids(&self, queue: &LeaseKey) -> Vec<String> {
        let now = self.now();
        self.works
            .get(queue)
            .filter(|last| (last.at).is_some_and(|at| now.duration_since(at) <= KEEPS_FOR))
            .map(|last| last.ids.clone())
            .unwrap_or_default()
    }

    pub(super) fn remember_ids(&mut self, queue: &LeaseKey, existing: &[ExistingCaptureMemory]) {
        let now = self.now();
        let last = self.of(queue);
        last.ids = existing.iter().map(|row| row.id.clone()).collect();
        last.at = Some(now);
    }

    /// The places at which a host can cut `prompt` for its prompt cache, and those of them behind which it sets a
    /// mark, both in bytes from the prompt's start and ascending.
    ///
    /// A mark costs its host a premium on what it makes a cache keep, so one stands only where the queue's next work
    /// is likely to come while the cache still holds this one, and to repeat the prompt up to the mark. The first
    /// holds where the queue's last work lies at most [`KEEPS_FOR`] back: a queue that is asked more slowly than
    /// that gets places and no mark. The second holds behind the last row while the prompt has fewer rows than a
    /// work is offered at the most, since the next work then has these rows and the new ones behind them, and behind
    /// [`HELD_ROWS`] rows where the order `holds` that many in their places ([`ReferenceOrder::Held`]).
    /// The other places are the last rows of the queue's earlier works, as far as every row ahead of them still
    /// stands where it stood with the same text: a host that cut its earlier requests there finds this request cut
    /// in the same pieces up to them, whatever its cache makes of a piece's end. Remembers the rows and the places.
    pub(super) fn cuts(
        &mut self,
        queue: &LeaseKey,
        prompt: &str,
        holds: bool,
    ) -> Option<(Vec<usize>, Vec<usize>)> {
        let ends = row_ends(prompt)?;
        let mut start = OPENING.len();
        let rows: Vec<u64> = ends
            .iter()
            .map(|end| {
                // Behind the first row this holds the comma ahead of the row as well.
                let mut hasher = DefaultHasher::new();
                prompt[start..*end].hash(&mut hasher);
                start = *end;
                hasher.finish()
            })
            .collect();
        let now = self.now();
        let last = self.of(queue);
        let kept = rows
            .iter()
            .zip(&last.rows)
            .take_while(|(row, before)| row == before)
            .count();
        let carried = if kept == 0 { 0 } else { ends[kept - 1] };
        let stable = *ends.last()?;
        let is_recent = (last.cut_at).is_some_and(|at| now.duration_since(at) <= KEEPS_FOR);
        let mut marks: Vec<usize> = (holds && is_recent && ends.len() > HELD_ROWS)
            .then(|| ends[HELD_ROWS - 1])
            .into_iter()
            .collect();
        if is_recent && ends.len() < MAX_EXISTING_CANDIDATES {
            marks.push(stable);
        }
        let mut cuts: Vec<usize> = (last.cuts.iter().copied())
            .filter(|cut| *cut <= carried && *cut != stable && !marks.contains(cut))
            .chain(marks.iter().copied().filter(|mark| *mark != stable))
            .chain([stable])
            .collect();
        cuts.sort_unstable();
        // Past the bound the pieces start anew, and one request finds less of the rows kept.
        if cuts.len() > MAX_CUTS {
            cuts = marks
                .iter()
                .copied()
                .filter(|mark| *mark != stable)
                .collect();
            cuts.push(stable);
        }
        last.rows = rows;
        last.cut_at = Some(now);
        last.cuts.clone_from(&cuts);
        Some((cuts, marks))
    }
}

/// How a prompt opens that lists stored rows ahead of its messages.
const OPENING: &str = "{\"existing_memories\":[";

/// Where each row of the prompt's `existing_memories` ends. A prompt that does not open with that member, or that
/// holds no row, has none.
fn row_ends(prompt: &str) -> Option<Vec<usize>> {
    #[derive(Deserialize)]
    struct Rows<'p> {
        #[serde(borrow)]
        existing_memories: Vec<&'p serde_json::value::RawValue>,
    }
    if !prompt.starts_with(OPENING) {
        return None;
    }
    let rows: Rows<'_> = serde_json::from_str(prompt).ok()?;
    let base = prompt.as_ptr() as usize;
    let ends: Vec<usize> = (rows.existing_memories.iter())
        .map(|row| row.get().as_ptr() as usize - base + row.get().len())
        .collect();
    (!ends.is_empty()).then_some(ends)
}

/// Puts `existing` into `order`. `carried` holds the ids of the queue's last work in its order.
pub(super) fn arrange(
    existing: &mut [ExistingCaptureMemory],
    order: ReferenceOrder,
    carried: &[String],
) {
    let place = |row: &ExistingCaptureMemory| carried.iter().position(|id| *id == row.id);
    let by_creation = |a: &ExistingCaptureMemory, b: &ExistingCaptureMemory| {
        (a.created_commit_seq, &a.id).cmp(&(b.created_commit_seq, &b.id))
    };
    match order {
        ReferenceOrder::Ranked => {}
        ReferenceOrder::Created => existing.sort_by(by_creation),
        ReferenceOrder::Carried | ReferenceOrder::Held => {
            existing.sort_by(|a, b| match (place(a), place(b)) {
                (Some(a), Some(b)) => a.cmp(&b),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => by_creation(a, b),
            });
        }
    }
}
