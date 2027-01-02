//! Two ways of search side by side for an operator: what an exact and a lexical search find for each question, in one
//! workspace's memory as one person reads it and among the host's records that the question carries. It is no operation of
//! the contract and changes no answer of one: the lexical way is the contract's own Find. The exact way reads every row
//! that such a Find can answer, and not the search index, which lacks each record that is kept for one person and can be
//! behind the store. An answer holds sources, keys and revisions, and no stored text.

use std::io;

use portable_contract::{
    BindBody, BindRequest, CONTRACT_VERSION_2, Candidate, DEADLINE_MS, FindBody, FindRequest,
    HOST_RECORDS_SOURCE, HOST_REFERENCES_SOURCE, Operation, Request,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::delete::not_opened;
use crate::find::{Budget, Chain, REFERENCES_DOMAIN, Row, Source, every_row, lookup, named};
use crate::identity::{decodes, new_handle};
use crate::route::Route;
use crate::{Binding, Gateway, GatewayConfig, MEMORY_SOURCE};

/// The host session of the run's Bind, and the request id of its every request.
const ACT: &str = "search_compare";

/// The most records that each way shows where the question gives no limit.
const LIMIT: u32 = 10;

/// The sources of a question, the last where it carries candidates.
const SOURCES: [&str; 3] = [MEMORY_SOURCE, HOST_REFERENCES_SOURCE, HOST_RECORDS_SOURCE];

const WAYS: [&str; 2] = ["exact", "lexical"];

/// The time that one read of the store may take.
const READ_MS: u32 = 30_000;

const UNREAD: &str = "the daemon gave no whole answer of what it stores";

/// One run over one workspace. It has no `Debug`, since no log line may hold its values.
pub struct SearchCompare {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// A directory of an existing project, which alone then names the project, as in a Bind.
    pub directory: Option<String>,
    /// The person whose search it is. With none, each way finds what the whole workspace reads.
    pub principal: Option<String>,
}

/// One line of the input: the members of a Find that are the asker's, and when the host read the candidates.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Question {
    query: String,
    limit: Option<u32>,
    candidates: Option<Vec<Candidate>>,
    fetched_at_ms: Option<u64>,
}

impl SearchCompare {
    /// Answers each of `questions`, a JSON object each, and hands `tell` the answer. The error is the operator's line, which
    /// holds no value of the run's. The connection is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn run(
        &self,
        config: &GatewayConfig,
        questions: impl Iterator<Item = io::Result<String>>,
        mut tell: impl FnMut(&Value) -> io::Result<()>,
    ) -> Result<(), String> {
        let bind = BindRequest {
            request_id: ACT.to_owned(),
            versions: vec![CONTRACT_VERSION_2],
            workspace: self.workspace.clone(),
            // Without a person the name is a random one, which no record is kept for.
            principal: self.principal.clone().unwrap_or_else(new_handle),
            host_session: ACT.to_owned(),
            sources: SOURCES.map(str::to_owned).to_vec(),
            operations: vec!["find".to_owned()],
            directory: self.directory.clone(),
            existing_project: self.directory.is_some(),
        };
        let mut gateway = Gateway::new(config.clone());
        let mut cause = None;
        let bound = gateway.bind_with_cause(&bind, &mut cause).await;
        if let BindBody::Refused { refusal, .. } = bound.body {
            return Err(format!("refused with {}", not_opened(&(refusal, cause))));
        }
        let answered = async {
            let binding = gateway.binding.as_ref().ok_or(UNREAD)?;
            let run = Run {
                gateway: &gateway,
                binding,
            };
            for (place, line) in questions.enumerate() {
                let failed = |why: &str| format!("question {}: {why}", place + 1);
                let line = line.map_err(|_| failed("the input was not read"))?;
                let question = serde_json::from_str(&line)
                    .map_err(|_| failed("it is no JSON object of a question's members"))?;
                let answer = run.answer(question).await.map_err(failed)?;
                tell(&answer).map_err(|_| failed("its answer was not printed"))?;
            }
            Ok(())
        };
        let answered = answered.await;
        gateway.close().await;
        answered
    }
}

