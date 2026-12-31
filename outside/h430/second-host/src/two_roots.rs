// Outside seat h430: a provider of a second host's own, as the README's sentence "A provider of your own implements
// `Provider`" allows one. It gives each of two organizations a data root and a daemon of its own, as the contract's
// section Deployment asks, behind one interface, so that the suite's own run judges a case file whose two sides
// choose the same workspace id, principal and host session.
//
// The case file has no word for an organization, so this prototype reads one out of two names: a gateway whose
// case-local name begins `globex`, and a put whose rationale holds `globex`, belong to the second root; everything
// else belongs to the first. A workspace statement and a delete go to both roots, and a statement that names a stored
// pair goes to the root whose mark the pair carries.
//
// Two roots give two notes of equal names one key (`mem_...`), and the run refuses a second memory under a key that
// another memory of the case has ("the provider stored the memory under another memory's key"). So, with `prefixed`,
// this adapter hands the run each key with its root's mark ahead of it (`r1.` or `r2.`), as the page of `Provider`
// allows ("a provider whose sources keep keys of their own maps them to that key in its adapter"), and takes the mark
// off a key that a request carries, whichever root's mark it is: the gateway is sent the key as its own build gave it.
use portable_contract::{
    BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindBody, FindRequest, LeasedWork,
    ReachAnswer, ReachRequest,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, WriteAnswer, WriteRequest,
};
use portable_conformance::{
    Opened, Provider, ProviderError, Quotation, Sent, SentCapture, Statement, StoreState, Stored,
};

pub struct TwoRoots<P> {
    pub first: P,
    pub second: P,
    /// Whether each key goes to the run with its root's mark ahead of it.
    pub prefixed: bool,
    /// The pairs that each root's puts returned, as the build gave them, in the order of the puts.
    pub pairs: [Vec<(String, u64)>; 2],
}

const MARKS: [&str; 2] = ["r1.", "r2."];

fn of_second(name: &str) -> bool {
    name.starts_with("globex")
}

fn unmarked(key: &str) -> (Option<usize>, &str) {
    for (root, mark) in MARKS.iter().enumerate() {
        if let Some(own) = key.strip_prefix(mark) {
            return (Some(root), own);
        }
    }
    (None, key)
}

impl<P: Provider> TwoRoots<P> {
    pub fn new(first: P, second: P, prefixed: bool) -> Self {
        Self { first, second, prefixed, pairs: [Vec::new(), Vec::new()] }
    }

    fn root(&mut self, second: bool) -> &mut P {
        if second { &mut self.second } else { &mut self.first }
    }

    fn marked(&self, second: bool, key: &str) -> String {
        if self.prefixed { format!("{}{key}", MARKS[usize::from(second)]) } else { key.to_owned() }
    }

    /// The root that a stored pair's statement goes to, and the key as that root's build gave it.
    fn holder(&self, key: &str) -> Result<(bool, String), ProviderError> {
        let (root, own) = unmarked(key);
        if let Some(root) = root {
            return Ok((root == 1, own.to_owned()));
        }
        let held = |pairs: &Vec<(String, u64)>| pairs.iter().any(|(k, _)| k == key);
        match (held(&self.pairs[0]), held(&self.pairs[1])) {
            (true, false) => Ok((false, key.to_owned())),
            (false, true) => Ok((true, key.to_owned())),
            (true, true) => Err(ProviderError(format!("both roots hold the key {key}: the statement names no root"))),
            (false, false) => Err(ProviderError(format!("no root holds the key {key}"))),
        }
    }
}

impl<P: Provider> Provider for TwoRoots<P> {
    fn build_identity(&self) -> String {
        format!("two data roots: {} and {}", self.first.build_identity(), self.second.build_identity())
    }

