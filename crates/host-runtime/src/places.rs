//! How the connections of all clients are shared between those who have them: one holder has at most half.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use shm_transport::profile::BackingAdmission;

/// The memory of one connection's rings. A place is taken for as long as it is counted, so a connection that has ended has
/// its own while its peer keeps the rings.
pub(crate) type Seat = Weak<BackingAdmission>;

/// The connections of each holder, at most `share` for one.
pub(crate) struct Holders {
    share: usize,
    seats: Mutex<HashMap<String, Vec<Seat>>>,
}

impl Holders {
    pub(crate) fn new(share: usize) -> Arc<Self> {
        Arc::new(Self {
            share,
            seats: Mutex::default(),
        })
    }

    /// Counts `seat` for `holder` and no longer for `from`, unless `holder` has its share.
    fn count(&self, seat: &Seat, from: Option<&str>, holder: &str) -> bool {
        let mut all = self.seats.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|_, seats| {
            seats.retain(|seat| seat.strong_count() > 0);
            !seats.is_empty()
        });
        if all
            .get(holder)
            .is_some_and(|seats| seats.len() >= self.share)
        {
            return false;
        }
        if let Some(seats) = from.and_then(|from| all.get_mut(from)) {
            seats.retain(|other| !other.ptr_eq(seat));
        }
        all.entry(holder.to_owned()).or_default().push(seat.clone());
        true
    }
}

/// The place of one connection among those of its holder, for a handler that tells the clients of its host apart. The
/// default counts for nobody, as do the connections of an operator's commands and of the host's own process.
#[derive(Clone, Default)]
pub struct ConnectionPlace {
    counted: Option<Arc<Counted>>,
    /// Whether the route that is opened now stands alone on its connection, and so decides whom that counts for.
    decides: bool,
}

struct Counted {
    holders: Arc<Holders>,
    seat: Seat,
    held: Mutex<Held>,
}

enum Held {
    ForNobody,
    For(String),
    /// A holder had its share. No later route of the connection is opened.
    Refused,
}

impl ConnectionPlace {
    pub(crate) fn among(holders: &Arc<Holders>, seat: Seat) -> Self {
        let counted = Counted {
            holders: Arc::clone(holders),
            seat,
            held: Mutex::new(Held::ForNobody),
        };
        Self {
            counted: Some(Arc::new(counted)),
            decides: false,
        }
    }

    /// The same place for the open of one route, which `stands_alone` where its connection has no other one.
    pub(crate) fn of_route(&self, stands_alone: bool) -> Self {
        Self {
            counted: self.counted.clone(),
            decides: stands_alone,
        }
    }

    /// Counts the connection for `holder`. Where another route of it stands, it keeps the holder that it has. A `false`
    /// says that `holder` has as many connections as one may have. The handler then refuses the route with
    /// [`CODE_CONNECTIONS_FULL`](crate::CODE_CONNECTIONS_FULL), ahead of everything that the route would change, and the
    /// host closes the connection behind that answer.
    pub fn take_for(&self, holder: &str) -> bool {
        self.moves(|held| (held.is_none() || self.decides).then_some(holder))
    }

    /// Counts the connection for `holder` where it counts for `named`, the name by which [`Self::take_for`] took the place
    /// ahead of the look for the holder's own. A `false` is that of `take_for`.
    pub fn rename(&self, named: &str, holder: &str) -> bool {
        self.moves(|held| (held == Some(named)).then_some(holder))
    }

    /// Counts the connection for the holder that `next` gives for the present one, and leaves it as it is for `None`.
    fn moves<'a>(&self, next: impl FnOnce(Option<&str>) -> Option<&'a str>) -> bool {
        let Some(counted) = &self.counted else {
            return true;
        };
        let mut held = counted.held.lock().unwrap_or_else(PoisonError::into_inner);
        let present = match &*held {
            Held::Refused => return false,
            Held::ForNobody => None,
            Held::For(holder) => Some(holder.as_str()),
        };
        let Some(holder) = next(present).filter(|holder| present != Some(*holder)) else {
            return true;
        };
        let given = counted.holders.count(&counted.seat, present, holder);
        *held = match given {
            true => Held::For(holder.to_owned()),
            false => Held::Refused,
        };
        given
    }

    /// Whether a holder had its share when the connection asked.
    pub(crate) fn is_refused(&self) -> bool {
        let held = |counted: &Arc<Counted>| {
            let held = counted.held.lock().unwrap_or_else(PoisonError::into_inner);
            matches!(*held, Held::Refused)
        };
        self.counted.as_ref().is_some_and(held)
    }
}