struct Run<'a> {
    gateway: &'a Gateway,
    binding: &'a Binding,
}

/// The records that a way can show, as candidates in the order of [`SOURCES`]: the memories, the newest first and each under
/// the id of its row in the place of its key, the references and the candidates.
struct Stored {
    records: [Vec<Candidate>; 3],
    /// The store holds back the fields of a reference.
    is_withheld: bool,
}

/// A record by its source's place and its own.
type Pick = (usize, usize);

/// The records that a way shows, in its order, and a report for each source.
type Ran = (Vec<Value>, Vec<Value>);

impl Run<'_> {
    async fn answer(&self, asked: Question) -> Result<Value, &'static str> {
        let sources = &SOURCES[..2 + usize::from(asked.candidates.is_some())];
        let find = FindRequest {
            request_id: ACT.to_owned(),
            handle: self.binding.handle.clone(),
            query: asked.query,
            sources: sources.iter().map(|&source| source.to_owned()).collect(),
            limit: asked.limit.unwrap_or(LIMIT),
            deadline_ms: DEADLINE_MS.1,
            candidates: asked.candidates,
        };
        let is_host = |candidate: &Candidate| candidate.source == HOST_RECORDS_SOURCE;
        if find.query.trim().is_empty()
            || !find.candidates.iter().flatten().all(is_host)
            || decodes(&Request::Find(find.clone())).is_err()
        {
            return Err("its query, its limit or a candidate is out of a Find's bounds");
        }
        let stored = self.stored(&find).await?;
        let exact = self.exact(&find.query, &stored).await?;
        let exact = self.shown(&find, &stored, exact).await?;
        let found = self.gateway.find(&find, self.gateway.received()).await;
        let FindBody::Found { results, sources } = found.body else {
            return Err(UNREAD);
        };
        let results = (results.iter()).map(|it| shown(&it.source, &it.key, it.revision));
        let reports = (sources.iter()).map(|it| serde_json::to_value(it).unwrap_or_default());
        let lexical = (results.collect(), reports.collect());
        let mut ran = [exact, lexical];
        // A report speaks of the candidates alone: nothing here knows what else the host's system holds, or holds still.
        for report in ran.iter_mut().flat_map(|(_, reports)| reports) {
            if report["source"] == HOST_RECORDS_SOURCE && report["outcome"] != "unavailable" {
                if report["outcome"] == "complete" {
                    report["outcome"] = json!("partial");
                    report["gap"] = json!("beyond_candidates");
                }
                report["freshness"] = json!("unknown");
                report["fetched_at_ms"] = json!(asked.fetched_at_ms);
            }
        }
        Ok(side_by_side(&find.query, ran))
    }

    /// The source whose route reads every row, those of the references among them, and the time for one read.
    fn memory(&self) -> Result<(Source<'_, Route>, Budget<'_>), &'static str> {
        let Gateway { clock, met, .. } = self.gateway;
        let source = self.binding.source(MEMORY_SOURCE, Operation::Find);
        let budget = Budget::starting(clock(), READ_MS, clock, met);
        source.zip(budget).ok_or(UNREAD)
    }

    async fn stored(&self, find: &FindRequest) -> Result<Stored, &'static str> {
        let now = self.gateway.received().unix_ms;
        let (source, budget) = self.memory()?;
        let rows = every_row(&self.gateway.daemon, &source, &budget).await;
        let rows = rows.ok().flatten().ok_or(UNREAD)?.into_iter();
        let (references, rows): (Vec<Row>, Vec<Row>) =
            rows.partition(|row| row.object.domain_id == REFERENCES_DOMAIN);
        let is_withheld = references.iter().any(Row::is_withheld);
        let references = references.into_iter().filter_map(Row::reference);
        let records = [
            rows.into_iter().filter_map(|row| row.memory(now)).collect(),
            references.map(|(_, reference)| reference).collect(),
            find.candidates.clone().unwrap_or_default(),
        ];
        Ok(Stored {
            records,
            is_withheld,
        })
    }

    async fn chains(&self, ids: &[&str]) -> Result<Vec<Chain>, &'static str> {
        let (source, budget) = self.memory()?;
        let chains = lookup(&self.gateway.daemon, &source, &budget, ids).await;
        chains.ok().flatten().ok_or(UNREAD)
    }

    /// The record that `query` names by its key, and behind it those of which one text holds `query` as it is written, byte
    /// for byte; each in the order of `stored`.
    async fn exact(&self, query: &str, stored: &Stored) -> Result<Vec<Pick>, &'static str> {
        let mut row = None;
        if named(query)
            && let Some(Chain::Resolved { head_id, .. }) = self.chains(&[query]).await?.pop()
        {
            row = Some(head_id);
        }
        let (mut by_key, mut by_text) = (Vec::new(), Vec::new());
        for (of, records) in stored.records.iter().enumerate() {
            let key = if of == 0 { row.as_deref() } else { Some(query) };
            for (at, record) in records.iter().enumerate() {
                if key == Some(&*record.key) {
                    by_key.push((of, at));
                } else if record.fields.iter().any(|text| text.contains(query)) {
                    by_text.push((of, at));
                }
            }
        }
        by_key.append(&mut by_text);
        Ok(by_key)
    }

    /// The first of `picked` within the limit, each under its key, and the reports of a way that read `stored` whole.
    async fn shown(
        &self,
        find: &FindRequest,
        stored: &Stored,
        mut picked: Vec<Pick>,
    ) -> Result<Ran, &'static str> {
        picked.truncate(find.limit as usize);
        let rows = picked.iter().filter(|(of, _)| *of == 0);
        let rows: Vec<&str> = rows.map(|(_, at)| &*stored.records[0][*at].key).collect();
        let mut chains = Vec::new().into_iter();
        if !rows.is_empty() {
            chains = self.chains(&rows).await?.into_iter();
        }
        let mut found = Vec::new();
        for &(of, at) in &picked {
            let record = &stored.records[of][at];
            let key = match of {
                0 => match chains.next() {
                    Some(Chain::Resolved { first_id, .. }) => first_id,
                    _ => continue,
                },
                _ => record.key.clone(),
            };
            found.push(shown(&record.source, &key, record.revision));
        }
        let is_short = found.len() < picked.len();
        let report = |(of, source): (usize, &String)| {
            let freshness = if of == 1 { "stale" } else { "current" };
            let mut report =
                json!({"source": source, "outcome": "complete", "freshness": freshness});
            if of == 0 && is_short || of == 1 && stored.is_withheld {
                report["outcome"] = json!("partial");
                report["gap"] = json!("read_interrupted");
            }
            report
        };
        let reports = find.sources.iter().enumerate().map(report).collect();
        Ok((found, reports))
    }
}

