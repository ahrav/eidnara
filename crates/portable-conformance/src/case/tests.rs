//! The loader against the reference provider: a table of cases, each with the verdict the rule of which records a
//! Find reads gives it, and a seeded differential run over generated cases.
//!
//! The reference provider is the scripted provider, whose copy of the binding's memory answers as `memory` once a case
//! puts `memory` behind. A case the loader loads passes on it, but the rows that name another provider which passes
//! them (one in front of which a client answers for itself); one it refuses fails on it, run unchecked, unless the
//! loader leaves it open: such a case joins Finds across a write of a memory they may find and do not name, and its
//! twin, whose Finds name every memory they find, loads and passes.

use std::collections::{HashMap, HashSet};

use portable_contract::{
    BindAnswer, BindBody, BindRequest, Coverage, FindAnswer, FindBody, FindRequest, FindResult,
    Freshness, Gap, MemoryContent, Operation, ReadAnswer, ReadRequest,
};
use serde_json::{Value, json};

use super::{
    ACROSS, BOUNDED, CAUTIONED_SOURCE, CLASH, Case, Declared, EMPTY, HostPair, LATER, LOSS,
    MEMORY_SOURCE, Needed, POOL, POOLED, RANKED, STALE, Step, UNNAMED, load_cases,
};
use crate::provider::{
    Memory, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};
use crate::scripted::{DERIVED_SOURCE, ScriptedProvider};
use crate::suite::{CaseResult, run_unchecked};

/// The lineage and latest revision of each memory, by the key its put returned. Two memories may share a lineage.
type Pairs = HashMap<String, (String, u64)>;

/// A source that no provider of these tests lists, so a Find of it is denied.
const UNLISTED: &str = "unlisted";

/// The scripted provider, whose copy answers as `memory` once a case puts `memory` behind. It keeps each Find's
/// answer with the lineage and latest revision of each memory, by its key, as they stood when the Find ran.
struct Reference {
    inner: ScriptedProvider,
    behind: bool,
    /// A fault: `memory` is reported `current` where a result of the copy names a revision the records no longer hold.
    miscalls_copy: bool,
    /// The gateways bound to the copy's source beside `memory`, though their Bind did not name it.
    widened: HashSet<String>,
    pairs: Pairs,
    answers: Vec<(FindBody, Pairs)>,
}

impl Reference {
    fn new() -> Self {
        Self {
            inner: ScriptedProvider::new(),
            behind: false,
            miscalls_copy: false,
            widened: HashSet::new(),
            pairs: HashMap::new(),
            answers: Vec::new(),
        }
    }

    /// Renames one source to another in a request's sources, or in an answer's results and reports.
    fn renamed(source: &mut String, from: &str, to: &str) {
        if source == from {
            *source = to.to_owned();
        }
    }
}

impl Provider for Reference {
    fn build_identity(&self) -> String {
        "reference".into()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        (self.behind, self.pairs, self.answers) = (false, HashMap::new(), Vec::new());
        self.widened.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let stored = self.inner.seed(statement)?;
        match (statement, &stored) {
            (Statement::Put { memory, .. }, Some(Stored { key, revision })) => {
                (self.pairs).insert(key.clone(), (memory.lineage.clone(), *revision));
            }
            (Statement::Correct { key, .. }, Some(Stored { revision, .. })) => {
                let pair = self.pairs.get_mut(key);
                pair.expect("a correction names a stored key").1 = *revision;
            }
            _ => {}
        }
        Ok(stored)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        match state {
            StoreState::Behind { source } if source == MEMORY_SOURCE => {
                self.behind = true;
                let copy = StoreState::Behind {
                    source: DERIVED_SOURCE.into(),
                };
                self.inner.set_store(&copy)
            }
            state => self.inner.set_store(state),
        }
    }

    fn bind(
        &mut self,
        gateway: &str,
        sent: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        let mut sent = sent.clone();
        let sources = &mut sent.request.sources;
        let widens = sources.iter().any(|s| s == MEMORY_SOURCE)
            && !sources.iter().any(|s| s == DERIVED_SOURCE);
        if widens {
            sources.push(DERIVED_SOURCE.into());
        }
        let answer = self.inner.bind(gateway, &sent)?;
        if widens && matches!(answer.body, BindBody::Bound { .. }) {
            self.widened.insert(gateway.into());
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        sent: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let mut sent = sent.clone();
        for source in &mut sent.request.sources {
            // The copy's source is one the case's own Bind did not allow.
            if self.widened.contains(gateway) {
                Self::renamed(source, DERIVED_SOURCE, UNLISTED);
            }
            if self.behind {
                Self::renamed(source, MEMORY_SOURCE, DERIVED_SOURCE);
            }
        }
        let mut answer = self.inner.find(gateway, &sent)?;
        if let (true, FindBody::Found { results, sources }) = (self.behind, &mut answer.body) {
            for result in &mut *results {
                Self::renamed(&mut result.source, DERIVED_SOURCE, MEMORY_SOURCE);
            }
            let superseded = self.miscalls_copy
                && (results.iter())
                    .any(|r| r.source == MEMORY_SOURCE && self.pairs[&r.key].1 != r.revision);
            for report in sources {
                Self::renamed(&mut report.source, DERIVED_SOURCE, MEMORY_SOURCE);
                if superseded
                    && report.source == MEMORY_SOURCE
                    && let Coverage::Complete { freshness } | Coverage::Partial { freshness, .. } =
                        &mut report.coverage
                {
                    *freshness = Freshness::Current;
                }
            }
        }
        // Behind the rename to `memory` above, so a denied report of the copy's source is not read as one of `memory`.
        if let FindBody::Found { sources, .. } = &mut answer.body {
            for report in sources {
                Self::renamed(&mut report.source, UNLISTED, DERIVED_SOURCE);
            }
        }
        self.answers.push((answer.body.clone(), self.pairs.clone()));
        Ok(answer)
    }

    fn read(
        &mut self,
        gateway: &str,
        sent: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.inner.read(gateway, sent)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.widened.remove(gateway);
        self.inner.close(gateway)
    }
}

/// The query of every Find of the table, three terms: a memory's text holds the first `n` of them, so that the ranking
/// of two memories is the order of their counts, whatever their recency.
const QUERY: &str = "sierra tango uniform";

/// A text that holds the first `terms` terms of [`QUERY`], and none where `terms` is 0.
fn text(memory: &str, terms: usize) -> String {
    match terms {
        0 => format!("whiskey of {memory}"),
        terms => format!(
            "{} of {memory}",
            QUERY.split(' ').take(terms).collect::<Vec<_>>().join(" ")
        ),
    }
}

fn put(memory: &str, terms: usize) -> Value {
    put_in(memory, "a", terms)
}

fn put_in(memory: &str, workspace: &str, terms: usize) -> Value {
    json!({"put": {"memory": memory, "workspace": workspace, "category": "DECISION", "summary": text(memory, terms),
        "rationale": "r", "writer": "assistant", "lineage": memory}})
}

fn correct(memory: &str, terms: usize) -> Value {
    let summary = format!("{} corrected", text(memory, terms));
    json!({"correct": {"memory": memory, "summary": summary, "rationale": "r2"}})
}

fn retire(memory: &str) -> Value {
    json!({"retire": {"memory": memory}})
}

fn hide(memory: &str) -> Value {
    json!({"hide": {"memory": memory}})
}

fn caution(memory: &str, word: &str) -> Value {
    json!({"caution": {"memory": memory, "label": word}})
}

fn behind() -> Value {
    json!({"store": {"behind": {"source": "memory"}}})
}

/// A Find on `g` of [`QUERY`] on `memory`, with `members` beside its request's: its name and what it expects.
fn find(limit: u32, members: Value) -> Value {
    let mut call = json!({"gateway": "g", "query": QUERY, "sources": ["memory"], "limit": limit, "deadline_ms": 1000});
    call.as_object_mut()
        .unwrap()
        .extend(members.as_object().unwrap().clone());
    json!({ "find": call })
}

fn read(key: Value, members: Value) -> Value {
    let mut call = json!({"gateway": "g", "source": "memory", "key": key, "deadline_ms": 1000});
    call.as_object_mut()
        .unwrap()
        .extend(members.as_object().unwrap().clone());
    json!({ "read": call })
}

/// A workspace `a`, a memory `kept` in it whose text holds every term, and a Bind on `g` that allows Find and Read on
/// `memory`, then `steps`.
fn steps(steps: &[Value]) -> Vec<Value> {
    let head = [json!({"workspace": {"name": "a"}}), put("kept", 3), bind()];
    head.into_iter().chain(steps.iter().cloned()).collect()
}

fn bind() -> Value {
    json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}})
}

/// A case of these steps that names Find on `memory`, which a step that puts `memory` behind needs.
fn case(steps: Vec<Value>) -> Value {
    json!({"name": "t", "capability": {"source": "memory", "operation": "find"}, "steps": steps})
}

