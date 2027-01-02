//! Two ways of search side by side for an operator: what an exact and a lexical search find for each question, in one
//! workspace's memory as one person reads it and among the host's records that the question carries. It is no operation of
//! the contract and changes no answer of one: the lexical way is the contract's own Find. The exact way reads every row
//! that such a Find can answer, and not the search index, which lacks each record that is kept for one person and can be
//! behind the store. An answer holds sources, keys and revisions, and no stored text.

use std::io::{self, BufRead};

use portable_contract::{
    BindBody, BindRequest, CONTRACT_VERSION_2, Candidate, DEADLINE_MS, FindBody, FindRequest,
    HOST_RECORDS_SOURCE, HOST_REFERENCES_SOURCE, Operation, Request,
};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::delete::{names_another, not_opened, operator_bind, refused_another};
use crate::find::{Budget, Chain, REFERENCES_DOMAIN, Row, Source, every_row, lookup, named};
use crate::identity::{decodes, new_handle};
use crate::route::Route;
use crate::seed::present;
use crate::serve::{Line, next_line};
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

/// How often a question is worked on where what the store serves changes meanwhile.
const ROUNDS: usize = 3;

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
    #[serde(default, deserialize_with = "present")]
    limit: Option<u32>,
    #[serde(default, deserialize_with = "present")]
    candidates: Option<Vec<Candidate>>,
    #[serde(default, deserialize_with = "present")]
    fetched_at_ms: Option<u64>,
}

impl Question {
    /// `None` also where `line` or a candidate in it is an array, which the derived decoder takes for an object.
    fn of(line: &[u8]) -> Option<Self> {
        let shape: Value = serde_json::from_slice(line).ok()?;
        let mut candidates = shape["candidates"].as_array().into_iter().flatten();
        let is_named = shape.is_object() && candidates.all(Value::is_object);
        serde_json::from_slice(line).ok().filter(|_| is_named)
    }
}