fn shown(source: &str, key: &str, revision: u64) -> Value {
    json!({"source": source, "key": key, "revision": revision})
}

/// The answer's line: one list of the records that the ways show, each with its place in each way that shows it, counted
/// from 1, by the best of its places and of equal ones by the order of [`WAYS`]; and what each way says of itself.
fn side_by_side(query: &str, ran: [Ran; 2]) -> Value {
    let mut results: Vec<(&Value, Value)> = Vec::new();
    for place in 0..ran[0].0.len().max(ran[1].0.len()) {
        for (way, (found, _)) in WAYS.iter().zip(&ran) {
            let Some(record) = found.get(place) else {
                continue;
            };
            let at = results.iter().position(|(it, _)| *it == record);
            let at = at.unwrap_or_else(|| {
                results.push((record, record.clone()));
                results.len() - 1
            });
            results[at].1[way] = json!(place + 1);
        }
    }
    for (_, result) in &mut results {
        let lacks = WAYS.iter().filter(|way| result[**way].is_null());
        result["not_in"] = lacks.copied().collect();
    }
    let results: Vec<Value> = results.into_iter().map(|(_, result)| result).collect();
    let mut line = json!({"query": query, "results": results});
    for (way, (_, reports)) in WAYS.iter().zip(ran) {
        line["ways"][way] = json!({"sources": reports});
    }
    line
}