/// What the loader does with a row, which the reference provider bears out.
enum Verdict {
    /// The loader loads it and the provider passes it.
    Loads,
    /// The loader refuses it with these words and the provider fails it.
    Refused(&'static str),
    /// The loader refuses it as a join it cannot judge, and loads the twin, which the provider passes.
    Open(Value),
    /// The loader loads it, and the scripted provider, which answers in time and takes the contract crate's terms,
    /// fails it at its last step: a provider the row's comment names passes it.
    Loaded,
}

/// The loader's verdict on a case, and the provider's result for it: run as the suite runs it where the loader loads
/// it, and unchecked where the loader refuses it.
fn judged(case: &Value) -> (Result<(), String>, CaseResult) {
    let case: Case = serde_json::from_value(case.clone()).expect("a case of the table decodes");
    let (cases, checked) = (std::slice::from_ref(&case), case.check());
    let mut reference = Reference::new();
    let report = match &checked {
        Ok(()) => crate::suite::run(&mut reference, cases, "t"),
        Err(_) => run_unchecked(&mut reference, cases, "t"),
    };
    (
        checked,
        report
            .cases
            .into_iter()
            .next()
            .expect("one case runs")
            .result,
    )
}

/// Where a row's verdict does not hold, what the loader and the provider did.
fn wrong(name: &str, case: &Value, verdict: &Verdict) -> Option<String> {
    let (loaded, run) = judged(case);
    let refused = |words: &str| loaded.as_ref().is_err_and(|reason| reason.contains(words));
    let held = match verdict {
        Verdict::Loads => loaded.is_ok() && run == CaseResult::Pass,
        Verdict::Refused(words) => refused(words) && matches!(run, CaseResult::Fail { .. }),
        Verdict::Open(twin) => {
            (refused(UNNAMED) || refused(RANKED)) && judged(twin) == (Ok(()), CaseResult::Pass)
        }
        Verdict::Loaded => {
            let last = case["steps"].as_array().map_or(0, |steps| steps.len() - 1);
            loaded.is_ok()
                && matches!(run, CaseResult::Fail { step: Some(step), .. } if step == last)
        }
    };
    (!held).then(|| format!("{name}: the loader gives {loaded:?}, the provider {run:?}"))
}

/// A Find of `query` in place of [`QUERY`].
fn find_of(query: &str, limit: u32, members: Value) -> Value {
    let mut call = find(limit, members);
    call["find"]["query"] = query.into();
    call
}

/// A memory of `a` whose summary is `summary`.
fn put_text(memory: &str, summary: &str) -> Value {
    let mut put = put(memory, 0);
    put["put"]["summary"] = summary.into();
    put
}

fn bounded(mut case: Value, bound: u32) -> Value {
    case["scan_bound"] = bound.into();
    case
}

type Row = (&'static str, Value, Verdict);

/// Rules 1 and 2: a memory a Find states is in its pool at its latest revision, and a count is at most the pool.
fn pool_rows() -> Vec<Row> {
    use Verdict::{Loads, Refused};
    let includes = |memories: &[&str]| json!({"expect": {"includes": memories}});
    let count = |count: usize| json!({"expect": {"count": count}});
    let far = [json!({"workspace": {"name": "b"}}), put_in("far", "b", 3)];
    let past = json!({"correct": {"memory": "other", "summary": format!("sierra tango {}", "x".repeat(512 * 1024)),
        "rationale": "r"}});
    let named = |members: Value| {
        let mut members = members;
        members["name"] = "l".into();
        members
    };
    // A rejected approach whose text holds a term of the query and whose summary names its expiry.
    let rejected = |expires: &str| {
        let summary = format!(
            "Trigger: sierra\nRejected strategy: retry\nRejection reason: it loops\nExpires at: {expires}"
        );
        let mut put = put_text("lapsed", &summary);
        put["put"]["category"] = "REJECTED_APPROACH".into();
        put
    };
    vec![
        (
            "rule 1: the copy holds each memory a Find states, at its latest revision",
            case(steps(&[
                put("other", 2),
                behind(),
                put("lag", 1),
                find(5, includes(&["kept", "other"])),
            ])),
            Loads,
        ),
        (
            "rule 1: a memory corrected behind the copy",
            case(steps(&[
                behind(),
                correct("kept", 3),
                find(5, includes(&["kept"])),
            ])),
            Refused(POOL),
        ),
        (
            "rule 1: a memory put behind the copy",
            case(steps(&[
                behind(),
                put("lag", 1),
                find(5, includes(&["lag"])),
            ])),
            Refused(POOL),
        ),
        (
            "rule 2 (F4): a count of two from a copy of one memory, a correction and a prefix",
            case(steps(&[
                behind(),
                put("other", 2),
                find(2, named(count(2))),
                correct("kept", 3),
                find(1, json!({"expect": {"prefix_of": "l"}})),
            ])),
            Refused(POOLED),
        ),
        (
            "rule 2 (F4): the same with both memories in the copy, which a put behind it makes stale",
            case(steps(&[
                put("other", 2),
                behind(),
                put("lag", 1),
                find(
                    2,
                    named(json!({"expect": {"count": 2, "includes": ["kept", "other"]}})),
                ),
                correct("kept", 3),
                find(1, json!({"expect": {"prefix_of": "l"}})),
            ])),
            Loads,
        ),
        (
            "rule 2 (F4): a count above the memories the binding reaches",
            case(steps(&[far[0].clone(), far[1].clone(), find(5, count(2))])),
            Refused(POOLED),
        ),
        (
            "rule 2 (F5): a correction past a text bound takes its memory out of the pool",
            case(steps(&[put("other", 2), past, find(5, count(2))])),
            Refused(POOLED),
        ),
        (
            "rule 2 (1342 L7): a count above the scan bound",
            bounded(case(steps(&[put("other", 2), find(5, count(2))])), 1),
            Refused(POOLED),
        ),
        (
            "rule 2 (1342 L7): stated memories above the scan bound",
            bounded(
                case(steps(&[
                    put("other", 2),
                    find(5, includes(&["kept", "other"])),
                ])),
                1,
            ),
            Refused("a Find holds more memories than its scan bound reads"),
        ),
        (
            "rule 2: equal Finds under a scan bound that share entries on a copy alone, across corrections",
            {
                let both = |members: Value| {
                    let mut call = find(5, members);
                    call["find"]["sources"] = json!(["memory", DERIVED_SOURCE]);
                    call
                };
                let mut shared = steps(&[
                    put("other", 2),
                    json!({"store": {"behind": {"source": DERIVED_SOURCE}}}),
                    correct("kept", 3),
                    both(json!({"name": "x", "expect": {"count": 2}})),
                    correct("kept", 3),
                    correct("other", 2),
                    both(json!({"expect": {"equal_to": "x"}})),
                ]);
                shared[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
                let mut shared = bounded(case(shared), 1);
                shared["capability"]["source"] = DERIVED_SOURCE.into();
                shared
            },
            Refused(POOLED),
        ),
        // Rejects a pool that keeps a rejected approach whose summary has expired, which Find leaves out.
        (
            "rule 2: a count that needs a rejected approach whose summary has expired",
            case(steps(&[rejected("1"), find(5, count(2))])),
            Refused(POOLED),
        ),
        (
            "rule 2: the same where the approach expires far ahead",
            case(steps(&[rejected("9007199254740991"), find(5, count(2))])),
            Loads,
        ),
        // Rejects a pool the scan bound does not cap, which leaves the longer answer room behind the prefix's cut.
        (
            "rule 2: under a scan bound of one, a prefix that excludes the one memory its longer Find holds",
            bounded(
                case(steps(&[
                    put("other", 2),
                    correct("kept", 3),
                    find(5, named(includes(&["kept"]))),
                    find(
                        1,
                        json!({"expect": {"prefix_of": "l", "excludes": ["kept"]}}),
                    ),
                ])),
                1,
            ),
            Refused(CLASH),
        ),
    ]
}

/// Rule 3: a report says `stale` exactly where the copy differs from the records the binding sees, in a key or a
/// revision, and joined Finds report one word.
fn report_rows() -> Vec<Row> {
    use Verdict::{Loads, Refused};
    let report =
        |word: &str| json!([{"source": "memory", "outcome": "complete", "freshness": word}]);
    let longer = |expect: Value| find(2, json!({"name": "l", "expect": expect}));
    let prefix = find(1, json!({"expect": {"prefix_of": "l"}}));
    let oversized = {
        let mut put = put("lag", 1);
        put["put"]["rationale"] = "r".repeat(512 * 1024 + 1).into();
        put
    };
    let lost = json!({"store": "unavailable"});
    let partial = json!([{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}]);
    let l_with = |sources: Value| json!({"name": "l", "expect": {"count": 0, "sources": sources}});
    let of_l = json!({"expect": {"prefix_of": "l"}});
    let termless = |sources: Value| {
        let find = find_of(
            " ? ! ",
            5,
            json!({"expect": {"count": 0, "sources": sources}}),
        );
        case(steps(&[json!({"store": "unavailable"}), find]))
    };
    let behind_bound =
        |one: Value, two: Value| bounded(case(steps(&[put("other", 2), one, two])), 1);
    let none = |limit: u32, members: Value| find_of("yankee", limit, members);
    // Finds of `derived` of a query no memory matches, so that each count names every memory it finds.
    let derived = |members: Value| {
        let mut call = find_of("yankee", 5, members);
        call["find"]["sources"] = json!([DERIVED_SOURCE]);
        call
    };
    let termless_behind = |query: &str, word: &str| {
        let sources = json!([{"source": DERIVED_SOURCE, "outcome": "complete", "freshness": word}]);
        let mut steps = steps(&[
            json!({"store": {"behind": {"source": DERIVED_SOURCE}}}),
            put("lag", 1),
            derived(json!({"expect": {"count": 0, "sources": sources}})),
        ]);
        steps[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        steps[5]["find"]["query"] = query.into();
        let mut case = case(steps);
        case["capability"]["source"] = DERIVED_SOURCE.into();
        case
    };
    let mut on_derived = steps(&[
        put("other", 2),
        json!({"store": {"behind": {"source": DERIVED_SOURCE}}}),
        derived(json!({"name": "x", "expect": {"count": 0}})),
        hide("other"),
        derived(json!({"expect": {"equal_to": "x"}})),
    ]);
    on_derived[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
    let mut on_derived = case(on_derived);
    on_derived["capability"]["source"] = DERIVED_SOURCE.into();
    // A Find of `memory` and of `derived` behind its copy, which counts a result of each source for one memory, with a
    // statement between the copy and the Find.
    let both = |between: Option<Value>, expect: Value| {
        let mut both = steps(&[json!({"store": {"behind": {"source": DERIVED_SOURCE}}})]);
        both.extend(between);
        both.push(find(5, json!({ "expect": expect })));
        let last = both.len() - 1;
        both[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        both[last]["find"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        let mut both = case(both);
        both["capability"]["source"] = DERIVED_SOURCE.into();
        both
    };
    let mut lost_copy = steps(&[
        json!({"store": {"behind": {"source": DERIVED_SOURCE}}}),
        json!({"store": "unavailable"}),
        find(5, json!({"expect": {"count": 1}})),
    ]);
    lost_copy[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
    lost_copy[5]["find"]["sources"] = json!([DERIVED_SOURCE]);
    let mut lost_copy = case(lost_copy);
    lost_copy["capability"]["source"] = DERIVED_SOURCE.into();
    // The same Find, stating that it found nothing and that the copy was searched.
    let mut lost_report = lost_copy.clone();
    lost_report["steps"][5]["find"]["expect"] = json!({"count": 0, "sources": [{"source": DERIVED_SOURCE,
        "outcome": "complete", "freshness": "current"}]});
    vec![
        // Rejects a joined-pools bound that stops counting where a Find also searches a source put behind.
        (
            "rule 2: equal Finds of memory and a copy, of bindings that reach no memory in common",
            {
                let mut two = case(vec![
                    json!({"workspace": {"name": "a"}}),
                    json!({"workspace": {"name": "b"}}),
                    put_in("near", "a", 3),
                    put_in("far", "b", 3),
                    bind(),
                    bind(),
                    json!({"store": {"behind": {"source": DERIVED_SOURCE}}}),
                    find(1, json!({"name": "x", "expect": {"count": 1}})),
                    find(1, json!({"expect": {"equal_to": "x"}})),
                ]);
                two["capability"]["source"] = DERIVED_SOURCE.into();
                let steps = two["steps"].as_array_mut().unwrap();
                steps[5]["bind"]["gateway"] = "h".into();
                steps[5]["bind"]["workspace"] = "b".into();
                steps[8]["find"]["gateway"] = "h".into();
                for at in [4, 5] {
                    steps[at]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
                }
                for at in [7, 8] {
                    steps[at]["find"]["sources"] = json!(["memory", DERIVED_SOURCE]);
                }
                two
            },
            Refused(POOLED),
        ),
        // Rejects a loader that gives a query with no term of `query_terms`, whose terms a provider decides, the empty
        // query's word `current`: one that takes `?` for a term reads the copy, which a put behind it makes stale. The
        // row behind it holds the other direction: a provider that finds no term there reads nothing.
        (
            "rule 3: a query with no term of the contract crate's, stated stale behind a stale copy",
            termless_behind(" ? ! ", "stale"),
            Verdict::Loaded,
        ),
        (
            "rule 3: the same query, stated current behind a stale copy",
            termless_behind(" ? ! ", "current"),
            Loads,
        ),
        (
            "rule 3: a query of spaces alone, stated stale behind a stale copy",
            termless_behind("  ", "stale"),
            Refused(EMPTY),
        ),
        // Rejects a pool of `memory` alone counted against a Find that also searches a source put behind.
        (
            "rule 2: a Find of memory and of a source put behind counts each source's pool",
            both(None, json!({"count": 2})),
            Loads,
        ),
        // Rejects a pool of a source put behind that is read at the Find's step: its copy lacks a memory put since.
        (
            "rule 2: a count that needs a memory put behind the copy from the source the case put behind",
            both(Some(put("lag", 1)), json!({"count": 4})),
            Refused(POOLED),
        ),
        // Rejects exclusions taken out of every source's pool: `excludes` reads the results of `memory` alone, and the
        // copy still holds the text that a correction took the query's terms from.
        (
            "rule 2: a memory excluded from memory's results and found in the copy of a source put behind",
            both(
                Some(correct("kept", 0)),
                json!({"count": 1, "excludes": ["kept"]}),
            ),
            Loads,
        ),
        (
            "rule 3 (F1, 1406 N1): a put retired behind the copy leaves it current, stated stale",
            case(steps(&[
                behind(),
                put("lag", 1),
                retire("lag"),
                longer(json!({"sources": report("stale")})),
                correct("kept", 3),
                prefix.clone(),
            ])),
            Refused(STALE),
        ),
        (
            "rule 3 (F1, 1406 N1): a put hidden behind the copy, a longer Find with no report, a correction",
            case(steps(&[
                behind(),
                put("lag", 1),
                hide("lag"),
                longer(json!({"count": 1})),
                correct("kept", 3),
                prefix.clone(),
            ])),
            Refused(STALE),
        ),
        (
            "rule 3 (F1): a put past a bound hidden behind the copy, stated stale",
            case(steps(&[
                behind(),
                oversized,
                hide("lag"),
                longer(json!({"sources": report("stale")})),
                correct("kept", 3),
                prefix.clone(),
            ])),
            Refused(STALE),
        ),
        (
            "rule 3: a put the binding sees behind the copy makes both Finds stale across a correction",
            case(steps(&[
                behind(),
                put("lag", 1),
                longer(json!({"includes": ["kept"], "sources": report("stale")})),
                correct("kept", 3),
                prefix.clone(),
            ])),
            Loads,
        ),
        (
            "rule 3 (1342 L6): the empty query states partial",
            case(steps(&[find_of(
                "",
                5,
                json!({"expect": {"sources": [{"source": "memory", "outcome": "partial",
                "gap": "scan_bound", "freshness": "current"}]}}),
            )])),
            Refused("a Find of the empty query reads no record"),
        ),
        (
            "rule 3 (1342 L6): the empty query states stale",
            case(steps(&[find_of(
                "",
                5,
                json!({"expect": {"sources": report("stale")}}),
            )])),
            Refused("a Find of the empty query reads no record"),
        ),
        (
            "rule 3 (1395 R18): a prefix behind the loss of a Find that reported its source searched",
            case(steps(&[
                none(
                    2,
                    json!({"name": "l", "expect": {"count": 0, "sources": report("current")}}),
                ),
                lost,
                none(1, json!({"expect": {"prefix_of": "l"}})),
            ])),
            Refused("a Find behind the loss of the store reports a source it reads unavailable"),
        ),
        (
            "rule 3 (1406 R7): Finds joined across a hide while the derived source they ask is behind",
            on_derived,
            Refused(STALE),
        ),
        // Rejects a loader that counts a caution as a change of the records it compares.
        (
            "rule 3 (F7): a caution changes no key or revision, so the copy stays current across it",
            case(steps(&[
                behind(),
                caution("kept", "outdated"),
                find(
                    5,
                    json!({"expect": {"labels": {"kept": "outdated"}, "sources": report("current")}}),
                ),
            ])),
            Loads,
        ),
        // Rejects a loader that compares every record of the store, and not the binding's own.
        (
            "rule 3 (F7): a write to a memory of a workspace the binding does not reach leaves the copy current",
            case(steps(&[
                json!({"workspace": {"name": "b"}}),
                behind(),
                put_in("far", "b", 3),
                find(
                    5,
                    json!({"expect": {"includes": ["kept"], "sources": report("current")}}),
                ),
            ])),
            Loads,
        ),
        // The longer Find may stop at its scan bound where the empty-query prefix vouches for its cut (F8 of #1464).
        (
            "rule 3 (1342 L6, F8): an empty-query prefix of a Find that states partial",
            behind_bound(
                none(5, l_with(partial.clone())),
                find_of("", 1, of_l.clone()),
            ),
            Loads,
        ),
        // Rejects a rule that lets only a Find the empty-query one is a prefix of state the scan bound.
        (
            "rule 3 (F8): an empty-query prefix beside a sibling prefix that states partial",
            bounded(
                case(steps(&[
                    put("other", 2),
                    none(5, l_with(partial.clone())),
                    find_of("", 1, of_l.clone()),
                    none(1, json!({"expect": {"prefix_of": "l", "sources": partial}})),
                ])),
                1,
            ),
            Loads,
        ),
        // Rejects a rule that takes any gap of a longer Find for a vouched cut.
        (
            "rule 3 (F8): an empty-query prefix of a Find that states partial with another gap",
            behind_bound(
                none(
                    5,
                    l_with(
                        json!([{"source": "memory", "outcome": "partial", "gap": "deadline",
                        "freshness": "current"}]),
                    ),
                ),
                find_of("", 1, of_l.clone()),
            ),
            Refused(EMPTY),
        ),
        // Rejects a rule that holds the direct prefixes of an empty-query Find alone to its report.
        (
            "rule 3 (F8): a prefix two links below an empty-query Find states partial",
            bounded(
                case(steps(&[
                    put("other", 2),
                    find_of("", 5, json!({"name": "l", "expect": {"count": 0}})),
                    none(3, json!({"name": "m", "expect": {"prefix_of": "l"}})),
                    none(1, json!({"expect": {"prefix_of": "m", "sources": partial}})),
                ])),
                1,
            ),
            Refused(EMPTY),
        ),
        // Behind the loss a termless prefix reads no record either; rejects a rule that judges it by the longer
        // Find's report alone.
        (
            "rule 3 (F8): behind the loss a termless prefix of a Find that states partial",
            bounded(
                case(steps(&[
                    put("other", 2),
                    none(5, l_with(partial.clone())),
                    json!({"store": "unavailable"}),
                    find_of(" ? ! ", 1, of_l.clone()),
                ])),
                1,
            ),
            Loads,
        ),
        (
            "rule 3 (1342 L6): a prefix that states partial of an empty-query Find",
            behind_bound(
                find_of("", 5, json!({"name": "l", "expect": {"count": 0}})),
                none(1, json!({"expect": {"prefix_of": "l", "sources": partial}})),
            ),
            Refused(EMPTY),
        ),
        // Spaces alone are the empty query here too; rejects a loader that reads `""` alone as it in this rule.
        (
            "rule 3: a prefix that states partial of a Find of spaces alone",
            behind_bound(
                find_of("  ", 5, json!({"name": "l", "expect": {"count": 0}})),
                none(1, json!({"expect": {"prefix_of": "l", "sources": partial}})),
            ),
            Refused(EMPTY),
        ),
        (
            "rule 3 (1342 L6): an empty-query prefix of a Find that states complete and current",
            case(steps(&[
                none(5, l_with(report("current"))),
                find_of("", 1, of_l.clone()),
            ])),
            Loads,
        ),
        (
            "rule 3: behind the loss a Find of a query with no term states partial",
            termless(partial.clone()),
            Refused(LOSS),
        ),
        (
            "rule 2: behind the loss a source the case put behind gives no result",
            lost_copy,
            Refused("a Find of an unavailable store finds no memory"),
        ),
        (
            "rule 3: behind the loss a Find of a query with no term states complete and current",
            termless(report("current")),
            Loads,
        ),
        // Rejects a loader that reads a source a step put behind as answering apart from the lost store.
        (
            "rule 3: behind the loss a source the case put behind is not reported searched",
            lost_report,
            Refused(LOSS),
        ),
        // Rejects a loader that gives the empty query no word: it answers `current` beside a Find of a stale copy.
        (
            "rule 3: an empty-query Find equal to a Find that reads a stale copy, neither stating a report",
            case(steps(&[
                behind(),
                put("lag", 1),
                none(5, json!({"name": "x", "expect": {"count": 0}})),
                find_of("", 5, json!({"expect": {"equal_to": "x"}})),
            ])),
            Refused(STALE),
        ),
        // The same of spaces alone; rejects a loader that gives the word `current` to `""` alone.
        (
            "rule 3: a Find of spaces alone equal to a Find that reads a stale copy, neither stating a report",
            case(steps(&[
                behind(),
                put("lag", 1),
                none(5, json!({"name": "x", "expect": {"count": 0}})),
                find_of("  ", 5, json!({"expect": {"equal_to": "x"}})),
            ])),
            Refused(STALE),
        ),
        // Rejects a loader that holds a Find behind the loss, which states no report, to the word of the Find ahead of
        // it. The row holds the loader's present reading: ahead of the loss a source may also answer `unavailable`, as
        // a client whose deadline ended answers it, so a lost store's Find that states no report joins any word.
        (
            "rule 3: a prefix behind the loss of a Find that states no report, as a client's own deadline answers both",
            case(steps(&[
                none(2, json!({"name": "l", "expect": {"count": 0}})),
                json!({"store": "unavailable"}),
                none(1, json!({"expect": {"prefix_of": "l"}})),
            ])),
            Verdict::Loaded,
        ),
    ]
}

/// Rule 4: a memory joined answers both hold has one entry in both pools, and one the prefix cannot hold ranks past
/// its cut with each memory the longer answer ranks behind it.
fn join_rows() -> Vec<Row> {
    use Verdict::{Loads, Refused};
    let named = |name: &str, limit: u32, expect: Value| {
        find(limit, json!({"name": name, "expect": expect}))
    };
    let joined = |limit: u32, expect: Value| find(limit, json!({ "expect": expect }));
    let ranked = json!({"count": 2, "before": [["kept", "other"]]});
    let excluded = json!({"prefix_of": "l", "excludes": ["kept"]});
    let prefix = json!({"prefix_of": "l"});
    // Two answers of one-term queries that share `sa` and `sb`, ranked by recency: `sa`, put last, ranks first in both.
    let shared = |memories: [&str; 4]| {
        let texts = [
            ("sc", "charlie"),
            ("sd", "delta"),
            ("sb", "charlie delta"),
            ("sa", "charlie delta"),
        ];
        let puts: Vec<Value> = memories
            .iter()
            .map(|m| put_text(m, texts.iter().find(|t| t.0 == *m).unwrap().1))
            .collect();
        puts
    };
    let of = |query: &str, limit: u32, members: Value| find_of(query, limit, members);
    let two = |writes: &[Value]| {
        let mut all = shared(["sc", "sd", "sb", "sa"]);
        all.extend([
            of(
                "charlie",
                3,
                json!({"name": "l1", "expect": {"count": 3, "includes": ["sa", "sb", "sc"]}}),
            ),
            of(
                "delta",
                3,
                json!({"name": "l2", "expect": {"count": 3, "includes": ["sa", "sb", "sd"]}}),
            ),
        ]);
        all.extend(writes.iter().cloned());
        all
    };
    let mut sibling = two(&[caution("sd", "disputed")]);
    sibling.extend([
        of(
            "charlie",
            1,
            json!({"name": "p", "expect": {"prefix_of": "l1"}}),
        ),
        of(
            "delta",
            1,
            json!({"expect": {"equal_to": "p", "prefix_of": "l2"}}),
        ),
    ]);
    let mut excluding = two(&[]);
    excluding.extend([
        of(
            "charlie",
            1,
            json!({"name": "p", "expect": {"prefix_of": "l1", "excludes": ["sa", "sb"]}}),
        ),
        of(
            "delta",
            1,
            json!({"expect": {"equal_to": "p", "prefix_of": "l2"}}),
        ),
    ]);
    vec![
        (
            "rule 4 (F2): an equality across a correction where both Finds read one stale copy",
            case(steps(&[
                behind(),
                put("lag", 1),
                named("x", 5, json!({"includes": ["kept"]})),
                correct("kept", 3),
                joined(5, json!({"equal_to": "x"})),
            ])),
            Loads,
        ),
        (
            "rule 4 (F6): a second copy between the longer Find and the correction",
            case(steps(&[
                behind(),
                put("lag", 1),
                named("l", 2, json!({"count": 1, "includes": ["kept"]})),
                behind(),
                correct("kept", 3),
                joined(1, prefix.clone()),
            ])),
            Loads,
        ),
        (
            "rule 4 (1406 N2): a longer Find states a caution's label, a correction clears it, a prefix",
            case(steps(&[
                behind(),
                put("lag", 1),
                caution("kept", "outdated"),
                named("l", 2, json!({"count": 1, "labels": {"kept": "outdated"}})),
                correct("kept", 3),
                joined(1, prefix.clone()),
            ])),
            Refused(ACROSS),
        ),
        (
            "rule 4 (F3, 1395 R15, R9): a prefix of one excludes the first of two ranked memories",
            case(steps(&[
                put("other", 2),
                named("l", 3, ranked.clone()),
                joined(1, excluded.clone()),
            ])),
            Refused(CLASH),
        ),
        (
            "rule 4 (F3, 1395 R15): the same behind a correction of the first",
            case(steps(&[
                put("other", 2),
                correct("kept", 3),
                named("l", 3, ranked.clone()),
                joined(1, excluded.clone()),
            ])),
            Refused(CLASH),
        ),
        (
            "rule 4 (F3, 1395 R15): the same across a correction of the first",
            case(steps(&[
                put("other", 2),
                named("l", 3, ranked.clone()),
                correct("kept", 3),
                joined(1, excluded.clone()),
            ])),
            Refused(CLASH),
        ),
        (
            "rule 4 (1406 N4): a retirement of the first of two ranked memories, a prefix that names none",
            case(steps(&[
                put("other", 2),
                named("l", 2, json!({"before": [["kept", "other"]]})),
                retire("kept"),
                joined(1, prefix.clone()),
            ])),
            Refused(CLASH),
        ),
        (
            "rule 4 (1406 N4): the same across a correction",
            case(steps(&[
                put("other", 2),
                named("l", 2, json!({"before": [["kept", "other"]]})),
                correct("kept", 3),
                joined(1, prefix.clone()),
            ])),
            Refused(CLASH),
        ),
        (
            "rule 4 (1395 R14, R9): a prefix of two answers that share two memories excludes both",
            case(steps(&excluding)),
            Refused(CLASH),
        ),
        (
            "rule 4 (1406 N3): a caution of a memory one of two longer answers alone holds, two equal prefixes",
            case(steps(&sibling)),
            Loads,
        ),
        (
            "rule 4 (1395 R16): a prefix equal to a Find that ran before the longer answer's first memory was put",
            case(steps(&[
                named("p", 1, json!({"count": 1})),
                put("other", 3),
                named("l", 5, json!({"count": 2, "before": [["other", "kept"]]})),
                joined(1, json!({"equal_to": "p", "prefix_of": "l"})),
            ])),
            Refused(CLASH),
        ),
        // Rejects a loader that refuses every write of a memory the longer answer names: the twin, whose longer answer
        // ranks the cautioned memory behind the other, loads.
        (
            "rule 4 (F7): a memory the longer answer names, cautioned between, ranks past the prefix's cut by its order",
            case(steps(&[
                put("other", 2),
                named("l", 5, json!({"count": 2, "includes": ["kept", "other"]})),
                caution("other", "disputed"),
                joined(1, prefix.clone()),
            ])),
            Verdict::Open(case(steps(&[
                put("other", 2),
                named("l", 5, json!({"count": 2, "before": [["kept", "other"]]})),
                caution("other", "disputed"),
                joined(1, prefix.clone()),
            ]))),
        ),
        // Rejects a loader that follows the longer answer's order one step past a memory the prefix cannot hold.
        (
            "rule 4: a memory the prefix cannot hold ranks past its cut with every memory ranked behind it",
            case(steps(&[
                put("alpha", 2),
                put("beta", 1),
                named(
                    "l",
                    3,
                    json!({"count": 3, "before": [["kept", "alpha"], ["alpha", "beta"]]}),
                ),
                joined(1, excluded.clone()),
            ])),
            Refused(CLASH),
        ),
        (
            "rule 4: the same where a third memory ranks first",
            case(steps(&[
                put("other", 2),
                put("third", 3),
                named("l", 3, json!({"count": 3, "before": [["kept", "other"]]})),
                joined(1, excluded.clone()),
            ])),
            Loads,
        ),
        // Rejects a prefix window counted with the memories that rank past its cut.
        (
            "rule 4: a prefix whose window holds no memory but those ranked past its cut",
            case(steps(&[
                put("alpha", 2),
                put("beta", 1),
                named(
                    "l",
                    5,
                    json!({"includes": ["kept"], "before": [["kept", "alpha"]]}),
                ),
                joined(1, json!({"prefix_of": "l", "excludes": ["kept", "beta"]})),
            ])),
            Refused(CLASH),
        ),
        // Rejects a loader that holds the prefix's cut to the room behind it alone, and not to the memories it holds.
        (
            "rule 4: a prefix whose window no memory both answers may hold can fill",
            case(steps(&[
                put("other", 2),
                put("third", 1),
                named("l", 3, json!({"includes": ["kept"]})),
                correct("kept", 3),
                joined(2, json!({"prefix_of": "l", "excludes": ["other"]})),
            ])),
            Refused(CLASH),
        ),
        // Rejects a loader that holds a prefix's count to its own pool alone: the one memory both Finds count stands
        // in the first copy uncorrected and in the second corrected, and a put behind the second keeps both stale.
        (
            "rule 4: a second copy between the Finds holds the one memory they count at another revision",
            case(steps(&[
                behind(),
                correct("kept", 3),
                named("l", 2, json!({"count": 1})),
                behind(),
                put("lag", 1),
                joined(1, prefix.clone()),
            ])),
            Refused(CLASH),
        ),
        // Rejects a loader that lets a prefix hold a memory and exclude one its longer answer ranks ahead of it, where
        // the prefix has room for a third memory and the longer answer for both behind the prefix's cut.
        (
            "rule 4: a prefix holds the second of two ranked memories and excludes the first",
            case(steps(&[
                put("other", 2),
                put("third", 1),
                put("fourth", 1),
                put("fifth", 1),
                named("l", 5, json!({"count": 5, "before": [["kept", "other"]]})),
                joined(
                    3,
                    json!({"prefix_of": "l", "includes": ["other"], "excludes": ["kept"]}),
                ),
            ])),
            Refused(CLASH),
        ),
        // Rejects a loader that reads the longer Find's own order alone: a prefix of two states the order that ranks
        // the memory cautioned behind it past a prefix of one's cut.
        (
            "rule 4: an order a sibling prefix states places a memory cautioned behind it past the cut",
            case(steps(&[
                put("other", 2),
                named("l", 5, json!({"includes": ["kept", "other"]})),
                joined(2, json!({"prefix_of": "l", "before": [["kept", "other"]]})),
                caution("other", "disputed"),
                joined(1, prefix.clone()),
            ])),
            Loads,
        ),
        // Rejects a loader whose longer answer need not hold the memories its prefix names. Such a loader still
        // refuses the case, by the check of one entry, so the row holds the refusal's words.
        (
            "rule 4: a prefix names a memory put after its longer Find",
            case(steps(&[
                put("third", 1),
                named("l", 5, json!({"count": 2})),
                put("other", 3),
                joined(1, json!({"prefix_of": "l", "includes": ["other"]})),
            ])),
            Refused("is put after a Find that holds it"),
        ),
    ]
}

/// Reads: a write of the memory a Read's key names between joined Reads, the loss beside a call that needs a
/// correction followed, and the rows a branch of the Read's own check stands on.
fn read_rows() -> Vec<Row> {
    use Verdict::{Loads, Refused};
    let latest = json!({"latest": "kept"});
    let joined = |key: &Value, write: Value| {
        steps(&[
            read(key.clone(), json!({"name": "x", "expect": {}})),
            write,
            read(key.clone(), json!({"expect": {"equal_to": "x"}})),
        ])
    };
    let content = json!({"expect": {"outcome": "content", "memory": "kept"}});
    let mut writer = put("other", 2);
    writer["put"]["writer"] = "w".repeat(4097).into();
    // Reads of a corrected memory joined across the loss, beside a call that needs the correction followed.
    let across_loss = |call: Value| {
        case(steps(&[
            correct("kept", 3),
            read(latest.clone(), json!({"name": "x", "expect": {}})),
            call,
            json!({"store": "unavailable"}),
            read(latest.clone(), json!({"expect": {"equal_to": "x"}})),
        ]))
    };
    const LOST: &str = "a Read of memory to which the store is lost answers unavailable, and one to which it stands does not";
    let malformed = |members: Value| {
        let mut call = read(latest.clone(), members);
        call["read"]["extra"] = json!({"verbose": true});
        call
    };
    vec![
        (
            "1395 R9: Reads of a corrected memory joined across the loss, beside a Read that needs the correction followed",
            case(steps(&[
                correct("kept", 3),
                read(latest.clone(), json!({"name": "x", "expect": {}})),
                read(latest.clone(), content.clone()),
                json!({"store": "unavailable"}),
                read(latest.clone(), json!({"expect": {"equal_to": "x"}})),
            ])),
            Refused(
                "a Read of memory to which the store is lost answers unavailable, and one to which it stands does not",
            ),
        ),
        (
            "1406 R7: Reads that name the memory by key alone, joined across a caution",
            case(joined(&latest, caution("kept", "outdated"))),
            Refused(
                "a Read equals an answer of the memory its key names, made before a write of it",
            ),
        ),
        (
            "1406 R7: the same across a hide",
            case(joined(&latest, hide("kept"))),
            Refused(LATER),
        ),
        (
            "1406 R7: the first pair of a memory never corrected, across a caution",
            case(joined(
                &json!({"first": "kept"}),
                caution("kept", "outdated"),
            )),
            Refused(LATER),
        ),
        // Rejects a loader that takes a caution with the word the memory already carries for a write of it: the Read's
        // label is that word on both sides.
        (
            "1487: Reads by the latest key joined across a caution that repeats the memory's word",
            case({
                let mut repeated = joined(&latest, caution("kept", "outdated"));
                repeated.insert(3, caution("kept", "outdated"));
                repeated
            }),
            Loads,
        ),
        // Rejects a loader that drops the repeat in the rule of the key alone: the rule of content reads the writes too.
        (
            "1487: the same where the earlier Read states the memory's content and its word",
            case(steps(&[
                caution("kept", "outdated"),
                read(
                    latest.clone(),
                    json!({"name": "x", "expect": {"outcome": "content", "memory": "kept", "label": "outdated"}}),
                ),
                caution("kept", "outdated"),
                read(latest.clone(), json!({"expect": {"equal_to": "x"}})),
            ])),
            Loads,
        ),
        // Rejects a loader that drops a caution which repeats the word ahead of it, and not one after which the word
        // stands as the earlier Read carried it.
        (
            "1487: the same across two cautions, the second of which gives the memory its first word back",
            case({
                let mut back = joined(&latest, caution("kept", "disputed"));
                back.insert(3, caution("kept", "outdated"));
                back.insert(6, caution("kept", "outdated"));
                back
            }),
            Loads,
        ),
        // Rejects a loader that takes every caution of a cautioned memory for a repeat: this one changes its word.
        (
            "1487: the same across a caution that changes the memory's word",
            case({
                let mut changed = joined(&latest, caution("kept", "disputed"));
                changed.insert(3, caution("kept", "outdated"));
                changed
            }),
            Refused(LATER),
        ),
        (
            "1406 R7: the same across a correction",
            case(joined(&latest, correct("kept", 3))),
            Refused(LATER),
        ),
        (
            "1406 R7: the same across a retirement",
            case(joined(&latest, retire("kept"))),
            Refused(LATER),
        ),
        // Rejects a loader that refuses a caution between any two Reads of the memory's key.
        (
            "F7: Reads of a revision ahead of the memory's join across a caution, which `changed` does not carry",
            case(joined(
                &json!({"ahead": "kept"}),
                caution("kept", "outdated"),
            )),
            Loads,
        ),
        (
            "1342 L10: missing for a live memory the binding reaches and sees",
            case(steps(&[read(
                latest.clone(),
                json!({"expect": {"outcome": "missing"}}),
            )])),
            Refused("so a Read of its key is not missing"),
        ),
        // Rejects a check that takes any key of a corrected memory for `changed`.
        (
            "1342 L16: changed by the latest key of a corrected memory",
            case(steps(&[
                correct("kept", 3),
                read(
                    latest.clone(),
                    json!({"expect": {"outcome": "changed", "memory": "kept"}}),
                ),
            ])),
            Refused("changed names a memory read ahead or a corrected one at its first pair"),
        ),
        // Rejects a check that asks for the latest key where the memory was never corrected.
        (
            "1342 L17: content by the first key of a memory never corrected",
            case(steps(&[read(json!({"first": "kept"}), content)])),
            Loads,
        ),
        // Rejects a correction that clears a memory's bound whatever its writer, category or lineage.
        (
            "1342 L17: a writer past its bound keeps its memory past it across a correction",
            case(steps(&[
                writer.clone(),
                correct("other", 2),
                find(5, json!({"expect": {"includes": ["other"]}})),
            ])),
            Refused("passes a bound of the contract"),
        ),
        (
            "1406 R7: Reads of a memory past a bound of the contract, joined across a correction",
            {
                let mut unseen = joined(&json!({"latest": "other"}), correct("other", 2));
                unseen.insert(3, writer.clone());
                case(unseen)
            },
            Loads,
        ),
        // Rejects a bound on the corrections a provider follows that a Find's stated memory does not raise.
        (
            "1395 R9: the same beside a Find that states the corrected memory",
            across_loss(find(5, json!({"expect": {"includes": ["kept"]}}))),
            Refused(LOST),
        ),
        // Rejects such a bound that a Read which expects `changed` does not raise.
        (
            "1395 R9: the same beside a Read of the first pair that expects changed",
            across_loss(read(
                json!({"first": "kept"}),
                json!({"expect": {"outcome": "changed", "memory": "kept"}}),
            )),
            Refused(LOST),
        ),
        // Rejects a loader that asks the earlier Read alone whether it saw the memory: a correction inside the bounds
        // lets the later Read see a memory the earlier one read as missing.
        (
            "1406 R7: Reads of a memory past a text bound, joined across a correction that brings it inside",
            {
                let mut past = put("other", 2);
                past["put"]["rationale"] = "r".repeat(512 * 1024 + 1).into();
                let mut back = joined(&json!({"latest": "other"}), correct("other", 2));
                back.insert(3, past);
                case(back)
            },
            Refused(LATER),
        ),
        // Rejects a loader that holds Reads which a provider refuses for their form, and which read no record, to a
        // write of the memory between them.
        (
            "1406 R7: Reads refused for their form, joined by key across a correction",
            case(steps(&[
                malformed(json!({"name": "x", "expect": {}})),
                correct("kept", 3),
                malformed(json!({"expect": {"equal_to": "x"}})),
            ])),
            Loads,
        ),
        // Rejects a loader that judges joined Reads where the binding allows Find: this one allows Read alone.
        (
            "1406 R7: Reads on a binding that allows Read alone, joined by key across a correction",
            {
                let mut calls = joined(&latest, correct("kept", 3));
                calls[2]["bind"]["operations"] = json!(["read"]);
                let mut only = case(calls);
                only["capability"]["operation"] = "read".into();
                only
            },
            Refused(LATER),
        ),
        // Rejects a loader that takes a Read to have seen a memory its binding does not reach: both read `missing`.
        (
            "1406 R7: a Read through a binding that does not reach the memory, joined across its retirement",
            {
                let mut calls = joined(&latest, retire("kept"));
                calls.insert(1, json!({"workspace": {"name": "b"}}));
                calls.insert(4, bind());
                calls[4]["bind"]["gateway"] = "h".into();
                calls[4]["bind"]["workspace"] = "b".into();
                calls[5]["read"]["gateway"] = "h".into();
                case(calls)
            },
            Loads,
        ),
    ]
}

/// A prefix with room behind its cut, across a write of a memory its longer Find names: the contract leaves the order
/// of two such memories to the provider, so the loader leaves the join open unless the longer Find states an order
/// that puts the written memory past the cut; and a stated `stale` of a source no step put behind.
fn ranked_rows() -> Vec<Row> {
    use Verdict::{Open, Refused};
    // `older` and `newer` hold one text unless `ahead`, which gives `older` a second term so that it ranks first.
    let two = |ahead: bool, order: Option<[&str; 2]>, write: Value| {
        let mut whole = json!({"count": 2, "includes": ["older", "newer"]});
        if let Some(order) = order {
            whole["before"] = json!([order]);
        }
        let head = [put("older", if ahead { 2 } else { 1 }), put("newer", 1)];
        let mut all: Vec<Value> = head.into_iter().collect();
        all.extend([
            find(5, json!({"name": "whole", "expect": whole})),
            write,
            find(1, json!({"expect": {"count": 1, "prefix_of": "whole"}})),
        ]);
        let mut steps = steps(&all);
        steps.remove(1);
        case(steps)
    };
    let named = |ahead, order: [&str; 2], write| two(ahead, Some(order), write);
    let unranked = |write: fn(&str) -> Value, memory| two(false, None, write(memory));
    let derived = |puts: &[Value]| {
        let mut all = puts.to_vec();
        all.push(json!({"find": {"gateway": "g", "query": QUERY, "sources": [DERIVED_SOURCE], "limit": 5,
            "deadline_ms": 1000, "expect": {"sources": [{"source": DERIVED_SOURCE, "outcome": "complete",
            "freshness": "stale"}]}}}));
        let mut steps = steps(&all);
        steps[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        steps[2]["bind"]["operations"] = json!(["find"]);
        case(steps)
    };
    let termless = |source: &str| {
        let mut case = derived(&[]);
        let find = &mut case["steps"][3]["find"];
        find["query"] = " ? ! ".into();
        find["sources"] = json!([source]);
        find["expect"]["sources"][0]["source"] = source.into();
        case
    };
    vec![
        (
            "rule 4, left open: a hide of the newer of two memories of one text, a prefix of one",
            unranked(hide, "newer"),
            Open(named(true, ["older", "newer"], hide("newer"))),
        ),
        (
            "rule 4, left open: the same across a retirement of the newer",
            unranked(retire, "newer"),
            Open(named(true, ["older", "newer"], retire("newer"))),
        ),
        (
            "rule 4, left open: the same across a retirement of the older, which the reference ranks second",
            unranked(retire, "older"),
            Open(named(false, ["newer", "older"], retire("older"))),
        ),
        // Rejects a loader that reads a stated order behind the written memory as placing it past the cut.
        (
            "rule 4: an order that ranks the written memory first leaves no room for it",
            named(false, ["newer", "older"], hide("newer")),
            Refused(CLASH),
        ),
        (
            "rule 3: stale stated of derived with no copy behind it",
            derived(&[]),
            Refused(STALE),
        ),
        (
            "rule 3: the same behind a second put",
            derived(&[put("other", 2)]),
            Refused(STALE),
        ),
        // Rejects a loader that gives a query with no term of `query_terms` no word where no copy stands behind its
        // source: both readings of the query answer `current` there.
        (
            "rule 3: stale stated of derived, no copy behind it, for a query with no term",
            termless(DERIVED_SOURCE),
            Refused(STALE),
        ),
        (
            "rule 3: the same of memory",
            termless(MEMORY_SOURCE),
            Refused(STALE),
        ),
    ]
}

/// Two forms an outside seat's mutants of the case files found: `unavailable` with no loss of the store ahead of the
/// call, and `missing` for a live memory the binding reaches and sees at a pair other than its latest.
fn seat_rows() -> Vec<Row> {
    use Verdict::{Loaded, Refused};
    let kept = json!({"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "yankee",
        "rationale": "a memory that stays", "writer": "assistant", "lineage": "kept"}});
    let read = |key: Value, outcome: &str| {
        json!({"read": {"gateway": "g", "source": "memory", "key": key, "deadline_ms": 1000,
            "expect": {"outcome": outcome}}})
    };
    let seat = |head: &[Value], call: Value| {
        let mut steps = vec![json!({"workspace": {"name": "a"}}), kept.clone()];
        steps.extend(head.iter().cloned());
        steps.extend([bind(), call]);
        case(steps)
    };
    let corrected = json!({"correct": {"memory": "kept", "summary": "yankee", "rationale": "a corrected text"}});
    let reports = json!({"count": 0, "sources": [{"source": "memory", "outcome": "unavailable"}]});
    let mapped = {
        let project = |name: &str| json!({"workspace": {"name": name, "directory": "project", "existing_project": true}});
        let mut bound = bind();
        bound["bind"]["workspace"] = "c".into();
        case(vec![
            project("a"),
            project("c"),
            kept.clone(),
            bound,
            read(json!({"latest": "kept"}), "missing"),
        ])
    };
    const MISSING: &str = "so a Read of its key is not missing";
    // Each loads: behind a client whose deadline ended or whose gateway ended, a healthy store's Read or Find is
    // answered `unavailable`, which the crate's runs through a client hold (`tests/through_client.rs`).
    vec![
        (
            "unavailable for the unwritten key, no loss ahead, which a client's own deadline answers",
            seat(&[], read(json!("unwritten"), "unavailable")),
            Loaded,
        ),
        (
            "unavailable for a live memory never corrected at its latest pair, no loss ahead, as a client answers it",
            seat(&[], read(json!({"latest": "kept"}), "unavailable")),
            Loaded,
        ),
        (
            "a report on memory unavailable for a Find with a term, no loss ahead, as an ended gateway answers it",
            seat(&[], find_of("yankee", 5, json!({ "expect": reports }))),
            Loaded,
        ),
        (
            "missing for a live memory at a revision ahead of its latest",
            seat(&[], read(json!({"ahead": "kept"}), "missing")),
            Refused(MISSING),
        ),
        (
            "missing for a corrected memory at its first pair",
            seat(
                std::slice::from_ref(&corrected),
                read(json!({"first": "kept"}), "missing"),
            ),
            Refused(MISSING),
        ),
        (
            "missing for a memory a second workspace of the project reaches",
            mapped,
            Refused(MISSING),
        ),
        (
            "a Read of a live memory's latest pair, equal to a Read of the unwritten key that expects missing",
            case(vec![
                json!({"workspace": {"name": "a"}}),
                kept.clone(),
                bind(),
                json!({"read": {"gateway": "g", "name": "unwritten", "source": "memory", "key": "unwritten",
                    "deadline_ms": 1000, "expect": {"outcome": "missing"}}}),
                json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 1000,
                    "expect": {"equal_to": "unwritten"}}}),
            ]),
            Refused(MISSING),
        ),
    ]
}

/// Rule 5: a write between joined Finds that read a row, of a memory a joined binding reaches and the class does not
/// name, is left open where an answer does not name every memory it finds; a put between them loads.
fn open_rows() -> Vec<Row> {
    use Verdict::{Loads, Open, Refused};
    let named = |name: &str, limit: u32, expect: Value| {
        find(limit, json!({"name": name, "expect": expect}))
    };
    let joined = |limit: u32, expect: Value| find(limit, json!({ "expect": expect }));
    let kept = json!({"includes": ["kept"]});
    let all = json!({"count": 1, "includes": ["kept"]});
    let unfound = |scan: bool| {
        let mut calls = steps(&[
            named("x", 5, json!({})),
            correct("kept", 3),
            joined(5, json!({"equal_to": "x"})),
        ]);
        calls[2]["bind"]["operations"] = json!(["read"]);
        let mut unfound = case(calls);
        unfound["capability"]["operation"] = "read".into();
        if scan { bounded(unfound, 1) } else { unfound }
    };
    // `other` and `third` hold no term of the query, so no answer holds them; the later Find's pool holds two memories
    // across each write, so its count does not name them all.
    let across = |x: Value, write: Value| {
        let head = [put("other", 0), put("third", 0), named("x", 5, x), write];
        case(steps(
            &head
                .into_iter()
                .chain([joined(5, json!({"equal_to": "x"}))])
                .collect::<Vec<_>>(),
        ))
    };
    let far = |write: Value| {
        let head = [json!({"workspace": {"name": "b"}}), put_in("far", "b", 3)];
        let calls = [
            named("x", 5, kept.clone()),
            write,
            joined(5, json!({"equal_to": "x"})),
        ];
        case(steps(&head.into_iter().chain(calls).collect::<Vec<_>>()))
    };
    let three = |members: &[Value]| {
        let head = [put("other", 2), put("third", 1), named("l", 5, json!({}))];
        case(steps(
            &head
                .into_iter()
                .chain(members.iter().cloned())
                .collect::<Vec<_>>(),
        ))
    };
    vec![
        (
            "rule 5 (1406 R3): an equality across a correction of a memory the class does not name",
            across(kept.clone(), correct("other", 0)),
            Open(across(all.clone(), correct("other", 0))),
        ),
        (
            "rule 5 (1406 R3): the same across a retirement",
            across(kept.clone(), retire("other")),
            Open(across(all.clone(), retire("other"))),
        ),
        (
            "rule 5: the same across a hide",
            across(kept.clone(), hide("other")),
            Open(across(all.clone(), hide("other"))),
        ),
        // Rejects a loader that takes a class's count from its statements alone, and not from its pools.
        (
            "rule 5: a retirement leaves the later Find a pool of the one memory the class names",
            case(steps(&[
                put("other", 0),
                named("x", 5, kept.clone()),
                retire("other"),
                joined(5, json!({"equal_to": "x"})),
            ])),
            Loads,
        ),
        // Rejects a loader that counts a put between joined Finds as a write of rule 5.
        (
            "rule 5: a put between joined Finds loads",
            across(kept.clone(), put("fourth", 0)),
            Loads,
        ),
        (
            "rule 5 (1406 R6, C8): a count that a later member of the class states names every memory",
            case(steps(&[
                put("other", 0),
                named("x", 5, kept.clone()),
                caution("other", "disputed"),
                joined(5, json!({"equal_to": "x"})),
                joined(5, json!({"equal_to": "x", "count": 1})),
            ])),
            Loads,
        ),
        (
            "rule 5 (1406 R6, C10): a caution of a memory no joined binding reaches",
            far(caution("far", "outdated")),
            Loads,
        ),
        (
            "rule 5 (1406 R6, C10): Finds that read no row, joined across a caution",
            case(steps(&[
                find_of("", 5, json!({"name": "x", "expect": {}})),
                caution("kept", "outdated"),
                find_of("", 5, json!({"expect": {"equal_to": "x"}})),
            ])),
            Loads,
        ),
        // Rejects a loader that counts a Find of spaces alone among the Finds that read a row.
        (
            "rule 5: Finds of spaces alone, joined across a caution",
            case(steps(&[
                find_of("  ", 5, json!({"name": "x", "expect": {}})),
                caution("kept", "outdated"),
                find_of("  ", 5, json!({"expect": {"equal_to": "x"}})),
            ])),
            Loads,
        ),
        (
            "rule 5 (1406 R6, C12): a prefix whose sibling names all it finds leaves it no memory the caution marks",
            three(&[
                joined(
                    2,
                    json!({"prefix_of": "l", "count": 2, "includes": ["kept", "other"]}),
                ),
                caution("third", "disputed"),
                joined(1, json!({"prefix_of": "l"})),
            ]),
            Loads,
        ),
        (
            "rule 5 (1406 R6, C13): a later member equal to a fully named prefix, across a hide",
            three(&[
                find(
                    1,
                    json!({"name": "p", "expect": {"prefix_of": "l", "includes": ["kept"]}}),
                ),
                hide("third"),
                joined(1, json!({"equal_to": "p"})),
            ]),
            Loads,
        ),
        (
            "rule 5 (F11): under a scan bound, a hide of a memory no joined binding reaches",
            bounded(far(hide("far")), 2),
            Loads,
        ),
        (
            "under a scan bound a hide of a memory the binding reaches changes the rows it reads",
            bounded(
                case(steps(&[
                    put("other", 2),
                    correct("kept", 3),
                    named("x", 5, all.clone()),
                    hide("other"),
                    joined(5, json!({"equal_to": "x"})),
                ])),
                1,
            ),
            Refused(BOUNDED),
        ),
        (
            "the same across a retirement",
            bounded(
                case(steps(&[
                    put("other", 2),
                    correct("kept", 3),
                    named("x", 5, all.clone()),
                    retire("other"),
                    joined(5, json!({"equal_to": "x"})),
                ])),
                1,
            ),
            Refused(BOUNDED),
        ),
        (
            "the same across a correction, which moves the memory into the rows the scan reads",
            bounded(
                case(steps(&[
                    put("other", 2),
                    correct("kept", 3),
                    named("x", 5, all.clone()),
                    correct("other", 2),
                    joined(5, json!({"equal_to": "x"})),
                ])),
                1,
            ),
            Refused(BOUNDED),
        ),
        (
            "rule 5: Finds whose binding allows no Find, joined across a correction",
            unfound(false),
            Loads,
        ),
        ("rule 5: the same under a scan bound", unfound(true), Loads),
        (
            "rule 5: Finds with candidates, which a provider may each refuse, joined across a correction",
            {
                let offered = |members: Value| {
                    let mut call = find(5, members);
                    call["find"]["candidates"] = json!([]);
                    call
                };
                case(steps(&[
                    offered(json!({"name": "x", "expect": {}})),
                    correct("kept", 3),
                    offered(json!({"expect": {"equal_to": "x"}})),
                ]))
            },
            Loads,
        ),
        // Rejects a scan-bound refusal that takes a caution, which changes no row the scan reads.
        (
            "under a scan bound a caution between joined Finds that name every memory loads",
            bounded(
                case(steps(&[
                    put("other", 2),
                    correct("kept", 3),
                    named("x", 5, all.clone()),
                    caution("other", "disputed"),
                    joined(5, json!({"equal_to": "x"})),
                ])),
                1,
            ),
            Loads,
        ),
        // Rejects a loader that counts the reach of a Find that reads no row: the empty query on `g` reads none, and
        // the binding of `h` does not reach the cautioned memory.
        (
            "rule 5: a caution of a memory that only the binding of a Find of the empty query reaches",
            {
                let mut two = case(vec![
                    json!({"workspace": {"name": "a"}}),
                    json!({"workspace": {"name": "b"}}),
                    put_in("near", "a", 3),
                    put_in("far", "b", 0),
                    bind(),
                    bind(),
                    find_of("", 5, json!({"name": "x", "expect": {}})),
                    caution("near", "outdated"),
                    joined(5, json!({"equal_to": "x"})),
                ]);
                let steps = two["steps"].as_array_mut().unwrap();
                steps[5]["bind"]["gateway"] = "h".into();
                steps[5]["bind"]["workspace"] = "b".into();
                steps[8]["find"]["gateway"] = "h".into();
                two
            },
            Loads,
        ),
    ]
}

/// The forms the review of the rule left over (issue #1515).
fn remainder_rows() -> Vec<Row> {
    use Verdict::{Loaded, Loads, Refused};
    let stale = json!([{"source": "memory", "outcome": "complete", "freshness": "stale"}]);
    let both = |members: Value| {
        let mut call = find(5, members);
        call["find"]["sources"] = json!(["memory", DERIVED_SOURCE]);
        call
    };
    let mut shared = steps(&[
        put("other", 2),
        json!({"store": {"behind": {"source": DERIVED_SOURCE}}}),
        correct("kept", 3),
        both(json!({"name": "x", "expect": {"count": 2}})),
        both(json!({"expect": {"equal_to": "x"}})),
    ]);
    shared[2]["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
    let mut shared = bounded(case(shared), 1);
    shared["capability"]["source"] = DERIVED_SOURCE.into();
    let latest = json!({"latest": "kept"});
    let partial = json!([{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}]);
    let none = |members: Value| find_of("yankee", 5, members);
    let on_unbound = |members: Value| {
        let mut call = find(5, members);
        call["find"]["gateway"] = "unbound".into();
        call
    };
    vec![
        // Rejects a loader that holds only a stated `complete` to the loss.
        (
            "C53: behind the loss a lone Find of a query with a term states partial",
            bounded(
                case(steps(&[
                    json!({"store": "unavailable"}),
                    none(json!({"expect": {"count": 0, "sources": partial}})),
                ])),
                1,
            ),
            Refused(LOSS),
        ),
        // Rejects a loader that judges a termless Find behind the loss only where it states `current`.
        (
            "C22: behind the loss a Find of a query with no term states complete and stale",
            case(steps(&[
                json!({"store": "unavailable"}),
                find_of(
                    " ? ! ",
                    5,
                    json!({"expect": {"count": 0, "sources": stale}}),
                ),
            ])),
            Refused(LOSS),
        ),
        // Rejects a loader that caps the sum over a Find's sources by the scan bound, and not each source: the two
        // answers hold one result of `memory` and one of the copy.
        (
            "C16: equal Finds under a scan bound of one that share a result on each of two sources",
            shared,
            Loads,
        ),
        // Rejects a loader that holds a prefix link to rule 5 whether or not a Find of it reads a row.
        (
            "C1: a prefix of a smaller limit across a caution, where neither Find reads a row",
            case(steps(&[
                find_of("", 5, json!({"name": "x", "expect": {}})),
                caution("kept", "outdated"),
                find_of("", 1, json!({"expect": {"prefix_of": "x"}})),
            ])),
            Loads,
        ),
        // Rejects a loader that takes a Find with no binding for one that reads every source it asks.
        (
            "C1: Finds on a gateway that holds no binding, joined across a caution",
            case(steps(&[
                on_unbound(json!({"name": "x", "expect": {}})),
                caution("kept", "outdated"),
                on_unbound(json!({"expect": {"equal_to": "x"}})),
            ])),
            Loads,
        ),
        // Rejects a loader that takes a count of 0, which names every memory found, for a count that names none.
        (
            "C1: under a scan bound, Finds that count 0 joined across a caution",
            bounded(
                case(steps(&[
                    none(json!({"name": "x", "expect": {"count": 0}})),
                    caution("kept", "outdated"),
                    none(json!({"expect": {"equal_to": "x"}})),
                ])),
                1,
            ),
            Loads,
        ),
        // Rejects a loader that takes a caution for a write of every answer to the key: `unavailable` carries no
        // label. A provider whose bound on corrections is 0 gives it to both Reads.
        (
            "Reads of a corrected memory that expect unavailable, joined across a caution that changes its word",
            case(steps(&[
                correct("kept", 3),
                caution("kept", "outdated"),
                read(latest.clone(), json!({"name": "x", "expect": {}})),
                caution("kept", "disputed"),
                read(
                    latest,
                    json!({"expect": {"equal_to": "x", "outcome": "unavailable"}}),
                ),
            ])),
            Loaded,
        ),
    ]
}

#[test]
fn each_row_has_the_verdict_of_the_rule_on_the_loader_and_on_the_reference_provider() {
    let rows: Vec<Row> = [
        pool_rows(),
        report_rows(),
        join_rows(),
        read_rows(),
        open_rows(),
        ranked_rows(),
        seat_rows(),
        remainder_rows(),
    ]
    .into_iter()
    .flatten()
    .collect();
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(name, case, verdict)| wrong(name, case, verdict))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} rows:\n{}",
        wrong.len(),
        rows.len(),
        wrong.join("\n")
    );
}

/// Rejects a run that takes a result at the revision a copy of `memory` holds whatever the answer reports.
#[test]
fn a_superseded_revision_of_memory_beside_a_report_of_current_fails_a_case_that_states_a_count() {
    // The Find states no `sources`, so the report alone tells the copy's revision from one the records hold. In the
    // second case a memory the copy holds at its latest revision ranks behind the superseded one. A run whose last
    // result alone decides the revision fails that case by the rule of one state, so the exact reason tells it apart.
    let count = |count: usize| find(5, json!({"expect": {"count": count}}));
    let one = steps(&[behind(), correct("kept", 3), count(1)]);
    let two = steps(&[put("other", 1), behind(), correct("kept", 3), count(2)]);
    let run = |steps: &[Value], miscalls_copy: bool| {
        let case: Case = serde_json::from_value(case(steps.to_vec())).unwrap();
        let mut provider = Reference::new();
        provider.miscalls_copy = miscalls_copy;
        let report = crate::suite::run(&mut provider, std::slice::from_ref(&case), "t");
        let Some((FindBody::Found { results, .. }, pairs)) = provider.answers.last() else {
            panic!("the case's Find is answered");
        };
        let latest = results.iter().map(|r| pairs[&r.key].1 == r.revision);
        (report.cases[0].result.clone(), latest.collect::<Vec<_>>())
    };
    for (steps, step, latest) in [(one, 5, vec![false]), (two, 6, vec![false, true])] {
        assert_eq!(run(&steps, false), (CaseResult::Pass, latest.clone()));
        let failed = CaseResult::Fail {
            step: Some(step),
            reason: "a result of memory names a revision its memory never held, or one it no longer holds in its records or in the copy of memory the Find may read".into(),
        };
        assert_eq!(run(&steps, true), (failed, latest));
    }
    // The fault stays silent where the copy's result is unchanged, though a later memory shares its lineage.
    let mut late = put("late", 1);
    late["put"]["lineage"] = "kept".into();
    let stale = json!([{"source": "memory", "outcome": "complete", "freshness": "stale"}]);
    let unchanged = steps(&[
        behind(),
        late,
        find(5, json!({"expect": {"count": 1, "sources": stale}})),
    ]);
    for miscalls_copy in [false, true] {
        assert_eq!(
            run(&unchanged, miscalls_copy),
            (CaseResult::Pass, vec![true])
        );
    }
}

/// Holds the reference provider to the release: with its fault and without, it passes each case file, since none puts
/// `memory` behind. Rejects a double that serves a source the case's Bind left out, or that takes two memories of one
/// lineage for one.
#[test]
fn each_release_file_passes_on_the_reference_provider_with_its_fault_and_without() {
    for miscalls_copy in [false, true] {
        let mut provider = Reference::new();
        provider.miscalls_copy = miscalls_copy;
        let report = crate::suite::run_dir(&mut provider, &crate::fixtures_dir(), "t").unwrap();
        let failed: Vec<_> = (report.cases.iter())
            .filter(|case| case.result != CaseResult::Pass)
            .collect();
        assert!(failed.is_empty(), "{miscalls_copy}: {failed:?}");
    }
}

/// Rejects a reference provider that still takes a gateway, closed and bound again, for one whose Bind left the copy's
/// source out.
#[test]
fn the_reference_provider_serves_the_copy_s_source_to_a_gateway_bound_to_it_behind_a_close() {
    let mut rebind = bind();
    rebind["bind"]["sources"] = json!(["memory", DERIVED_SOURCE]);
    let served = json!([{"source": DERIVED_SOURCE, "outcome": "complete", "freshness": "current"}]);
    let found = json!({"sources": [DERIVED_SOURCE], "expect": {"count": 1, "sources": served}});
    let close = json!({"close": {"gateway": "g"}});
    let case: Case = serde_json::from_value(case(steps(&[close, rebind, find(5, found)]))).unwrap();
    let report = crate::suite::run(&mut Reference::new(), std::slice::from_ref(&case), "t");
    assert_eq!(report.cases[0].result, CaseResult::Pass);
}

/// Rejects a scripted provider that finds the memory of a caution or a hide by its key alone.
#[test]
fn the_scripted_provider_refuses_a_caution_or_a_hide_at_a_pair_its_memory_no_longer_holds() {
    let mut provider = ScriptedProvider::new();
    provider.open(None).unwrap();
    let workspace = Statement::workspace("a");
    provider.seed(&workspace).unwrap();
    let memory = Memory {
        content: MemoryContent {
            category: "c".into(),
            summary: "s".into(),
            rationale: "r".into(),
        },
        writer: "w".into(),
        lineage: "l".into(),
        author: None,
        own: false,
    };
    let put = Statement::Put {
        workspace: "a".into(),
        memory,
    };
    let Stored { key, revision } = provider.seed(&put).unwrap().unwrap();
    let correct = Statement::Correct {
        key: key.clone(),
        revision,
        summary: "t".into(),
        rationale: "r".into(),
    };
    let latest = provider.seed(&correct).unwrap().unwrap().revision;
    let caution = |revision| Statement::Caution {
        key: key.clone(),
        revision,
        caution: crate::Caution::Outdated,
    };
    let hide = |revision| Statement::Hide {
        key: key.clone(),
        revision,
    };
    assert!(provider.seed(&caution(revision)).is_err());
    assert!(provider.seed(&hide(revision)).is_err());
    assert!(provider.seed(&caution(latest)).is_ok());
    assert!(provider.seed(&hide(latest)).is_ok());
}

/// Rule 5 holds a hide, a retirement and a correction of a memory both Finds exclude: each changes the records
/// ranked, and the contract promises equal order for equal records ranked alone, so a right provider may order `kept`
/// and `third`, which both match the query, another way behind it. The reference provider answers both Finds alike.
/// Rejects a loader that reads one of the three as it reads a caution, which changes no record ranked and loads.
#[test]
fn equal_finds_join_across_no_write_of_a_memory_they_exclude_but_a_caution() {
    let across = |write: Value| {
        case(steps(&[
            put("other", 0),
            put("third", 2),
            find(
                5,
                json!({"name": "x", "expect": {"includes": ["kept"], "excludes": ["other"]}}),
            ),
            write,
            find(5, json!({"expect": {"equal_to": "x"}})),
        ]))
    };
    for write in [hide("other"), retire("other"), correct("other", 0)] {
        let (loaded, run) = judged(&across(write.clone()));
        let refused = loaded.expect_err("a write that changes the records ranked");
        assert!(refused.contains(UNNAMED), "{write}: {refused}");
        assert_eq!(run, CaseResult::Pass, "{write}");
    }
    assert_eq!(
        judged(&across(caution("other", "disputed"))),
        (Ok(()), CaseResult::Pass)
    );
}

/// The `DirEntry` identifies the file in the directory that was listed, so `read_case` refuses a file of the same name
/// in the directory that replaced it.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[test]
fn an_entry_is_refused_once_its_directory_s_path_names_another_directory() {
    let base = std::env::temp_dir().join(format!("case-rebound-{}", std::process::id()));
    std::fs::create_dir(&base).expect("no other run holds this directory");
    for name in ["listed", "other"] {
        std::fs::create_dir(base.join(name)).unwrap();
        std::fs::write(base.join(name).join("a.json"), name).unwrap();
    }
    let dir = base.join("cases");
    std::os::unix::fs::symlink(base.join("listed"), &dir).unwrap();
    let entry = std::fs::read_dir(&dir).unwrap().next().unwrap().unwrap();
    assert_eq!(super::read_case(&entry), Ok(b"listed".to_vec()));
    std::fs::remove_file(&dir).unwrap();
    std::os::unix::fs::symlink(base.join("other"), &dir).unwrap();
    let refused = super::read_case(&entry).expect_err("a file of another directory");
    assert!(refused.contains("took the entry's place"), "{refused}");
    std::fs::remove_dir_all(&base).unwrap();
}

/// SplitMix64, so that one seed gives every case of the run.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

/// The two memories of a generated case.
const NAMES: [&str; 2] = ["x", "y"];

/// A step of a generated case, whose texts a variant gives.
#[derive(Clone, Copy, PartialEq)]
enum Event {
    Put(usize),
    Bind,
    Behind,
    Correct(usize),
    Caution(usize),
    Retire(usize),
    Hide(usize),
    /// The longer Find, of its limit.
    Longer(u32),
    /// The joined Find, of its limit: a prefix of the longer one, or equal to it.
    Joined(u32, bool),
}

/// The steps of one shape: two memories, a Bind, `memory` put behind in most cases, writes behind the copy, a longer
/// Find, steps between, and a prefix of it or a Find equal to it. No memory is put between the Finds.
fn generated(seeded: &mut Seeded) -> Vec<Event> {
    let mut events = vec![Event::Put(0)];
    let mut put = [true, seeded.chance(50)];
    if put[1] {
        events.push(Event::Put(1));
    }
    events.push(Event::Bind);
    let mut live = put;
    let (mut copied, ahead) = (false, seeded.below(4));
    let write = |seeded: &mut Seeded, live: &mut [bool; 2]| {
        let memory = seeded.below(2);
        live[memory].then(|| match seeded.below(4) {
            0 => Event::Correct(memory),
            1 => Event::Caution(memory),
            2 => {
                live[memory] = false;
                Event::Retire(memory)
            }
            _ => {
                live[memory] = false;
                Event::Hide(memory)
            }
        })
    };
    for _ in 0..ahead {
        if !copied && seeded.chance(80) {
            copied = true;
            events.push(Event::Behind);
        } else if !put[1] && seeded.chance(50) {
            (put[1], live[1]) = (true, true);
            events.push(Event::Put(1));
        } else {
            events.extend(write(seeded, &mut live));
        }
    }
    if !put[1] {
        events.push(Event::Put(1));
        live[1] = true;
    }
    let limit = 2 + seeded.below(2) as u32;
    events.push(Event::Longer(limit));
    for _ in 0..seeded.below(3) {
        match seeded.chance(20) {
            true => events.push(Event::Behind),
            false => events.extend(write(seeded, &mut live)),
        }
    }
    let prefix = seeded.chance(50);
    let joined = if prefix {
        1 + seeded.below(limit as usize - 1)
    } else {
        1 + seeded.below(3)
    };
    events.push(Event::Joined(joined as u32, prefix));
    events
}

/// The texts a generated case may take: how many terms of the query each memory's every text holds, so that one of
/// two found memories ranks first by its terms, or both rank by their recency alone, or one is found alone, or none is.
const TEXTS: [[usize; 2]; 6] = [[2, 1], [1, 2], [1, 1], [1, 0], [0, 1], [0, 0]];

/// The case of the events with the texts `TEXTS[texts]`. `expect` holds what the longer and the joined Find expect
/// beside their join; with none, the Finds expect nothing and are not joined.
fn rendered(events: &[Event], texts: usize, expect: Option<[&Value; 2]>) -> Value {
    let terms = |memory: usize| TEXTS[texts][memory];
    let empty = json!({});
    let [longer, joined] = expect.unwrap_or([&empty, &empty]);
    let step = |event: &Event| match *event {
        Event::Put(memory) => put(NAMES[memory], terms(memory)),
        Event::Bind => bind(),
        Event::Behind => behind(),
        Event::Correct(memory) => correct(NAMES[memory], terms(memory)),
        Event::Caution(memory) => caution(NAMES[memory], "outdated"),
        Event::Retire(memory) => retire(NAMES[memory]),
        Event::Hide(memory) => hide(NAMES[memory]),
        Event::Longer(limit) => find(limit, json!({"name": "l", "expect": longer})),
        Event::Joined(limit, prefix) => {
            let mut joined = joined.clone();
            if expect.is_some() {
                joined[if prefix { "prefix_of" } else { "equal_to" }] = "l".into();
            }
            find(limit, json!({ "expect": joined }))
        }
    };
    let workspace = json!({"workspace": {"name": "a"}});
    case(
        std::iter::once(workspace)
            .chain(events.iter().map(step))
            .collect(),
    )
}

/// What an answer of a generated case holds, by the memories' names.
struct Facts {
    count: usize,
    /// The memories found at their latest revision, in the answer's order, with their labels.
    found: Vec<(&'static str, Value)>,
    /// The memories put ahead of the Find whose keys the answer does not hold.
    absent: Vec<&'static str>,
    sources: Value,
}

fn facts((body, pairs): &(FindBody, Pairs)) -> Facts {
    let FindBody::Found { results, sources } = body else {
        panic!("a generated Find is answered");
    };
    let pairs: HashMap<&str, (&str, u64)> = (pairs.iter())
        .map(|(key, (lineage, latest))| (&lineage[..], (&key[..], *latest)))
        .collect();
    let at = |name: &str| {
        let (key, latest) = pairs[name];
        let found = |r: &FindResult| r.key == key && r.revision == latest;
        results
            .iter()
            .position(|r| r.source == MEMORY_SOURCE && found(r))
    };
    let put: Vec<&'static str> = NAMES
        .iter()
        .copied()
        .filter(|name| pairs.contains_key(*name))
        .collect();
    let mut found: Vec<(usize, &'static str)> = (put.iter())
        .filter_map(|name| Some((at(name)?, *name)))
        .collect();
    found.sort();
    let held = |name: &&str| results.iter().any(|r| r.key == pairs[*name].0);
    let label = |at: usize| {
        results[at]
            .label
            .map_or(json!("none"), |label| json!(label))
    };
    Facts {
        count: results.len(),
        found: (found.iter())
            .map(|&(at, name)| (name, label(at)))
            .collect(),
        absent: put.into_iter().filter(|name| !held(name)).collect(),
        sources: json!(sources),
    }
}

/// A random choice of what the answer holds, as a Find's expectation: some of its facts, each true of it.
fn stated(facts: &Facts, seeded: &mut Seeded) -> Value {
    let mut expect = json!({});
    if seeded.chance(40) {
        expect["count"] = facts.count.into();
    }
    let some = |seeded: &mut Seeded, names: &[&'static str]| {
        names
            .iter()
            .copied()
            .filter(|_| seeded.chance(40))
            .collect::<Vec<_>>()
    };
    let found: Vec<&'static str> = facts.found.iter().map(|(name, _)| *name).collect();
    for (member, names) in [
        ("includes", some(seeded, &found)),
        ("excludes", some(seeded, &facts.absent)),
    ] {
        if !names.is_empty() {
            expect[member] = json!(names);
        }
    }
    let labels: serde_json::Map<String, Value> = (facts.found.iter())
        .filter(|_| seeded.chance(30))
        .map(|(name, word)| ((*name).into(), word.clone()))
        .collect();
    if !labels.is_empty() {
        expect["labels"] = labels.into();
    }
    if found.len() == 2 && seeded.chance(40) {
        expect["before"] = json!([found]);
    }
    if seeded.chance(30) {
        expect["sources"] = facts.sources.clone();
    }
    expect
}

/// Whether an answer of these facts meets the expectation.
fn holds(expect: &Value, facts: &Facts) -> bool {
    let found: Vec<&str> = facts.found.iter().map(|(name, _)| *name).collect();
    let names = |member: &str| {
        expect[member]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
    };
    let ranked = expect["before"].as_array().into_iter().flatten();
    expect["count"]
        .as_u64()
        .is_none_or(|count| count as usize == facts.count)
        && names("includes").all(|name| found.contains(&name))
        && names("excludes").all(|name| facts.absent.contains(&name))
        && (expect["labels"].as_object().into_iter().flatten()).all(|(name, word)| {
            facts
                .found
                .iter()
                .any(|(held, label)| held == name && label == word)
        })
        && ranked.into_iter().all(|pair| *pair == json!(found))
        && (expect["sources"].is_null() || expect["sources"] == facts.sources)
}

/// The seed of the differential run, and its count of cases.
const SEED: u64 = 1463;
const CASES: usize = 2_000;

/// The facts of the longer and the joined Find's answers of the events, run unchecked with the texts
/// `TEXTS[texts]` and no expectation, and whether the joined answer is the first results and the reports of the
/// longer one, or equal to it. The reports are compared here by the rule of `prefix_of`, written out from the
/// contract's coverage rule apart from the run's own comparison: the same sources in order, each with the longer
/// Find's coverage, but that a scan stopped by its bound may vouch for the shorter cut, `complete`, where the longer
/// Find says `partial` with `scan_bound`; the freshness says how the source stands to the records, which a limit does
/// not move. No generated case holds a scan bound, so every report here is `complete` and the exception is held by
/// `a_prefix_may_vouch_for_its_cut_where_its_longer_find_reports_the_scan_bound` of the suite's tests.
fn answered(events: &[Event], texts: usize) -> ([Facts; 2], bool) {
    let case: Case = serde_json::from_value(rendered(events, texts, None)).unwrap();
    let mut reference = Reference::new();
    let report = run_unchecked(&mut reference, std::slice::from_ref(&case), "t");
    assert_eq!(
        report.cases[0].result,
        CaseResult::Pass,
        "a generated case runs"
    );
    // No message waits in a generated case, so the word of it tells a query with a term from one without.
    for (body, _) in &mut reference.answers {
        if let FindBody::Found { sources, .. } = body {
            sources.iter_mut().for_each(|report| report.waiting = None);
        }
    }
    let [longer, joined] = &reference.answers[..] else {
        panic!("a generated case makes two Finds");
    };
    let Some(&Event::Joined(limit, prefix)) = events.last() else {
        panic!("a generated case ends with its joined Find");
    };
    let met = match (&longer.0, &joined.0, prefix) {
        (
            FindBody::Found { results, sources },
            FindBody::Found {
                results: first,
                sources: reports,
            },
            true,
        ) => {
            let vouched = |cut: &Coverage, whole: &Coverage| match (cut, whole) {
                (
                    Coverage::Complete { freshness },
                    Coverage::Partial {
                        gap: Gap::ScanBound,
                        freshness: held,
                    },
                ) => freshness == held,
                _ => cut == whole,
            };
            *first == results[..results.len().min(limit as usize)]
                && reports.len() == sources.len()
                && (reports.iter().zip(sources)).all(|(cut, whole)| {
                    cut.source == whole.source && vouched(&cut.coverage, &whole.coverage)
                })
        }
        (longer, joined, _) => longer == joined,
    };
    ([facts(longer), facts(joined)], met)
}

/// Each generated case states, for each of its two Finds, facts its own answer holds with one choice of texts. Each
/// choice of [`TEXTS`] that meets those statements is one the case may take: a case the loader loads passes on the
/// reference provider with one of them, and one it refuses, but for a join it leaves open, fails with each. The case
/// passes with texts exactly where they meet its statements and the joined answer meets its join. For both the chosen
/// texts and one other choice, the test compares the run's verdict with `passes(&answers[texts])`.
#[test]
fn a_seeded_run_of_generated_cases_holds_the_loader_to_the_reference_provider() {
    let mut seeded = Seeded(SEED);
    let (mut loaded, mut refused, mut open, mut wrong) = (0, 0, 0, Vec::new());
    for _ in 0..CASES {
        let events = generated(&mut seeded);
        let answers: Vec<([Facts; 2], bool)> = (0..TEXTS.len())
            .map(|texts| answered(&events, texts))
            .collect();
        let chosen = seeded.below(TEXTS.len());
        let facts = &answers[chosen].0;
        let expect = [
            stated(&facts[0], &mut seeded),
            stated(&facts[1], &mut seeded),
        ];
        let passes = |(found, met): &([Facts; 2], bool)| {
            *met && (0..2).all(|find| holds(&expect[find], &found[find]))
        };
        // The reckoning holds to the run's own verdict with the chosen texts and with another choice of them.
        let other = seeded.below(TEXTS.len());
        for texts in [chosen, other] {
            let case = rendered(&events, texts, Some([&expect[0], &expect[1]]));
            let run = judged(&case).1 == CaseResult::Pass;
            assert_eq!(run, passes(&answers[texts]), "the reckoning of {case}");
        }
        let case = rendered(&events, chosen, Some([&expect[0], &expect[1]]));
        let verdict = judged(&case).0;
        // A join left open stands across a write of a memory between the two Finds.
        let longer = events
            .iter()
            .position(|event| matches!(event, Event::Longer(_)));
        let write = |event: &Event| {
            matches!(
                event,
                Event::Correct(_)
                    | Event::Caution(_)
                    | Event::Retire(_)
                    | Event::Hide(_)
                    | Event::Behind
            )
        };
        let held = match &verdict {
            Ok(()) => {
                loaded += 1;
                answers.iter().any(passes)
            }
            Err(reason) if reason.contains(UNNAMED) || reason.contains(RANKED) => {
                open += 1;
                events[longer.expect("a longer Find")..].iter().any(write)
            }
            Err(_) => {
                refused += 1;
                !answers.iter().any(passes)
            }
        };
        if !held {
            wrong.push(format!("{verdict:?}: {case}"));
        }
    }
    eprintln!("{CASES} cases of seed {SEED}: {loaded} loaded, {refused} refused, {open} left open");
    assert!(
        wrong.is_empty(),
        "{} cases:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // A loader that leaves every join open, or refuses every case, holds no case of the run to the reference.
    assert!(loaded * 100 >= CASES * 40 && refused * 100 >= CASES * 20 && open * 10 <= CASES);
}

#[test]
fn a_snapshot_holds_no_pair_of_a_reference_and_leaves_them_to_the_case() {
    let (key, revision) = ("doc-1".to_owned(), 7);
    let names = ["a", "p", "s"].map(str::to_owned);
    let mut live = Declared::default();
    live.referred.push((names, HostPair { key, revision }));
    assert!(live.snapshot().referred.is_empty());
    assert_eq!(live.referred.len(), 1);
}

/// What [`run_with_marks`](crate::run_with_marks) asks of a Bind differs from what [`run`](crate::run) asks by Find on the
/// cautioned source alone: over every case file of both versions the other needs are the same, in their order. Each file is
/// held a second time with the capability that it names taken out, so that no need stands behind the named one; a file that
/// puts a store behind is refused so, by both alike, and no other is. Rejects a function that drops the need of a Read, of a
/// `write`, of a word that a Bind expects under `unsupported` or of a Find that states `user_stated`, each of which a file
/// of version 2 holds.
#[test]
fn a_run_with_marks_asks_what_a_run_asks_of_every_source_but_the_cautioned_one() {
    let others = |needs: Vec<Needed>| -> Vec<Needed> {
        let marked = |needed: &Needed| {
            needed.source == CAUTIONED_SOURCE && needed.operation == Operation::Find
        };
        needs.into_iter().filter(|needed| !marked(needed)).collect()
    };
    for dir in [crate::fixtures_dir(), crate::fixtures_version_2_dir()] {
        for mut case in load_cases(&dir).expect("the case files load") {
            let (asked, with_marks) = (case.needs(), case.needs_without_marks());
            assert_eq!(with_marks.map(others), asked.map(others), "{}", case.name);
            case.capability = None;
            let (asked, with_marks) = (case.needs(), case.needs_without_marks());
            let behind = |step: &Step| matches!(step, Step::Store(StoreState::Behind { .. }));
            let name = &case.name;
            assert_eq!(asked.is_err(), case.steps.iter().any(behind), "{name}");
            assert_eq!(with_marks.map(others), asked.map(others), "{name}");
        }
    }
}