impl SearchCompare {
    /// Answers each line of `input`, a JSON object each, and hands `tell` the answer. The error is the operator's line, which
    /// holds no value of the run's. The connection is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn run(
        &self,
        config: &GatewayConfig,
        mut input: impl BufRead,
        mut tell: impl FnMut(&Value) -> io::Result<()>,
    ) -> Result<(), String> {
        let bind = BindRequest {
            versions: vec![CONTRACT_VERSION_2],
            // Without a person the name is a random one, which no record is kept for.
            principal: self.principal.clone().unwrap_or_else(new_handle),
            sources: SOURCES.map(str::to_owned).to_vec(),
            operations: vec!["find".to_owned()],
            ..operator_bind(ACT, &self.workspace, self.directory.as_deref())
        };
        let mut gateway = Gateway::new(config.clone());
        let mut cause = None;
        let bound = gateway.bind_with_cause(&bind, &mut cause).await;
        if let BindBody::Refused { refusal, .. } = bound.body {
            return Err(format!("refused with {}", not_opened(&(refusal, cause))));
        }
        let answered = async {
            let binding = gateway.binding.as_ref().ok_or(UNREAD)?;
            if self.directory.is_some() && names_another(&self.workspace, &binding.project_root) {
                return Err(refused_another("search", &binding.project_root));
            }
            let run = Run {
                gateway: &gateway,
                binding,
            };
            let mut line = Vec::new();
            for place in 1.. {
                let failed = |why: &str| format!("question {place}: {why}");
                let read = next_line(&mut input, &mut line);
                match read.map_err(|_| failed("the input was not read"))? {
                    None => break,
                    Some(Line::Over) => return Err(failed("its line has 16 MiB or more")),
                    Some(Line::Within) => {}
                }
                let question = Question::of(&line)
                    .ok_or_else(|| failed("it is no JSON object of a question's members"))?;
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

/// What the store serves the person at one state, and the question's candidates, each in the order of [`SOURCES`]: the
/// memories, the newest first and each under the id of its row in the place of its key, the references and the candidates.
#[derive(Default, PartialEq)]
struct Stored {
    records: [Vec<Candidate>; 3],
    /// A row of the source is left out, since no answer can carry its names or the store holds back its fields.
    lacks: [bool; 3],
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
        if find.query.trim().is_empty() {
            return Err("its query is blank");
        }
        let is_host = |candidate: &Candidate| candidate.source == HOST_RECORDS_SOURCE;
        if !find.candidates.iter().flatten().all(is_host)
            || decodes(&Request::Find(find.clone())).is_err()
        {
            return Err("its query, its limit or a candidate is out of a Find's bounds");
        }
        let mut stored = self.stored(&find).await?;
        let mut round = 1;
        // The ways read one after another. Where the store serves the same behind the last as ahead of the first, each
        // record stood for all of them, at one revision.
        let (mut ran, stood) = loop {
            let exact = self.exact(&find, &stored).await?;
            let ran = [exact, self.lexical(&find).await?];
            let behind = self.stored(&find).await?;
            let stood = behind == stored;
            if stood || round == ROUNDS {
                break (ran, stood);
            }
            (stored, round) = (behind, round + 1);
        };
        for (way, (_, reports)) in WAYS.iter().zip(&mut ran) {
            for report in reports {
                let is_whole = report["outcome"] == "complete";
                if report["source"] != HOST_RECORDS_SOURCE {
                    if !stood && is_whole && *way != "lexical" {
                        report["outcome"] = json!("partial");
                        report["gap"] = json!("read_interrupted");
                    }
                    // A Find without a term calls the references current and reads none.
                    if report["source"] == HOST_REFERENCES_SOURCE && !report["freshness"].is_null()
                    {
                        report["freshness"] = json!("stale");
                    }
                } else if report["outcome"] != "unavailable" {
                    // A report speaks of the candidates alone: nothing here knows what else the host's system holds, or
                    // holds still.
                    if is_whole {
                        report["outcome"] = json!("partial");
                        report["gap"] = json!("beyond_candidates");
                    }
                    report["freshness"] = json!("unknown");
                    report["fetched_at_ms"] = json!(asked.fetched_at_ms);
                }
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
        let mut stored = Stored::default();
        let [memories, references, candidates] = &mut stored.records;
        let take = |row: Row| {
            if row.object.domain_id == REFERENCES_DOMAIN {
                stored.lacks[1] |= row.is_withheld();
                references.extend(row.reference().map(|(_, reference)| reference));
            } else {
                let is_carried = row.is_carried();
                let memory = row.memory(now);
                stored.lacks[0] |= memory.is_some() && !is_carried;
                memories.extend(memory.filter(|_| is_carried));
            }
        };
        let read = every_row(&self.gateway.daemon, &source, &budget, take).await;
        read.ok().flatten().ok_or(UNREAD)?;
        candidates.extend(find.candidates.iter().flatten().cloned());
        Ok(stored)
    }

    async fn chains(&self, ids: &[&str]) -> Result<Vec<Chain>, &'static str> {
        let (source, budget) = self.memory()?;
        let chains = lookup(&self.gateway.daemon, &source, &budget, ids, false).await;
        chains.ok().flatten().ok_or(UNREAD)
    }

    async fn lexical(&self, find: &FindRequest) -> Result<Ran, &'static str> {
        let found = self.gateway.find(find, self.gateway.received()).await;
        let FindBody::Found { results, sources } = found.body else {
            return Err(UNREAD);
        };
        let results = (results.iter()).map(|it| record(&it.source, &it.key, it.revision));
        let reports = (sources.iter()).map(|it| serde_json::to_value(it).unwrap_or_default());
        Ok((results.collect(), reports.collect()))
    }

    /// The record whose key the query is, and behind it those of which one text holds the query as it is written, byte for
    /// byte; each in the order of `stored`.
    async fn exact(&self, find: &FindRequest, stored: &Stored) -> Result<Ran, &'static str> {
        let query = &*find.query;
        let chain = if named(query) {
            self.chains(&[query]).await?.pop()
        } else {
            None
        };
        // The id of a correction leads to the memory as well, and is not its key.
        let row = match &chain {
            Some(Chain::Resolved {
                head_id,
                head_first_id,
                ..
            }) if head_first_id == query => Some(&**head_id),
            _ => None,
        };
        let (mut picked, mut by_text) = (Vec::new(), Vec::new());
        for (of, records) in stored.records.iter().enumerate() {
            let key = if SOURCES[of] == MEMORY_SOURCE {
                row
            } else {
                Some(query)
            };
            for (at, record) in records.iter().enumerate() {
                if key == Some(&*record.key) {
                    picked.push((of, at));
                } else if record.fields.iter().any(|text| text.contains(query)) {
                    by_text.push((of, at));
                }
            }
        }
        picked.append(&mut by_text);
        let is_open = matches!(chain, Some(Chain::Unresolved | Chain::Unknown));
        self.shown(find, stored, picked, is_open).await
    }

    /// The first of `picked` within the limit, each under its key, and the reports of a way that read `stored` whole.
    /// `is_open` says that the way left a memory undecided.
    async fn shown(
        &self,
        find: &FindRequest,
        stored: &Stored,
        mut picked: Vec<Pick>,
        is_open: bool,
    ) -> Result<Ran, &'static str> {
        picked.truncate(find.limit as usize);
        let is_memory = |of: usize| SOURCES[of] == MEMORY_SOURCE;
        let rows = picked.iter().filter(|(of, _)| is_memory(*of));
        let rows: Vec<&str> = rows
            .map(|(of, at)| &*stored.records[*of][*at].key)
            .collect();
        let mut chains = Vec::new().into_iter();
        if !rows.is_empty() {
            chains = self.chains(&rows).await?.into_iter();
        }
        let mut found = Vec::new();
        for &(of, at) in &picked {
            let it = &stored.records[of][at];
            let key = match is_memory(of).then(|| chains.next()) {
                None => it.key.clone(),
                Some(Some(Chain::Resolved { first_id, .. })) if named(&first_id) => first_id,
                Some(_) => continue,
            };
            found.push(record(&it.source, &key, it.revision));
        }
        let is_short = is_open || found.len() < picked.len();
        let report = |(of, source): (usize, &String)| {
            if stored.lacks[of] || is_memory(of) && is_short {
                json!({"source": source, "outcome": "partial", "gap": "read_interrupted", "freshness": "current"})
            } else {
                json!({"source": source, "outcome": "complete", "freshness": "current"})
            }
        };
        let reports = find.sources.iter().enumerate().map(report).collect();
        Ok((found, reports))
    }
}

