//! Three ways of search side by side for an operator: what an exact, a lexical and a semantic search find for each
//! question, in the memory of one workspace as one person reads it and among the host's records that the question carries.
//! It is no operation of the contract and changes no answer of one: the lexical way is the contract's own Find.
//!
//! The two others read every row that such a Find can answer, and the daemon's embedding model compares them for the
//! semantic one. Neither reads the search index, which lacks each record that is kept for one person and can be behind the
//! store. An answer holds sources, keys and revisions, and no stored text.

use std::collections::HashMap;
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
use crate::route::model::{Model, NotRun};
use crate::{Binding, Gateway, GatewayConfig, MEMORY_SOURCE};

/// The host session of the run's Bind, and the request id of its every request.
const ACT: &str = "search_compare";

/// The most records that each way shows where the question gives no limit.
const LIMIT: u32 = 10;

/// The sources of a question, the last where it carries candidates.
const SOURCES: [&str; 3] = [MEMORY_SOURCE, HOST_REFERENCES_SOURCE, HOST_RECORDS_SOURCE];

const WAYS: [&str; 3] = ["exact", "lexical", "semantic"];

/// The most texts of one source that the model compares with a question, those of the newest records: about three minutes
/// of its work where a text takes 50 ms. It is a count, so that two runs over one store give the same line.
const MOST_TEXTS: usize = 4_096;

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
            let mut run = Run {
                gateway: &gateway,
                binding,
                model: None,
                vectors: HashMap::new(),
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

/// What a run keeps from one question to the next: the vector of each text that the model read, and no row.
struct Run<'a> {
    gateway: &'a Gateway,
    binding: &'a Binding,
    /// `None` until the first question that is whole, since the daemon holds the model from then on.
    model: Option<Result<Model, NotRun>>,
    vectors: HashMap<String, Vec<f32>>,
}

/// The records that a way can show, as candidates in the order of [`SOURCES`]: the memories, the newest first and each under
/// the id of its row in the place of its key, the references and the candidates.
struct Stored {
    records: [Vec<Candidate>; 3],
    /// The store holds back the fields of a reference.
    is_withheld: bool,
}

/// A record by its source's place and its own, with its similarity where the model compared it.
type Pick = (usize, usize, Option<f32>);

/// The records that a way shows, in its order, each beside its similarity, and a report for each source.
type Ran = (Vec<(Value, Option<f32>)>, Vec<Value>);

