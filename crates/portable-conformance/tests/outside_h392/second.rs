//! A second binding of the same workspace and principal, bound beside the first on a gateway of its own, is sent the
//! call that the first one is sent and answers it alike: "Two Binds with one workspace id and no statement reach one
//! workspace's memory", and "within one build equal records ranked, query and limit [...] give equal results in equal
//! order". The second binding names the first one's host session, or one of its own.

use portable_conformance::{BindCall, Case, CloseCall, FindExpect, ReadExpect, Step};

use super::noop::standing;

/// The second gateway's name, and the host session of its own.
const SECOND: &str = "h392-second";

/// The case with a second gateway bound as the gateway of its n-th Find or Read on a standing binding is, ahead of
/// that call; the same call sent on it behind the call, held to the first answer; and the second gateway closed.
pub fn second_binding(case: &Case, nth: usize, own_session: bool) -> Option<Case> {
    let (at, bind) = standing(case).into_iter().nth(nth)?;
    let gateway = SECOND.to_owned();
    let mut second = BindCall {
        gateway: gateway.clone(),
        ..bind
    };
    if own_session {
        second.host_session = format!("{SECOND}-session");
    }
    let mut first = case.steps[at].clone();
    let copy = match &mut first {
        Step::Find(find) => {
            let name = find.name.get_or_insert_with(|| format!("h392-first-{at}"));
            let expect = FindExpect {
                equal_to: Some(name.clone()),
                ..FindExpect::default()
            };
            let gateway = gateway.clone();
            Step::Find(portable_conformance::FindCall {
                gateway,
                name: None,
                expect,
                ..find.clone()
            })
        }
        Step::Read(read) => {
            let name = read.name.get_or_insert_with(|| format!("h392-first-{at}"));
            let expect = ReadExpect {
                equal_to: Some(name.clone()),
                ..ReadExpect::default()
            };
            let gateway = gateway.clone();
            Step::Read(portable_conformance::ReadCall {
                gateway,
                name: None,
                expect,
                ..read.clone()
            })
        }
        _ => return None,
    };
    let mut varied = case.clone();
    let laid = [
        Step::Bind(second),
        first,
        copy,
        Step::Close(CloseCall { gateway }),
    ];
    varied.steps.splice(at..=at, laid);
    Some(varied)
}