fn record(source: &str, key: &str, revision: u64) -> Value {
    json!({"source": source, "key": key, "revision": revision})
}

/// The answer's line: one list of the records that the ways show, each with its place in each way that shows it, counted
/// from 1, by the best of its places and of equal ones by the order of [`WAYS`]; and what each way says of itself. A way
/// whose report says that it did not search the record's source is not said to lack the record.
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
        let searched = |reports: &[Value]| {
            let of = reports.iter().find(|it| it["source"] == result["source"]);
            of.is_some_and(|it| it["outcome"] == "complete" || it["outcome"] == "partial")
        };
        let ways = WAYS.iter().zip(&ran);
        let lacks = ways.filter(|(way, (_, reports))| result[**way].is_null() && searched(reports));
        result["not_in"] = lacks.map(|(way, _)| *way).collect();
    }
    let results: Vec<Value> = results.into_iter().map(|(_, result)| result).collect();
    let mut line = json!({"query": query, "results": results});
    for (way, (_, reports)) in WAYS.iter().zip(ran) {
        line["ways"][way] = json!({"sources": reports});
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Find came to the candidates and not to the memory. By hand: both ways lack what the other alone shows, but only the
    /// candidate is a record that Find looked for and did not show.
    ///
    /// Fails on a build that reads a way's silence on a source as a miss.
    #[test]
    fn a_way_that_did_not_reach_a_source_is_not_said_to_lack_its_record() {
        let report = |source: &str, outcome: &str| json!({"source": source, "outcome": outcome});
        let of = |memory: &str| {
            let host = report(HOST_RECORDS_SOURCE, "partial");
            vec![report(MEMORY_SOURCE, memory), host]
        };
        let [memory, host] = [MEMORY_SOURCE, HOST_RECORDS_SOURCE].map(|it| record(it, "k", 1));
        let exact = (vec![memory, host], of("complete"));
        let line = side_by_side("q", [exact, (Vec::new(), of("unavailable"))]);
        let lacks = [0, 1].map(|at| line["results"][at]["not_in"].clone());
        assert_eq!(lacks, [json!([]), json!(["lexical"])]);
    }
}
