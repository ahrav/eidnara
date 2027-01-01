//! Outside seat h497's prototype, which stands on the branch `eid-outside/eid-1/outside-h497-fields` alone: the purge
//! of an overwritten text as a debt, in place of one truncating checkpoint inside each request.
//!
//! The rule is off unless [`KernelStore::defer_purges`] turns it on, so every caller of the landed rule is served as
//! before. Under it a commit that overwrote owes a purge ([`KernelStore::owe_purge`]). A debt is paid by one
//! truncating checkpoint that waits for a reader no longer than the rule's short wait, and one that passed pays
//! everything owed ahead of its begin. Two callers pay.
//!
//! A request pays inside itself in two cases. Its debt stands alone, a period or more behind the last checkpoint: a
//! single change then leaves its earlier text in no file at its answer, as under the landed rule. Or the oldest unpaid
//! debt is a period old: the request then pays for all, as a group commit's leader syncs for its group, so that a host
//! that sends one request behind the other runs one checkpoint a period and not one a request.
//!
//! A thread pays what no request came to pay, two periods behind the debt, and runs a checkpoint that a reader held
//! back again: a period later, and behind [`QUICK_RUNS`] such runs in a row at twice the pause each time, a second at
//! most, until one passes. No request pays while the last run stands held back. Turning the rule on owes one purge,
//! which pays what a process that was killed left in the log. The debt itself is kept in memory.

use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use crate::KernelStore;

/// The longest pause between two runs of a checkpoint that a reader holds back.
const LONGEST_PAUSE: Duration = Duration::from_secs(1);
/// How many held-back runs in a row keep the period as their pause.
const QUICK_RUNS: u32 = 8;
/// How long the thread sleeps with nothing owed before it looks whether its store still stands.
const IDLE_LOOK: Duration = Duration::from_millis(500);
/// How long a payer waits for the store's writer.
const WRITER_WAIT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(crate) struct PurgeDebt {
    state: Mutex<State>,
    owed_more: Condvar,
}

#[derive(Default)]
struct State {
    /// The period and the wait for a reader, where the rule is on.
    rule: Option<(Duration, Duration)>,
    /// How many commits have overwritten under the rule, and how many of them a checkpoint that passed has paid.
    owed: u64,
    paid: u64,
    /// When the oldest debt that no run has begun to pay was owed.
    oldest: Option<Instant>,
    /// Whether a run is under way, when the last one ended, and how many runs in a row a reader has held back.
    is_paying: bool,
    last_run: Option<Instant>,
    held_in_a_row: u32,
    /// The checkpoints that were run, those of them that a request ran, and those that a reader held back.
    runs: u64,
    runs_in_a_request: u64,
    held_back: u64,
    /// Each checkpoint that passed: the debt it paid up to, and when it ended.
    passed: Vec<(u64, Instant)>,
}

/// What [`KernelStore::purge_debt`] reads.
#[derive(Debug, Clone, Default)]
pub struct PurgeDebtRead {
    pub owed: u64,
    pub paid: u64,
    pub runs: u64,
    pub runs_in_a_request: u64,
    pub held_back: u64,
    pub passed: Vec<(u64, Instant)>,
}

/// What a commit that overwrote does about its purge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PurgeOwed {
    /// The rule is off: the caller runs the landed checkpoint.
    Off,
    /// The debt stands, and another caller pays it.
    Later,
    /// The debt stands alone or the oldest one is a period old: the caller pays with [`KernelStore::pay_purge`].
    Now,
}

impl PurgeDebt {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl KernelStore {
    /// Turns the rule on for this store and starts the thread that pays what no request pays, which ends once the
    /// store is gone. `period` is how old a debt grows ahead of its checkpoint, and `reader_wait` how long a checkpoint
    /// waits for a reader with the store's writer held.
    pub fn defer_purges(self: &Arc<Self>, period: Duration, reader_wait: Duration) {
        let mut state = self.purge_debt.state();
        if state.rule.is_some() {
            return;
        }
        state.rule = Some((period, reader_wait));
        state.owed += 1;
        state.oldest = Some(Instant::now());
        let (debt, store) = (Arc::clone(&self.purge_debt), Arc::downgrade(self));
        std::thread::spawn(move || pay_behind(&debt, &store, period));
    }

