// A provider that hands every call on and keeps what a joint record needs and the suite's report does not hold: the
// contract version of each Bind that was bound, and how many Binds were bound and refused. It stands next to the
// provider itself, inside every form, so it counts the provider's own answers.
use portable_conformance::{Opened, Provider, ProviderError, Sent, SentCapture, Statement, StoreState, Stored};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest,
    ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// How many Binds were bound at each contract version, and how many were refused.
#[derive(Default, Debug)]
pub struct Seen {
    pub bound: BTreeMap<u32, u64>,
    pub refused: u64,
}

pub struct Recording<P> {
    pub inner: P,
    pub seen: Arc<Mutex<Seen>>,
}

impl<P> Recording<P> {
    pub fn new(inner: P) -> (Self, Arc<Mutex<Seen>>) {
        let seen = Arc::new(Mutex::new(Seen::default()));
        (Self { inner, seen: seen.clone() }, seen)
    }
}

impl<P: Provider> Provider for Recording<P> {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }
    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.inner.open(scan_bound)
    }
    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }
    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }
    fn bind(&mut self, gateway: &str, request: &Sent<BindRequest>) -> Result<BindAnswer, ProviderError> {
        let answer = self.inner.bind(gateway, request)?;
        let mut seen = self.seen.lock().unwrap();
        match &answer.body {
            BindBody::Bound { version, .. } => *seen.bound.entry(*version).or_default() += 1,
            BindBody::Refused { .. } => seen.refused += 1,
        }
        Ok(answer)
    }
    fn reach(&mut self, gateway: &str, request: &Sent<ReachRequest>) -> Result<ReachAnswer, ProviderError> {
        self.inner.reach(gateway, request)
    }
    fn end(&mut self, gateway: &str, request: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        self.inner.end(gateway, request)
    }
    fn write(&mut self, gateway: &str, request: &Sent<WriteRequest>) -> Result<WriteAnswer, ProviderError> {
        self.inner.write(gateway, request)
    }
    fn capture(&mut self, gateway: &str, request: &SentCapture) -> Result<CaptureAnswer, ProviderError> {
        self.inner.capture(gateway, request)
    }
    fn find(&mut self, gateway: &str, request: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        self.inner.find(gateway, request)
    }
    fn read(&mut self, gateway: &str, request: &Sent<ReadRequest>) -> Result<ReadAnswer, ProviderError> {
        self.inner.read(gateway, request)
    }
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}