    fn passed_over(&self) -> Vec<String> {
        let mut places = self.first.passed_over();
        places.extend(self.second.passed_over());
        places
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.pairs = [Vec::new(), Vec::new()];
        let opened = self.first.open(scan_bound)?;
        self.second.open(scan_bound)?;
        Ok(opened)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        match statement {
            Statement::Workspace { .. } => {
                self.first.seed(statement)?;
                self.second.seed(statement)
            }
            Statement::Put { memory, .. } => {
                let second = memory.content.rationale.contains("globex");
                let Some(stored) = self.root(second).seed(statement)? else { return Ok(None) };
                self.pairs[usize::from(second)].push((stored.key.clone(), stored.revision));
                Ok(Some(Stored { key: self.marked(second, &stored.key), revision: stored.revision }))
            }
            Statement::Correct { key, revision, summary, rationale } => {
                let (second, own) = self.holder(key)?;
                let sent = Statement::Correct {
                    key: own,
                    revision: *revision,
                    summary: summary.clone(),
                    rationale: rationale.clone(),
                };
                let stored = self.root(second).seed(&sent)?;
                Ok(stored.map(|stored| Stored { key: self.marked(second, &stored.key), revision: stored.revision }))
            }
            Statement::Retire { key, revision } => {
                let (second, own) = self.holder(key)?;
                self.root(second).seed(&Statement::Retire { key: own, revision: *revision })
            }
            Statement::Erase { key, revision } => {
                let (second, own) = self.holder(key)?;
                self.root(second).seed(&Statement::Erase { key: own, revision: *revision })
            }
            Statement::Caution { key, revision, caution } => {
                let (second, own) = self.holder(key)?;
                let sent = Statement::Caution { key: own, revision: *revision, caution: caution.clone() };
                self.root(second).seed(&sent)
            }
            Statement::Hide { key, revision } => {
                let (second, own) = self.holder(key)?;
                self.root(second).seed(&Statement::Hide { key: own, revision: *revision })
            }
            // A delete names a workspace and no root: each root deletes what it holds of that id.
            Statement::Delete { .. } => {
                self.first.seed(statement)?;
                self.second.seed(statement)
            }
        }
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.first.set_store(state)?;
        self.second.set_store(state)
    }

    fn bind(&mut self, gateway: &str, request: &Sent<BindRequest>) -> Result<BindAnswer, ProviderError> {
        self.root(of_second(gateway)).bind(gateway, request)
    }

    fn reach(&mut self, gateway: &str, request: &Sent<ReachRequest>) -> Result<ReachAnswer, ProviderError> {
        self.root(of_second(gateway)).reach(gateway, request)
    }

    fn end(&mut self, gateway: &str, request: &Sent<EndRequest>) -> Result<EndAnswer, ProviderError> {
        self.root(of_second(gateway)).end(gateway, request)
    }

    fn write(&mut self, gateway: &str, request: &Sent<WriteRequest>) -> Result<WriteAnswer, ProviderError> {
        self.root(of_second(gateway)).write(gateway, request)
    }

    fn capture(&mut self, gateway: &str, request: &SentCapture) -> Result<CaptureAnswer, ProviderError> {
        self.root(of_second(gateway)).capture(gateway, request)
    }

    // The stand-in for the host's model is the first root's: both roots are one build.
    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.first.infer(work, answer)
    }

    fn find(&mut self, gateway: &str, request: &Sent<FindRequest>) -> Result<FindAnswer, ProviderError> {
        let second = of_second(gateway);
        let mut answer = self.root(second).find(gateway, request)?;
        if let FindBody::Found { results, .. } = &mut answer.body {
            for result in results.iter_mut().filter(|result| !result.source.starts_with("host_")) {
                result.key = self.marked(second, &result.key);
            }
        }
        Ok(answer)
    }

    fn read(&mut self, gateway: &str, request: &Sent<ReadRequest>) -> Result<ReadAnswer, ProviderError> {
        let second = of_second(gateway);
        let mut sent = request.clone();
        sent.request.key = unmarked(&request.request.key).1.to_owned();
        let mut answer = self.root(second).read(gateway, &sent)?;
        if let ReadBody::Answered(ReadOutcome::Changed { key, .. }) = &mut answer.body {
            *key = self.marked(second, key);
        }
        Ok(answer)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.root(of_second(gateway)).close(gateway)
    }
}
