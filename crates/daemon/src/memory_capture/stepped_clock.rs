//! A clock that a test steps, for the looks at the user's file and for whoever waits for one ([`super::look_time`]).
//!
//! It holds on the threads that take it and on no other, so a test that runs beside reads the machine's clock. A question
//! that such a thread has made goes by it on whatever thread asks. The time
//! stands still between two steps. Each step wakes who waits for a look, so nobody waits by the machine's clock for a
//! time that the test has let pass.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::ThreadId;
use std::time::{Duration, Instant};

thread_local! {
    static HELD: RefCell<Option<SteppedClock>> = const { RefCell::new(None) };
}

/// The time by the clock that this thread holds, where it holds one.
pub(super) fn now() -> Option<Instant> {
    HELD.with_borrow(|held| held.as_ref().map(SteppedClock::read))
}

/// Has each step of this thread's clock wake who waits at `looks`. The lock is taken ahead of the call, so a waiter that
/// read the time ahead of the step is at its wait by then.
pub(super) fn wakes<Looks: Send + 'static>(looks: &Arc<(Mutex<Looks>, Condvar)>) {
    let looks = Arc::clone(looks);
    let wakes = move || {
        let _waiting = looks.0.lock().unwrap_or_else(PoisonError::into_inner);
        looks.1.notify_all();
    };
    HELD.with_borrow(|held| {
        if let Some(clock) = held {
            clock.0.state().wakes.push(Arc::new(wakes));
        }
    });
}

/// The clock that this thread holds, for a question that threads of a pool ask later.
pub(crate) fn held() -> Option<SteppedClock> {
    HELD.with_borrow(Clone::clone)
}

/// A clock that a thread goes by for a while. Its end gives the thread back the one that it held before, or none.
pub(crate) struct Lent(Option<SteppedClock>);

impl Drop for Lent {
    fn drop(&mut self) {
        HELD.set(self.0.take());
    }
}

#[derive(Clone)]
pub(crate) struct SteppedClock(Arc<Stepped>);

struct Stepped {
    /// The one reading of the machine's clock: a time cannot be made of nothing. No result rests on it.
    began: Instant,
    state: Mutex<State>,
    read: Condvar,
}

#[derive(Default)]
struct State {
    passed: Duration,
    /// How often each thread has read the time.
    reads: HashMap<ThreadId, usize>,
    wakes: Vec<Arc<dyn Fn() + Send + Sync>>,
}

impl Stepped {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl SteppedClock {
    pub(crate) fn new() -> Self {
        Self(Arc::new(Stepped {
            began: Instant::now(),
            state: Mutex::default(),
            read: Condvar::new(),
        }))
    }

    /// From here on this thread goes by this clock.
    pub(crate) fn holds_here(&self) {
        HELD.set(Some(self.clone()));
    }

    /// From here on this thread goes by the machine's clock.
    pub(crate) fn none_holds_here() {
        HELD.set(None);
    }

    /// This thread goes by this clock until the answer is dropped.
    pub(crate) fn lent_here(&self) -> Lent {
        Lent(HELD.replace(Some(self.clone())))
    }

    fn read(&self) -> Instant {
        let mut state = self.0.state();
        *state.reads.entry(std::thread::current().id()).or_default() += 1;
        self.0.read.notify_all();
        self.0.began + state.passed
    }

    /// Lets `by` pass.
    pub(crate) fn step(&self, by: Duration) {
        let wakes = {
            let mut state = self.0.state();
            state.passed += by;
            state.wakes.clone()
        };
        for wake in wakes {
            wake();
        }
    }

    /// Returns once `thread` has read the time `times` times or more.
    pub(crate) fn read_by(&self, thread: ThreadId, times: usize) {
        let mut state = self.0.state();
        while state.reads.get(&thread).copied().unwrap_or(0) < times {
            state = (self.0.read.wait(state)).unwrap_or_else(PoisonError::into_inner);
        }
    }
}
