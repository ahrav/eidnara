//! Outside seat h497's prototype, which stands on the branch `eid-outside/eid-1/outside-h497-fields` alone: the purge
//! of an overwritten text as a debt that one thread pays, in place of one truncating checkpoint inside each request.
//!
//! The rule is off unless [`KernelStore::defer_purges`] turns it on, so every caller of the landed rule is served as
//! before. Under it a commit that overwrote owes a purge ([`KernelStore::owe_purge`]) and answers without one. The
//! payer waits one period behind the first debt, so that a burst's further overwrites join it, and then runs one
//! truncating checkpoint that waits for a reader no longer than the rule's short wait. One that passed pays everything
//! owed ahead of its begin; one that a reader held back is run again a period later, and behind [`QUICK_RUNS`] such
//! runs in a row at twice the pause each time, a second at most, until one passes. Turning the rule on owes one purge,
//! which pays what a process that was killed left in the log. The debt itself is kept in memory.

use std::sync::{Arc, Condvar, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use crate::KernelStore;

/// The longest pause between two runs of a checkpoint that a reader holds back.
const LONGEST_PAUSE: Duration = Duration::from_secs(1);
/// How many held-back runs in a row keep the period as their pause.
const QUICK_RUNS: u32 = 8;
/// How long the payer sleeps with nothing owed before it looks whether its store still stands.
const IDLE_LOOK: Duration = Duration::from_millis(500);

#[derive(Default)]
pub(crate) struct PurgeDebt {
    state: Mutex<State>,
    owed_more: Condvar,
}

#[derive(Default)]
struct State {
    /// Whether the rule is on.
    is_on: bool,
    /// How many commits have overwritten under the rule, and how many of them a checkpoint that passed has paid.
    owed: u64,
    paid: u64,
    /// The checkpoints that the payer ran, and those of them that a reader held back.
    runs: u64,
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
    pub held_back: u64,
    pub passed: Vec<(u64, Instant)>,
}

impl PurgeDebt {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl KernelStore {
    /// Turns the rule on for this store and starts the thread that pays its debts, which ends once the store is gone.
    /// `period` is the pause ahead of a checkpoint, and `reader_wait` how long one waits for a reader with the
    /// store's writer held.
    pub fn defer_purges(self: &Arc<Self>, period: Duration, reader_wait: Duration) {
        let mut state = self.purge_debt.state();
        if state.is_on {
            return;
        }
        state.is_on = true;
        state.owed += 1;
        let (debt, store) = (Arc::clone(&self.purge_debt), Arc::downgrade(self));
        std::thread::spawn(move || pay(&debt, &store, period, reader_wait));
    }

    /// Takes the purge of a commit that overwrote as a debt. `false` where the rule is off: the caller runs its own.
    pub fn owe_purge(&self) -> bool {
        let mut state = self.purge_debt.state();
        if !state.is_on {
            return false;
        }
        state.owed += 1;
        self.purge_debt.owed_more.notify_one();
        true
    }

    pub fn purge_debt(&self) -> PurgeDebtRead {
        let state = self.purge_debt.state();
        PurgeDebtRead {
            owed: state.owed,
            paid: state.paid,
            runs: state.runs,
            held_back: state.held_back,
            passed: state.passed.clone(),
        }
    }
}

fn pay(debt: &PurgeDebt, store: &Weak<KernelStore>, period: Duration, reader_wait: Duration) {
    let (mut pause, mut held_in_a_row) = (period, 0u32);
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
        drop(state);
        std::thread::sleep(pause);
        let Some(store) = store.upgrade() else { return };
        // A commit that owed ahead of this read stands in the log ahead of the checkpoint's begin.
        let owed = debt.state().owed;
        let soon = Instant::now() + Duration::from_secs(5);
        let passed = store.checkpoint_truncate_waiting(soon, reader_wait) == Ok(true);
        drop(store);
        let mut state = debt.state();
        state.runs += 1;
        if passed {
            state.paid = owed;
            state.passed.push((owed, Instant::now()));
            (pause, held_in_a_row) = (period, 0);
        } else {
            state.held_back += 1;
            held_in_a_row += 1;
            if held_in_a_row > QUICK_RUNS {
                pause = (pause * 2).min(LONGEST_PAUSE);
            }
        }
    }
}
