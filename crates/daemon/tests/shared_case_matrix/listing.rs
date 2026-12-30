//! A provider behind a Bind answer that lists Find on the cautioned source, so that the suite sends it a caution and a
//! hide, which it sends only once a Bind answer lists that entry. A device of an outside seat's prototype (h335): no
//! build lists the source, and one that listed a source it does not serve would break the contract's rule on
//! capabilities. A Bind is sent without the source, and a Find that asks it beside `memory` is answered as the scripted
//! provider serves it, from the binding's memory.

use std::time::Duration;

use portable_conformance::{
    CAUTIONED_SOURCE, Opened, Provider, ProviderError, Quotation, Sent, SentCapture, Statement,
    StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, Capability, CaptureAnswer, EndAnswer, EndRequest,
    FindAnswer, FindBody, FindRequest, LeasedWork, Operation, ReachAnswer, ReachRequest,
    ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};

use super::sequences::sent;

/// `P` behind a Bind answer that lists Find on the cautioned source.
pub struct Listing<P>(pub P);

/// `sources` without the cautioned source, and whether it stood there.
fn without_cautioned(sources: &[String]) -> (Vec<String>, bool) {
    let kept: Vec<String> = (sources.iter())
        .filter(|source| *source != CAUTIONED_SOURCE)
        .cloned()
        .collect();
    let stood = kept.len() != sources.len();
    (kept, stood)
}

impl<P: Provider> Provider for Listing<P> {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let (sources, _) = without_cautioned(&request.request.sources);
        let mut asked = request.request.clone();
        asked.sources = sources;
        let mut answer = self.0.bind(gateway, &sent(asked))?;
        if let BindBody::Bound { capabilities, .. } = &mut answer.body {
            capabilities.push(Capability {
                source: CAUTIONED_SOURCE.to_owned(),
                operations: vec![Operation::Find],
                candidates: false,
                retention: None,
            });
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.0.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.0.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.0.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.0.capture(gateway, request)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.0.infer(work, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let (sources, stood) = without_cautioned(&request.request.sources);
        if !stood || !sources.iter().any(|source| source == "memory") {
            return self.0.find(gateway, request);
        }
        let mut asked = request.request.clone();
        asked.sources = sources;
        let mut answer = self.0.find(gateway, &sent(asked))?;
        if let FindBody::Found { results, sources } = &mut answer.body {
            let of_memory = |source: &str| source == "memory";
            let again: Vec<_> = (results.iter())
                .filter(|result| of_memory(&result.source))
                .cloned()
                .map(|mut result| {
                    result.source = CAUTIONED_SOURCE.to_owned();
                    result
                })
                .collect();
            results.extend(again);
            let report = sources.iter().find(|report| of_memory(&report.source));
            let mut report = report.cloned().expect("a report of memory");
            report.source = CAUTIONED_SOURCE.to_owned();
            let asked = &request.request.sources;
            let at = asked.iter().position(|source| source == CAUTIONED_SOURCE);
            sources.insert(at.expect("the cautioned source").min(sources.len()), report);
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.0.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.0.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.0.bind_wait()
    }
}