    /// Takes the purge of a commit that overwrote as a debt, and says who pays it.
    pub fn owe_purge(&self) -> PurgeOwed {
        let mut state = self.purge_debt.state();
        let Some((period, _)) = state.rule else {
            return PurgeOwed::Off;
        };
        state.owed += 1;
        // A debt with none ahead of it, a period or more behind the last run, is no part of a burst.
        let is_alone = state.owed == state.paid + 1
            && state.last_run.is_none_or(|ended| ended.elapsed() >= period);
        let oldest = *state.oldest.get_or_insert_with(Instant::now);
        let is_due = is_alone || oldest.elapsed() >= period;
        if !state.is_paying && state.held_in_a_row == 0 && is_due {
            state.is_paying = true;
            return PurgeOwed::Now;
        }
        self.purge_debt.owed_more.notify_one();
        PurgeOwed::Later
    }

    /// Runs the checkpoint of a caller that [`Self::owe_purge`] answered [`PurgeOwed::Now`], or of the thread.
    pub fn pay_purge(&self, in_a_request: bool) {
        let (owed, reader_wait) = {
            let mut state = self.purge_debt.state();
            // A commit that owed ahead of this read stands in the log ahead of the checkpoint's begin, and one that
            // owes behind it begins the next period.
            state.oldest = None;
            (state.owed, state.rule.map_or(Duration::ZERO, |rule| rule.1))
        };
        let soon = Instant::now() + WRITER_WAIT;
        let passed = self.checkpoint_truncate_waiting(soon, reader_wait) == Ok(true);
        let mut state = self.purge_debt.state();
        state.is_paying = false;
        state.last_run = Some(Instant::now());
        state.runs += 1;
        state.runs_in_a_request += u64::from(in_a_request);
        if passed {
            state.paid = owed;
            state.passed.push((owed, Instant::now()));
            state.held_in_a_row = 0;
        } else {
            state.held_back += 1;
            state.held_in_a_row += 1;
            state.oldest.get_or_insert_with(Instant::now);
        }
        if state.owed > state.paid {
            self.purge_debt.owed_more.notify_one();
        }
    }

    pub fn purge_debt(&self) -> PurgeDebtRead {
        let state = self.purge_debt.state();
        PurgeDebtRead {
            owed: state.owed,
            paid: state.paid,
            runs: state.runs,
            runs_in_a_request: state.runs_in_a_request,
            held_back: state.held_back,
            passed: state.passed.clone(),
        }
    }
}

/// The thread: pays a debt that has stood a period with no request to pay it, and runs a held-back checkpoint again.
fn pay_behind(debt: &PurgeDebt, store: &Weak<KernelStore>, period: Duration) {
    loop {
        let mut state = debt.state();
        while state.owed == state.paid {
            let waited = debt.owed_more.wait_timeout(state, IDLE_LOOK);
            let (woken, timeout) = waited.unwrap_or_else(PoisonError::into_inner);
            state = woken;
            if timeout.timed_out() && store.strong_count() == 0 {
                return;
            }
        }
        // With no run held back a request that owes pays once the oldest debt is a period old, so the thread waits a
        // period more: it pays what no request came to pay. A held-back run is the thread's alone to run again.
        let doublings = state.held_in_a_row.saturating_sub(QUICK_RUNS).min(8);
        let pause = match state.held_in_a_row {
            0 => period * 2,
            _ => (period * 2u32.pow(doublings)).min(LONGEST_PAUSE),
        };
        let due = state
            .oldest
            .map_or_else(Instant::now, |oldest| oldest + pause);
        drop(state);
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        let Some(store) = store.upgrade() else { return };
        let mut state = debt.state();
        let is_due = state.oldest.is_some_and(|oldest| oldest.elapsed() >= pause);
        if state.is_paying || state.owed == state.paid || !is_due {
            drop(state);
            // A request is paying, has paid, or a later debt began a new period: look again shortly.
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }
        state.is_paying = true;
        drop(state);
        store.pay_purge(false);
    }
}
