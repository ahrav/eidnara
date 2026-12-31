//! Outside seat h392 (explore, fields; the source's statement O4.4): the rounds of `outside_h392/mod.rs` on the scripted
//! provider under each of the ten defects of `outside_h392_faults/fault.rs`, and under none. A round's base is the
//! directory as it stands under the same defect, so a place whose result turns from a pass is a defect that a variant
//! shows and its original does not. The reports of the bases, held against the base under no defect, say which defects
//! the files show as they stand. `H392_FAULT` names one defect to run alone. With no `H392_OUT` the test does nothing.
//! No gate and no lane runs it.

#[allow(dead_code)]
#[path = "outside_h392/mod.rs"]
mod shared;

#[path = "outside_h392_faults/fault.rs"]
mod fault;

use std::path::Path;

use fault::{FAULTS, Fault, Faulty};
use portable_conformance::{
    Case, Opened, Provider, ProviderError, Quotation, Report, ScriptedProvider, Sent, SentCapture,
    Statement, StoreState, Stored, run,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindBody,
    FindRequest, LeasedWork, ReachAnswer, ReachRequest, ReadAnswer, ReadBody, ReadRequest,
    WriteAnswer, WriteRequest,
};

impl Provider for Faulty {
    fn build_identity(&self) -> String {
        format!("the scripted provider with {:?}", self.fault)
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.opened();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        self.seeded(statement, stored.as_ref());
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.last_find = None;
        if *state == StoreState::Restarted {
            self.sessions.clear();
        }
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.last_find = None;
        let mut asked = sent.clone();
        let own = &sent.request.workspace;
        let opening = |id: &&String| own.starts_with(id.as_str()) && id.len() < own.len();
        match self.fault {
            Fault::PrefixScope => {
                if let Some(shorter) = self.stated.iter().find(opening) {
                    asked.request.workspace.clone_from(shorter);
                }
            }
            Fault::PositionalOperations => {
                let listed = &sent.request.operations;
                let second = listed.len().min(2).saturating_sub(1);
                let placed = |(at, word): &(usize, &String)| match word.as_str() {
                    "find" => *at == 0,
                    "read" => *at == second,
                    _ => true,
                };
                let kept: Vec<String> = (listed.iter().enumerate().filter(placed))
                    .map(|(_, word)| word.clone())
                    .collect();
                asked.request.operations = match kept.is_empty() && !listed.is_empty() {
                    true => vec!["h392_no_operation".into()],
                    false => kept,
                };
            }
            _ => {}
        }
        let mut answer = self.inner.bind(gateway, &asked)?;
        if let BindBody::Bound { scope, .. } = &mut answer.body {
            scope.workspace.clone_from(own);
            self.bound.insert(gateway.to_owned(), sent.request.clone());
            self.reached.remove(gateway);
            let request = &sent.request;
            let session = (
                own.clone(),
                request.principal.clone(),
                request.host_session.clone(),
            );
            self.sessions.entry(session).or_default().0 += 1;
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        sent: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.last_find = None;
        self.reached.insert(gateway.to_owned());
        self.inner.reach(gateway, sent)
    }

    fn end(&mut self, gateway: &str, sent: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        self.last_find = None;
        self.inner.end(gateway, sent)
    }

    fn write(
        &mut self,
        gateway: &str,
        sent: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.last_find = None;
        self.inner.write(gateway, sent)
    }

    fn capture(
        &mut self,
        gateway: &str,
        sent: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.last_find = None;
        self.inner.capture(gateway, sent)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let request = &sent.request;
        let mut asked = sent.clone();
        let query = &request.query;
        let spaced = query.starts_with(' ') || query.ends_with(' ') || query.contains("  ");
        if self.fault == Fault::SpaceTerm && spaced {
            asked.request.query = String::new();
        }
        let mut answer = self.inner.find(gateway, &asked)?;
        self.found(gateway, request, &mut answer.body);
        let key = (query.clone(), request.limit, request.sources.clone());
        if self.fault == Fault::QueryCache && matches!(answer.body, FindBody::Found { .. }) {
            match &self.last_find {
                Some((asked, body)) if *asked == key => answer.body.clone_from(body),
                _ => {}
            }
            self.last_find = Some((key, answer.body.clone()));
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.last_find = None;
        let mut answer = self.inner.read(gateway, sent)?;
        let session = self.bound.get(gateway).map(|bind| {
            (
                bind.workspace.clone(),
                bind.principal.clone(),
                bind.host_session.clone(),
            )
        });
        if let Some(session) = session.filter(|_| self.fault == Fault::SessionReuse) {
            let (binds, first) = self.sessions.entry(session).or_default();
            let pair = (sent.request.key.clone(), sent.request.revision);
            match first.get(&pair) {
                Some(body) if *binds > 1 => answer.body.clone_from(body),
                Some(_) => {}
                None if matches!(answer.body, ReadBody::Answered(_)) => {
                    first.insert(pair, answer.body.clone());
                }
                None => {}
            }
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.last_find = None;
        self.bound.remove(gateway);
        self.inner.close(gateway)
    }
}

#[test]
fn h392_rounds_on_the_seat_s_planted_faults() {
    let Some(out) = shared::var("H392_OUT") else {
        return;
    };
    let (label, dir) = shared::directory_of_the_environment();
    let only = shared::var("H392_FAULT");
    for fault in FAULTS.into_iter().chain([Fault::None]) {
        let name = format!("{fault:?}");
        if only.as_ref().is_some_and(|only| *only != name) {
            continue;
        }
        let tag = format!("fault-{name}.{label}");
        let mut run_on = |_: &str, cases: &[Case]| -> Report {
            let inner = match label.as_str() {
                "release" => ScriptedProvider::new(),
                _ => ScriptedProvider::optional_operations().with_write(),
            };
            run(&mut Faulty::new(inner, fault), cases, shared::HOST_REVISION)
        };
        shared::measure(&tag, &dir, Path::new(&out), &mut run_on);
    }
}
