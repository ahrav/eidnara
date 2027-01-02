//! How the connections of all clients are shared between those who have them: one holder has at most half.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;

/// The places of each holder, at most `share` for one.
pub(crate) struct Holders {
    share: usize,
    places: Mutex<HashMap<String, Arc<Semaphore>>>,
}

impl Holders {
    pub(crate) fn new(share: usize) -> Arc<Self> {
        Arc::new(Self {
            share,
            places: Mutex::default(),
        })
    }

    fn of(&self, holder: &str) -> Arc<Semaphore> {
        let mut all = self.places.lock().expect("holders lock");
        // A name that no connection has, and that none waits for, is forgotten.
        all.retain(|_, places| Arc::strong_count(places) > 1);
        let places = all
            .entry(holder.to_owned())
            .or_insert_with(|| Arc::new(Semaphore::new(self.share)));
        Arc::clone(places)
    }
}

/// The place of one connection among those of its holder, for a handler that tells the clients of its host apart. The
/// default counts for nobody, as do the connections of the host's own process.
#[derive(Clone, Default)]
pub struct ConnectionPlace(Option<Counted>);

#[derive(Clone)]
struct Counted {
    holders: Arc<Holders>,
    held: Arc<tokio::sync::Mutex<Option<OwnedSemaphorePermit>>>,
    /// How long a connection waits for a place that another one of its holder gives back.
    wait: Duration,
}

impl ConnectionPlace {
    pub(crate) fn among(holders: &Arc<Holders>, wait: Duration) -> Self {
        Self(Some(Counted {
            holders: Arc::clone(holders),
            held: Arc::default(),
            wait,
        }))
    }

    /// Counts the connection for `holder`, unless an earlier route of it has named one, which it keeps until it ends. A
    /// `false` says that `holder` has as many as one may have. The handler then refuses the route with
    /// [`CODE_CONNECTIONS_FULL`](crate::CODE_CONNECTIONS_FULL), ahead of everything that the route would change,
    /// and the host closes the connection behind that answer.
    pub async fn take_for(&self, holder: &str) -> bool {
        let Some(counted) = &self.0 else { return true };
        let mut held = counted.held.lock().await;
        if held.is_none() {
            let places = counted.holders.of(holder);
            // One that waits has a place among all meanwhile, so few of one holder do. The rest are told at once. The
            // count is of the table's own and of each that has a place or asks for one.
            let share = counted.holders.share;
            let asking = Arc::strong_count(&places) - 1;
            let wait = match asking <= share + share.div_ceil(4) {
                true => counted.wait,
                false => Duration::ZERO,
            };
            let given = timeout(wait, places.acquire_owned()).await;
            *held = given.ok().and_then(Result::ok);
        }
        held.is_some()
    }

    pub(crate) async fn give_back(&self) {
        if let Some(counted) = &self.0 {
            counted.held.lock().await.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use tokio::time::Instant;

    use super::*;

    /// A connection that waits has a place among all meanwhile, and the others need those. So of one holder that asks past
    /// its share of eight, two wait and the rest are told at once, and another holder's are counted for themselves. A
    /// build where each of them waits, or none, fails here.
    #[tokio::test(start_paused = true)]
    async fn few_of_one_holders_connections_wait_past_its_share() {
        let wait = Duration::from_secs(1);
        let holders = Holders::new(8);
        let mut held = Vec::new();
        for _ in 0..8 {
            let place = ConnectionPlace::among(&holders, wait);
            assert!(place.take_for("one").await);
            held.push(place);
        }
        let began = Instant::now();
        let past = (0..6).map(|_| {
            let place = ConnectionPlace::among(&holders, wait);
            tokio::spawn(async move { (place.take_for("one").await, began.elapsed()) })
        });
        let mut told = Vec::new();
        for asked in past.collect::<Vec<_>>() {
            let (given, behind) = asked.await.expect("the ask ends");
            assert!(!given);
            told.push(behind);
        }
        told.sort();
        let at_once = Duration::ZERO;
        assert_eq!(told, [at_once, at_once, at_once, at_once, wait, wait]);

        let other = ConnectionPlace::among(&holders, wait);
        assert!(other.take_for("two").await);
        held[0].give_back().await;
        let next = ConnectionPlace::among(&holders, wait);
        assert!(next.take_for("one").await);
    }
}
