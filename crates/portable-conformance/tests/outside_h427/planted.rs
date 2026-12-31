//! Outside seat h427: a scripted provider with one planted fault that no single binding shows. Each fault is a rule of the
//! build that reads the request alone, so the same build stands behind every arrangement of a run.

use std::collections::HashMap;
use std::time::Duration;

use portable_conformance::{
    Opened, Provider, ProviderError, Quotation, ScriptedProvider, Sent, SentCapture, Statement,
    StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindBody, BindRequest, CaptureAnswer, CaptureBody, CaptureOutcome, EndAnswer,
    EndRequest, FindAnswer, FindRequest, LeasedWork, Operation, ReachAnswer, ReachRequest,
    ReadAnswer, ReadRequest, Refusal, WriteAnswer, WriteRequest,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The build numbers its handles from one in each store, so two stores issue the same handle.
    HandlesByStore,
    /// The build lists a further operation of `memory` only where the Bind's `operations` name it, so two bindings that
    /// allow different operations are listed differently.
    ListsWhatBindAllows,
    /// The build binds version 1 where a Bind offers versions 1 and 2, both of which it serves: not the highest.
    BindsTheLowerVersion,
    /// The build lists `write` of `memory` under version 2 alone, though it lists it for every binding as built: a binding
    /// of version 1 and one of version 2 are listed differently, also inside one case.
    ListsWriteUnderVersion2Alone,
    /// The build makes a handle from the Bind's principal, so two bindings of one principal hold one handle, inside a
    /// case and across cases.
    HandleByPrincipal,
    /// The build numbers its work ids from one in each store, so two stores lease under one id.
    WorkIdsByStore,
    /// The build leases every piece under one work id, inside a case and across cases.
    OneWorkId,
    /// The build names the retention class of `memory` under version 2 only where the Bind names one source.
    ClassWhereOneSource,
    /// No fault: the provider as it stands, with its calls counted.
    None,
    /// The build refuses a Bind that offers one version it does not serve with `unsupported_version` and a list that
    /// holds the offered version, which no refusal may.
    ListsTheOfferedVersion,
    /// The build refuses such a Bind with `unsupported_version` and no list.
    ListsNoVersion,
}

impl Fault {
    pub fn name(self) -> &'static str {
        match self {
            Self::HandlesByStore => "handles numbered in each store",
            Self::ListsWhatBindAllows => "lists what the Bind allows",
            Self::BindsTheLowerVersion => "binds the lower of two versions",
            Self::ListsWriteUnderVersion2Alone => "lists write under version 2 alone",
            Self::HandleByPrincipal => "a handle made from the principal",
            Self::WorkIdsByStore => "work ids numbered in each store",
            Self::OneWorkId => "one work id for every lease",
            Self::ClassWhereOneSource => "names a class where the Bind names one source",
            Self::None => "no fault",
            Self::ListsTheOfferedVersion => "lists the offered version as served",
            Self::ListsNoVersion => "refuses a version with no list",
        }
    }
}

pub struct Planted {
    inner: ScriptedProvider,
    fault: Fault,
    /// How many stores the suite opened on this provider and how many Binds it sent, over the provider's life.
    pub opens: usize,
    pub binds: usize,
    /// The accepted Binds of the store in hand.
    bound: u64,
    /// The leases of the store in hand, and the inner provider's work id for each that this provider gave out there.
    leased: u64,
    work: HashMap<String, String>,
    /// The inner provider's handle for each handle that this provider gave out in the store in hand.
    handles: HashMap<(String, String), String>,
}

impl Planted {
    pub fn new(inner: ScriptedProvider, fault: Fault) -> Self {
        Self {
            inner,
            fault,
            bound: 0,
            leased: 0,
            work: HashMap::new(),
            opens: 0,
            binds: 0,
            handles: HashMap::new(),
        }
    }

