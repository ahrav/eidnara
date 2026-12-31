//! A step that changes nothing, laid into a case: a Find or a Read sent once more behind itself, a gateway closed and
//! bound again ahead of one of its calls, and the store restarted ahead of a call, with each bound gateway closed ahead
//! of the restart and bound again behind it.
//!
//! The contract makes Bind, Find and Read read-only, has two Binds of one workspace id reach one memory, and has keys
//! and revisions outlive a restart of the host, the gateway and the daemon. A binding's own state under version 2 (what
//! a `reach` mapped, what an `end` ended, a lease) does not outlive it, so the last two changes keep to the cases that
//! hold none of those calls and send no gateway another's handle.

use portable_conformance::{BindCall, BindExpect, Case, CloseCall, Step, StoreState};

/// Whether the case holds statements of records, Binds, Finds, Reads, closes and store states alone, each call with its
/// own gateway's handle.
fn plain(case: &Case) -> bool {
    case.steps.iter().all(|step| match step {
        Step::Reach(_) | Step::End(_) | Step::Write(_) | Step::Capture(_) => false,
        Step::Erase(_) | Step::Delete(_) => false,
        Step::Find(find) => find.handle_of.is_none(),
        Step::Read(read) => read.handle_of.is_none(),
        _ => true,
    })
}

/// What stands ahead of a step: the gateways that a Bind bound and no close ended, in the order of their Binds, each with
/// whether a restart of the store has lost it, and whether the store stands.
#[derive(Clone)]
struct Ahead {
    bound: Vec<(BindCall, bool)>,
    stands: bool,
}

/// The place of each Find and Read of a plain case, its gateway, and what stands ahead of it.
fn places(case: &Case) -> Vec<(usize, &String, Ahead)> {
    let mut ahead = Ahead {
        bound: Vec::new(),
        stands: true,
    };
    let mut places = Vec::new();
    for (at, step) in case.steps.iter().enumerate().filter(|_| plain(case)) {
        match step {
            Step::Find(find) => places.push((at, &find.gateway, ahead.clone())),
            Step::Read(read) => places.push((at, &read.gateway, ahead.clone())),
            Step::Bind(bind) if matches!(bind.expect, BindExpect::Bound { .. }) => {
                ahead.bound.push((bind.clone(), false));
            }
            Step::Close(close) => (ahead.bound).retain(|(bind, _)| bind.gateway != close.gateway),
            Step::Store(StoreState::Unavailable) => ahead.stands = false,
            Step::Store(StoreState::Restarted) => {
                ahead.stands = true;
                ahead.bound.iter_mut().for_each(|(_, lost)| *lost = true);
            }
            _ => {}
        }
    }
    places
}

/// The most places that `rebound` or `restarted` can take in the case.
pub fn most(case: &Case) -> usize {
    places(case).len()
}

/// The place of each Find and Read of a plain case whose gateway holds a binding that the store stands under and no
/// restart has lost, with the Bind of that binding.
pub fn standing(case: &Case) -> Vec<(usize, BindCall)> {
    let held = |gateway: &String, ahead: &Ahead| {
        let binding = |(bind, lost): &(BindCall, bool)| {
            (bind.gateway == *gateway && !lost).then(|| bind.clone())
        };
        ahead
            .bound
            .iter()
            .find_map(binding)
            .filter(|_| ahead.stands)
    };
    places(case)
        .into_iter()
        .filter_map(|(at, gateway, ahead)| Some((at, held(gateway, &ahead)?)))
        .collect()
}

/// The case with the gateway of its n-th Find or Read on a standing binding closed and bound again ahead of that call.
pub fn rebound(case: &Case, nth: usize) -> Option<Case> {
    let (at, bind) = standing(case).into_iter().nth(nth)?;
    let gateway = bind.gateway.clone();
    let mut varied = case.clone();
    (varied.steps).splice(
        at..at,
        [Step::Close(CloseCall { gateway }), Step::Bind(bind)],
    );
    Some(varied)
}

/// The case with a restart of the store ahead of its n-th Find or Read at which the store stands and no bound gateway
/// has lost it: each bound gateway is closed ahead of the restart and bound again behind it, in the order of their Binds.
pub fn restarted(case: &Case, nth: usize) -> Option<Case> {
    let whole = |ahead: &Ahead| ahead.stands && ahead.bound.iter().all(|(_, lost)| !lost);
    let (at, _, ahead) = (places(case).into_iter())
        .filter(|(_, _, ahead)| whole(ahead))
        .nth(nth)?;
    let close = |(bind, _): &(BindCall, bool)| {
        let gateway = bind.gateway.clone();
        Step::Close(CloseCall { gateway })
    };
    let closes = ahead.bound.iter().map(close);
    let binds = (ahead.bound.iter()).map(|(bind, _)| Step::Bind(bind.clone()));
    let laid: Vec<Step> = closes
        .chain([Step::Store(StoreState::Restarted)])
        .chain(binds)
        .collect();
    let mut varied = case.clone();
    varied.steps.splice(at..at, laid);
    Some(varied)
}
