//! Two shared acceptance cases, 2 (a correction across two harnesses) and 3 (a replay beside fresh work), as far as a
//! case file states the provider's half of each. The tests here hold two files to one planted fault each. The file of
//! case 2's delayed search fails a provider that answers a Read of the pair held from ahead of the correction out of the
//! copy that a lagging source searches; it does not hold which revision a `stale` result names. The file of case 3's hidden
//! record fails a provider whose hidden record takes a place of the limit.

use std::collections::{HashMap, HashSet};

use portable_conformance::{
    CaseResult, Opened, Provider, ProviderError, ScriptedProvider, Sent, Statement, StoreState,
    Stored, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindRequest, FindAnswer, FindBody, FindRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest,
};

/// One planted fault of the provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    /// A Read is answered from the copy that a lagging source searches: once a store state has put a source behind, a
    /// pair that was read ahead of it answers the same content again where the records answer `changed`.
    ReadsItsCopy,
    /// A hidden record is ranked and cut with the rest and taken out behind the limit: the provider is told of no hide,
    /// and each result of a hidden key is taken out of its Find and each Read of one answered `missing`.
    TakesAPlaceAtTheCut,
}

/// The scripted provider with at most one planted fault.
struct Planted {
    inner: ScriptedProvider,
    fault: Option<Fault>,
    behind: bool,
    /// The keys that the case hid, where `TakesAPlaceAtTheCut` keeps the hides from the provider.
    hidden: HashSet<String>,
    /// The content that each pair was read with ahead of the lag.
    copied: HashMap<(String, u64), ReadOutcome>,
}

impl Provider for Planted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.behind = false;
        self.hidden.clear();
        self.copied.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        if let Statement::Hide { key, .. } = statement
            && self.fault == Some(Fault::TakesAPlaceAtTheCut)
        {
            self.hidden.insert(key.clone());
            return Ok(None);
        }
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
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut answer = self.inner.find(gateway, sent)?;
        if let FindBody::Found { results, .. } = &mut answer.body {
            results.retain(|result| !self.hidden.contains(&result.key));
        }
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let mut answer = self.inner.read(gateway, sent)?;
        if self.hidden.contains(&sent.request.key) {
            answer.body = ReadBody::Answered(ReadOutcome::Missing);
        }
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

/// The result of the release's case whose name opens with `name`, on the scripted provider with this fault or with none.
fn result(name: &str, fault: Option<Fault>) -> CaseResult {
    let cases = load_cases(&fixtures_dir()).expect("the cases load");
    let case = (cases.into_iter())
        .find(|case| case.name.starts_with(name))
        .expect("the case");
    let mut provider = Planted {
        inner: ScriptedProvider::new(),
        fault,
        behind: false,
        hidden: HashSet::new(),
        copied: HashMap::new(),
    };
    run(&mut provider, std::slice::from_ref(&case), "shared-cases")
        .cases
        .remove(0)
        .result
}

/// The file sends the Read behind three Finds that answer `stale`, at step 13 from 0, and passes on the same wrapper
/// with no fault.
#[test]
fn the_delayed_search_fails_a_provider_that_reads_its_copy_at_the_read_behind_the_stale_finds() {
    let name = "shared case 2, a delayed search:";
    assert_eq!(result(name, None), CaseResult::Pass);
    let planted = result(name, Some(Fault::ReadsItsCopy));
    assert!(
        matches!(&planted, CaseResult::Fail { step: Some(13), reason }
            if reason.contains("the content's revision is not the memory's latest")),
        "{planted:?}"
    );
}

/// The file's last Find, behind the hide and the restart, asks for one result, at step 16 from 0: the memory beside the
/// hidden record, which is the earlier write of the two and holds the query's term as often, so the provider's own ranking
/// puts the hidden record in that one place. Each Find ahead of it asks for five, which leaves room for both.
#[test]
fn the_hidden_record_s_file_fails_a_provider_whose_hidden_record_takes_a_place_at_the_cut() {
    let name = "shared case 3, a fresh run behind a hide of the record:";
    assert_eq!(result(name, None), CaseResult::Pass);
    let planted = result(name, Some(Fault::TakesAPlaceAtTheCut));
    assert!(
        matches!(&planted, CaseResult::Fail { step: Some(16), reason }
            if reason.contains("the answer holds 0 results, not 1")),
        "{planted:?}"
    );
}