    /// The inner provider's handle for one that the suite sends on a gateway.
    fn inner_handle(&self, gateway: &str, handle: &str) -> String {
        let given = (gateway.to_owned(), handle.to_owned());
        (self.handles.get(&given)).map_or_else(|| handle.to_owned(), Clone::clone)
    }
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        format!("{} with {}", self.inner.build_identity(), self.fault.name())
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.bound = 0;
        self.leased = 0;
        self.work.clear();
        self.opens += 1;
        self.handles.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.binds += 1;
        let both = [1, 2]
            .iter()
            .all(|version| request.request.versions.contains(version));
        let mut answer = if self.fault == Fault::BindsTheLowerVersion && both {
            let mut lower = request.clone();
            lower.request.versions = vec![1];
            self.inner.bind(gateway, &lower)?
        } else {
            self.inner.bind(gateway, request)?
        };
        if let BindBody::Bound {
            version,
            handle,
            capabilities,
            ..
        } = &mut answer.body
        {
            match self.fault {
                Fault::HandlesByStore => {
                    self.bound += 1;
                    let given = format!("store-handle-{:06}", self.bound);
                    let inner = std::mem::replace(handle, given.clone());
                    self.handles.insert((gateway.to_owned(), given), inner);
                }
                Fault::HandleByPrincipal => {
                    let given = format!("principal-handle-{}", request.request.principal);
                    let inner = std::mem::replace(handle, given.clone());
                    self.handles.insert((gateway.to_owned(), given), inner);
                }
                Fault::BindsTheLowerVersion
                | Fault::WorkIdsByStore
                | Fault::OneWorkId
                | Fault::None
                | Fault::ListsTheOfferedVersion
                | Fault::ListsNoVersion => {}
                Fault::ClassWhereOneSource => {
                    for capability in capabilities.iter_mut().filter(|of| of.source == "memory") {
                        if *version == 2 && request.request.sources.len() != 1 {
                            capability.retention = None;
                        }
                    }
                }
                Fault::ListsWriteUnderVersion2Alone => {
                    for capability in capabilities.iter_mut().filter(|of| of.source == "memory") {
                        (capability.operations)
                            .retain(|operation| *version == 2 || *operation != Operation::Write);
                    }
                }
                Fault::ListsWhatBindAllows => {
                    let allowed = |operation: &Operation| {
                        let word = serde_json::to_value(operation).expect("a word");
                        matches!(operation, Operation::Find | Operation::Read)
                            || (request.request.operations.iter()).any(|named| word == **named)
                    };
                    for capability in capabilities.iter_mut().filter(|of| of.source == "memory") {
                        capability.operations.retain(allowed);
                    }
                }
            }
        }
        if let BindBody::Refused {
            refusal: Refusal::UnsupportedVersion,
            versions,
        } = &mut answer.body
            && request.request.versions.len() == 1
        {
            match self.fault {
                Fault::ListsTheOfferedVersion => *versions = Some(request.request.versions.clone()),
                Fault::ListsNoVersion => *versions = None,
                _ => {}
            }
        }
        Ok(answer)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let mut request = request.clone();
        request.request.handle = self.inner_handle(gateway, &request.request.handle);
        self.inner.reach(gateway, &request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let mut request = request.clone();
        request.request.handle = self.inner_handle(gateway, &request.request.handle);
        self.inner.end(gateway, &request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let mut request = request.clone();
        request.request.handle = self.inner_handle(gateway, &request.request.handle);
        self.inner.write(gateway, &request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let mut request = request.clone();
        request.handle = self.inner_handle(gateway, &request.handle);
        // A `result` names its lease by the id this provider gave out.
        if let Some(named) = request
            .form
            .get_mut("result")
            .and_then(|of| of.get_mut("work_id"))
            && let Some(inner) = named.as_str().and_then(|given| self.work.get(given))
        {
            *named = inner.clone().into();
        }
        let mut answer = self.inner.capture(gateway, &request)?;
        if let CaptureBody::Answered(CaptureOutcome::Work(work)) = &mut answer.body {
            let given = match self.fault {
                Fault::WorkIdsByStore => {
                    self.leased += 1;
                    Some(format!("store-work-{:06}", self.leased))
                }
                Fault::OneWorkId => Some("one-work-id".to_owned()),
                _ => None,
            };
            if let Some(given) = given {
                let inner = std::mem::replace(&mut work.work_id, given.clone());
                self.work.insert(given, inner);
            }
        }
        Ok(answer)
    }

    fn infer(&mut self, work: &LeasedWork, quoted: &[Quotation]) -> Result<String, ProviderError> {
        let mut work = work.clone();
        if let Some(inner) = self.work.get(&work.work_id) {
            work.work_id.clone_from(inner);
        }
        self.inner.infer(&work, quoted)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut request = request.clone();
        request.request.handle = self.inner_handle(gateway, &request.request.handle);
        self.inner.find(gateway, &request)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut request = request.clone();
        request.request.handle = self.inner_handle(gateway, &request.request.handle);
        self.inner.read(gateway, &request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}