impl Run<'_> {
    async fn answer(&mut self, asked: Question) -> Result<Value, &'static str> {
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
        // The model can take minutes over texts that are new to it, and the answer is to be of the store behind them.
        let mut stored = self.stored(&find).await?;
        if self.learn(&find.query, &stored).await {
            stored = self.stored(&find).await?;
            self.learn(&find.query, &stored).await;
        }
        let exact = self.exact(&find.query, &stored).await?;
        let exact = self.shown(&find, &stored, exact, usize::MAX).await?;
        let semantic = match self.near(&find.query, &stored) {
            Ok(near) => Ok(self.shown(&find, &stored, near, MOST_TEXTS).await?),
            Err(not_run) => Err(not_run),
        };
        let found = self.gateway.find(&find, self.gateway.received()).await;
        let FindBody::Found { results, sources } = found.body else {
            return Err(UNREAD);
        };
        let results = (results.iter()).map(|it| (shown(&it.source, &it.key, it.revision), None));
        let reports = (sources.iter()).map(|it| serde_json::to_value(it).unwrap_or_default());
        let lexical = (results.collect(), reports.collect());
        let mut ran = [Ok(exact), Ok(lexical), semantic];
        // A report speaks of the candidates alone: nothing here knows what else the host's system holds, or holds still.
        for report in ran.iter_mut().flatten().flat_map(|(_, reports)| reports) {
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
                    by_key.push((of, at, None));
                } else if record.fields.iter().any(|text| text.contains(query)) {
                    by_text.push((of, at, None));
                }
            }
        }
        by_key.append(&mut by_text);
        Ok(by_key)
    }

    /// The first of `picked` within the limit, each under its key, and the reports of a way that compares `most` texts of a
    /// source with the query.
    async fn shown(
        &self,
        find: &FindRequest,
        stored: &Stored,
        mut picked: Vec<Pick>,
        most: usize,
    ) -> Result<Ran, &'static str> {
        picked.truncate(find.limit as usize);
        let rows = picked.iter().filter(|(of, ..)| *of == 0);
        let rows: Vec<&str> = rows
            .map(|(_, at, _)| &*stored.records[0][*at].key)
            .collect();
        let mut chains = Vec::new().into_iter();
        if !rows.is_empty() {
            chains = self.chains(&rows).await?.into_iter();
        }
        let mut found = Vec::new();
        for &(of, at, near) in &picked {
            let record = &stored.records[of][at];
            let key = match of {
                0 => match chains.next() {
                    Some(Chain::Resolved { first_id, .. }) => first_id,
                    _ => continue,
                },
                _ => record.key.clone(),
            };
            found.push((shown(&record.source, &key, record.revision), near));
        }
        let is_short = found.len() < picked.len();
        let report = |(of, source): (usize, &String)| {
            let freshness = if of == 1 { "stale" } else { "current" };
            let mut report =
                json!({"source": source, "outcome": "complete", "freshness": freshness});
            let texts = texts(&stored.records[of]).count();
            if texts > most {
                report["gap"] = json!("scan_bound");
                (report["texts_compared"], report["texts"]) = (json!(most), json!(texts));
            } else if of == 0 && is_short || of == 1 && stored.is_withheld {
                report["gap"] = json!("read_interrupted");
            }
            if !report["gap"].is_null() {
                report["outcome"] = json!("partial");
            }
            report
        };
        let reports = find.sources.iter().enumerate().map(report).collect();
        Ok((found, reports))
    }

    /// Has the model read `query` and the texts that it compares with it, where it has not yet, and says whether a text of
    /// `stored` was among them. A model that fails is asked no more.
    async fn learn(&mut self, query: &str, stored: &Stored) -> bool {
        if self.model.is_none() {
            self.model = Some(Model::beside(&self.binding.memory.route).await);
        }
        let compared = stored
            .records
            .iter()
            .flat_map(|of| texts(of).take(MOST_TEXTS));
        let mut has_read = false;
        for text in std::iter::once(query).chain(compared.map(|(_, text)| text)) {
            if let Some(Ok(model)) = &self.model
                && !self.vectors.contains_key(text)
            {
                has_read |= text != query;
                match model.embed(text).await {
                    Ok(vector) => drop(self.vectors.insert(text.to_owned(), vector)),
                    Err(failed) => self.model = Some(Err(failed)),
                }
            }
        }
        has_read
    }

    /// Each record that the model compared, the nearest to `query` first: by the nearer of its texts, with the inner product
    /// of the two vectors, and of equally near ones in the order of `stored`.
    fn near(&self, query: &str, stored: &Stored) -> Result<Vec<Pick>, NotRun> {
        if let Some(Err(not_run)) = self.model {
            return Err(not_run);
        }
        let asked = &self.vectors[query];
        let mut near: Vec<Pick> = Vec::new();
        for (of, records) in stored.records.iter().enumerate() {
            for (at, text) in texts(records).take(MOST_TEXTS) {
                let product = asked
                    .iter()
                    .zip(&self.vectors[text])
                    .map(|(a, b)| a * b)
                    .sum();
                match near.last_mut() {
                    Some((of_last, last, best)) if (*of_last, *last) == (of, at) => {
                        *best = best.map(|best| best.max(product));
                    }
                    _ => near.push((of, at, Some(product))),
                }
            }
        }
        near.sort_by(|(.., a), (.., b)| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        Ok(near)
    }
}

/// The texts of `records` that are not blank, each beside its record's place.
fn texts(records: &[Candidate]) -> impl Iterator<Item = (usize, &str)> {
    let of_each = (records.iter().enumerate())
        .flat_map(|(at, record)| record.fields.iter().map(move |text| (at, &**text)));
    of_each.filter(|(_, text)| !text.trim().is_empty())
}

fn shown(source: &str, key: &str, revision: u64) -> Value {
    json!({"source": source, "key": key, "revision": revision})
}

/// The answer's line: one list of the records that the ways show, each with its place in each way that shows it, counted
/// from 1, by the best of its places and of equal ones by the order of [`WAYS`]; and what each way says of itself.
fn side_by_side(query: &str, ran: [Result<Ran, NotRun>; 3]) -> Value {
    let mut results: Vec<(&Value, Value)> = Vec::new();
    let found = ran
        .each_ref()
        .map(|ran| ran.as_ref().map_or(&[][..], |(found, _)| found));
    for place in 0..found.iter().map(|found| found.len()).max().unwrap_or(0) {
        for (way, found) in WAYS.iter().zip(found) {
            let Some((record, near)) = found.get(place) else {
                continue;
            };
            let at = results.iter().position(|(it, _)| *it == record);
            let at = at.unwrap_or_else(|| {
                results.push((record, record.clone()));
                results.len() - 1
            });
            let result = &mut results[at].1;
            result[way] = json!(place + 1);
            if let Some(near) = near {
                result["similarity"] = json!(near);
            }
        }
    }
    for (_, result) in &mut results {
        let ways = WAYS.iter().zip(&ran);
        let lacks = ways.filter(|(way, ran)| ran.is_ok() && result[**way].is_null());
        result["not_in"] = lacks.map(|(way, _)| *way).collect();
    }
    let results: Vec<Value> = results.into_iter().map(|(_, result)| result).collect();
    let mut line = json!({"query": query, "results": results});
    for (way, ran) in WAYS.iter().zip(ran) {
        line["ways"][way] = match ran {
            Ok((_, reports)) => json!({"sources": reports}),
            Err((not_run, reason)) => json!({"not_run": not_run, "reason": reason}),
        };
    }
    line
}
