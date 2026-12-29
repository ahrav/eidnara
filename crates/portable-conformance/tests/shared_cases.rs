//! Two shared acceptance cases, 2 (a correction across two harnesses) and 3 (a replay beside fresh work), as far as a
//! case file states the provider's half of each. The test here holds that the file of case 2's delayed search fails a
//! provider that answers a Read of the pair held from ahead of the correction out of the copy that a lagging source
//! searches. It does not hold which revision a `stale` result names.

use std::collections::HashMap;

use portable_conformance::{
    CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement, StoreState,
    Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, FindAnswer, FindRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest,
};

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Read is answered from the copy that a lagging source searches: once a store state has put a source behind, a
    /// pair that was read ahead of it answers the same content again where the records answer `changed`.
    ReadsItsCopy,
}

/// The scripted provider with at most one planted fault.
struct Planted {
    inner: ScriptedProvider,
    fault: Option<Fault>,
    behind: bool,
    /// The content that each pair was read with ahead of the lag.
    copied: HashMap<(String, u64), ReadOutcome>,
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.behind = false;
        self.copied.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.behind |= matches!(state, StoreState::Behind { .. });
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.inner.bind(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.inner.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, sent)?;
        let pair = (sent.request.key.clone(), sent.request.revision);
        match &answer.body {
            ReadBody::Answered(content @ ReadOutcome::Content { .. }) if !self.behind => {
                self.copied.insert(pair, content.clone());
            }
            ReadBody::Answered(ReadOutcome::Changed { .. })
                if self.behind && self.fault == Some(Fault::ReadsItsCopy) =>
            {
                if let Some(content) = self.copied.get(&pair) {
                    answer.body = ReadBody::Answered(content.clone());
                }
            }
            _ => {}
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

/// The file sends the Read behind three Finds that answer `stale`, at step 13 from 0, and passes on the same wrapper
/// with no fault.
#[test]
fn the_delayed_search_fails_a_provider_that_reads_its_copy_at_the_read_behind_the_stale_finds() {
    let cases = load_cases(&fixtures_dir()).expect("the cases load");
    let case = (cases.into_iter())
        .find(|case| case.name.starts_with("shared case 2, a delayed search:"))
        .expect("the delayed search's case");
    let result = |fault| {
        let mut provider = Planted {
            inner: ScriptedProvider::new(),
            fault,
            behind: false,
            copied: HashMap::new(),
        };
        run(&mut provider, std::slice::from_ref(&case), "shared-cases")
            .cases
            .remove(0)
            .result
    };
    assert_eq!(result(None), CaseResult::Pass);
    let planted = result(Some(Fault::ReadsItsCopy));
    assert!(
        matches!(&planted, CaseResult::Fail { step: Some(13), reason }
            if reason.contains("the content's revision is not the memory's latest")),
        "{planted:?}"
    );
}
