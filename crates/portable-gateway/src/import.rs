//! The import of an exported workspace's memory for an operator: each line of the file that the module `memory_file`
//! states, and each retirement behind one, that the operator's words carry and that the workspace or the existing project
//! of a Bind does not show yet is sent there as one `kernel.commit`, as a seeded statement is. It is no operation of the
//! contract. `docs/host-wire-protocol.md` states the read ahead of the first write in Section 7.23.

use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use portable_contract::Refusal;
use serde::Serialize;
use serde_json::{Value, json};

use crate::delete::{PRODUCER, Words, not_opened, open_for, operator_bind, refused_with};
use crate::export::{MOST_BYTES, page_of};
use crate::find::Met;
use crate::identity::{Identity, principal_term, tagged_digest};
use crate::memory_file::{Revision, RevisionState, read};
use crate::route::{Failure, INVALID_PARAMS, Route, Wire, open_all_beside};
use crate::seed::{
    Intent, LINEAGE, SOURCE_KIND, SeedError, SeedMemory, commit_within, decision, outcome_of,
    rejection,
};
use crate::{GatewayConfig, word};

const ACT: &str = "import";
/// The audit cause of each commit, and the host session and the request id of each Bind.
const CAUSE: &str = "workspace_import";
const WORDS: Words = (ACT, CAUSE, ["mix", " with the file's"]);

/// The domain tag of the digest that each commit's operation key is taken from.
const IMPORT_TAG: &[u8] = b"eidnara.import.v1";

/// The longest object id and the longest lineage that a decision's commit takes, in bytes, as the Kernel's
/// `MAX_DECISION_OBJECT_ID_BYTES` and `MAX_DECISION_LINEAGE_BYTES` give them. A store of an earlier build can hold longer
/// ones, and an export carries them.
const ID_BYTES: usize = 512;
const LINEAGE_BYTES: usize = 8_192;

const ANOTHER_TEXT: &str = "the workspace holds a memory of the file with another text";
const ANOTHER_PERSON: &str = "the workspace keeps a memory of the file for another person";
/// Why a line is not stored whose id the page of the workspace does not show and the data root holds, or held until an
/// erase.
const HELD: &str = "this data root already holds that memory's id, in another workspace or in a record that is hidden here";

/// One import. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceImport {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project, held to what
    /// [`MemoryOrder::directory`](crate::MemoryOrder::directory) is.
    pub directory: Option<String>,
    /// The file that an export wrote.
    pub from: PathBuf,
    /// The persons whose memories come along: the name of each where the file was written, once, and the name that the
    /// person has here. Two names can become one.
    pub principals: Vec<(String, String)>,
}

/// What stands in the workspace behind an import and what the import left in the file, with the members of the operator's
/// line in their order.
#[derive(Serialize)]
pub struct Imported {
    records: usize,
    revisions: usize,
    carried_for_one_person: usize,
    pub left_behind: usize,
    state: &'static str,
}

/// A line of the file that is to be sent, or the retirement of the record that it is the last line of.
struct Missing<'a> {
    /// The line's number in the file, from 1.
    number: usize,
    row: &'a Revision,
    retires: bool,
    /// The person on whose route it goes; `None` for the route that names nobody.
    writer: Option<&'a str>,
}

/// The operator's line for an import that `reason` refuses ahead of its first write.
fn because(reason: &str) -> String {
    format!("import refused: {reason}; nothing was written")
}

/// The bytes at `from`, cut behind the first one that no export writes.
fn bounded(from: &Path) -> io::Result<Vec<u8>> {
    let mut file = Vec::new();
    File::open(from)?
        .take(MOST_BYTES + 1)
        .read_to_end(&mut file)?;
    Ok(file)
}

impl WorkspaceImport {
    /// Reads the file, compares it with what the workspace shows, and sends each line that is missing there in the file's
    /// order, over a route of its own that names nobody and one beside it for each person whose name a line is written in.
    /// The error is the operator's line for every other end, and it says that nothing was written or how many lines are
    /// stored. The same import sent again goes on with what is missing, unless the store masked a text at its write that the
    /// file holds unmasked. A record that the workspace hides, as behind a mark of its reader, is sent again too, and is
    /// answered from its receipt where this import names each person that the one which stored it named, by the same names.
    /// The connection is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Imported, String> {
        let file = bounded(&self.from).map_err(|_| refused_with(ACT, "file_not_read"))?;
        let rows = read(&file).map_err(because)?;
        let people = self.principals.iter();
        let people: People<'_> = people
            .map(|(old, new)| (principal_term(old), new.as_str()))
            .collect();
        // The file's first line is its head.
        let carried: Vec<(usize, &Revision)> = (2..)
            .zip(&rows)
            .filter(|(_, row)| row.own.is_none() || named(&people, &row.own).is_some())
            .collect();
        let is_long =
            |row: &Revision| row.object_id.len() > ID_BYTES || row.lineage.len() > LINEAGE_BYTES;
        if carried.iter().any(|(_, row)| is_long(row)) {
            return Err(because(
                "a memory of the file has a longer key or lineage than this build stores",
            ));
        }
        let directory = self.directory.as_deref();
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        let sent = self.send_on(config, &route, &carried, &people).await;
        route.close().await;
        sent?;
        let firsts = carried.iter().filter(|(_, row)| row.replaces.is_none());
        let records = firsts.clone().count();
        Ok(Imported {
            records,
            revisions: carried.len(),
            carried_for_one_person: firsts.filter(|(_, row)| row.own.is_some()).count(),
            left_behind: rows.iter().filter(|row| row.replaces.is_none()).count() - records,
            state: "done",
        })
    }

    async fn send_on(
        &self,
        config: &GatewayConfig,
        route: &Route,
        carried: &[(usize, &Revision)],
        people: &People<'_>,
    ) -> Result<(), String> {
        let refused = |word: &str| refused_with(ACT, word);
        let page = page_of(route).await.map_err(|word| refused(&word))?;
        if page.is_archived {
            return Err(because("the workspace is archived"));
        }
        let (held, _) = (page.held)
            .map_err(|_| because("the workspace holds more than one import can read"))?;
        let (missing, mut stored) = compared(carried, &held, people).map_err(because)?;
        let names: BTreeSet<&str> = missing.iter().filter_map(|line| line.writer).collect();
        let binds = names.iter().map(|name| {
            let mut bind = operator_bind(CAUSE, &self.workspace, self.directory.as_deref());
            bind.principal = (*name).to_owned();
            bind
        });
        let binds: Vec<_> = binds.collect();
        let entries = binds.iter().map(|bind| {
            let identity = Identity::named(bind).ok()?;
            Some((identity, route.project_root().to_owned()))
        });
        let entries: Option<Vec<_>> = entries.collect();
        let entries = entries.ok_or_else(|| refused(&word(&Refusal::MalformedRequest)))?;
        let (daemon, met) = (Wire::new(config.connection_file()), Met::default());
        let mut routes = Vec::new();
        open_all_beside(&daemon, config, &met, route, &entries, &mut routes)
            .await
            .map_err(|failed| refused(&not_opened(&failed)))?;
        let persons: HashMap<&str, &Route> = names.into_iter().zip(&routes).collect();
        for Missing {
            number,
            row,
            retires,
            writer,
        } in missing
        {
            let by = writer.map_or(route, |name| persons[name]);
            let mut sent = commit(by, row, retires).await;
            // The daemon keeps the receipts of each route's person apart, and an earlier run that did not name this author
            // stored the line in nobody's name. Of a file that an export wrote nothing new is stored there: the line's id is
            // taken on that route too, or the revision that it changes is no longer live.
            if sent == Err(None) && writer.is_some() && row.own.is_none() {
                sent = commit(route, row, retires).await;
            }
            sent.map_err(|why| {
                let why = why.as_deref().unwrap_or(HELD);
                format!("import stopped at line {number}: {why}; {stored} lines are stored")
            })?;
            stored += usize::from(!retires);
        }
        Ok(())
    }
}

/// The name that each person has here, by the term that the file names them by.
type People<'a> = HashMap<String, &'a str>;

fn named<'a>(people: &People<'a>, term: &Option<String>) -> Option<&'a str> {
    people.get(term.as_ref()?).copied()
}

/// The person on whose route a line, or behind it the retirement of its record, is written; the daemon stores that person
/// as the author. On such a route it takes no change of a record that the whole workspace reads, unless the record is of
/// the memory tool's lineage, so another record's changes are written in nobody's name.
fn writer(row: &Revision, retires: bool) -> &Option<String> {
    let is_first = row.replaces.is_none() && !retires;
    if row.own.is_some() {
        &row.own
    } else if is_first || row.lineage == LINEAGE {
        &row.author
    } else {
        &None
    }
}

/// The members by which a line is held to the one that stands. The store can raise the class. It masks what the running
/// scan finds in the texts, so one that a later scan masked at its write is another text than the file's.
fn told(row: &Revision) -> (i64, [&str; 3]) {
    (row.revision, [&row.category, &row.summary, &row.rationale])
}

/// What of the lines `carried` is missing in what the workspace shows, `held`, and how many of them stand there; or the
/// reason of a refusal where it holds one of them with another text or for another person, or has itself changed the
/// revision that a missing line follows.
fn compared<'a>(
    carried: &[(usize, &'a Revision)],
    held: &[Revision],
    people: &People<'a>,
) -> Result<(Vec<Missing<'a>>, usize), &'static str> {
    let held: HashMap<&str, &Revision> = (held.iter())
        .map(|row| (row.object_id.as_str(), row))
        .collect();
    let is_retired = |row: &Revision| row.state == RevisionState::Retired;
    let (mut missing, mut stand) = (Vec::new(), 0);
    for &(number, row) in carried {
        let stands = held.get(row.object_id.as_str()).copied();
        if stands.is_some_and(|stands| told(stands) != told(row)) {
            return Err(ANOTHER_TEXT);
        }
        let own = named(people, &row.own).map(principal_term);
        if stands.is_some_and(|stands| stands.own != own) {
            return Err(ANOTHER_PERSON);
        }
        let retires = is_retired(row) && !stands.is_some_and(is_retired);
        // The revision that the line's first write changes, where the workspace shows it.
        let changed = match stands {
            Some(stands) => retires.then_some(stands),
            None => (row.replaces.as_deref()).and_then(|id| held.get(id).copied()),
        };
        if changed.is_some_and(|changed| changed.state != RevisionState::Live) {
            return Err(ANOTHER_TEXT);
        }
        let act = |retires| Missing {
            number,
            row,
            retires,
            writer: named(people, writer(row, retires)),
        };
        match stands {
            Some(_) => stand += 1,
            None => missing.push(act(false)),
        }
        if retires {
            missing.push(act(true));
        }
    }
    Ok((missing, stand))
}

/// Sends one line over `route`, or the retirement behind it. Each has an operation key of its own that is made from the
/// line's id, so one that was sent before is answered from its receipt.
async fn commit(route: &Route, row: &Revision, retires: bool) -> Result<(), Option<String>> {
    let id = row.object_id.as_str();
    let (parts, source_kind, operation): (&[&str], _, _) = if retires {
        let operation = json!({"op": "retire_decision", "object_id": id});
        (&[id, "retire"], SOURCE_KIND, operation)
    } else {
        let memory = SeedMemory {
            category: &row.category,
            summary: &row.summary,
            rationale: &row.rationale,
            source_kind: &row.source_kind,
            lineage: &row.lineage,
        };
        let ids = [id, &row.decision_id].map(str::to_owned);
        let revision = row.revision.unsigned_abs();
        let (mut spec, _) = decision(ids, &memory, revision, row.own.is_some());
        spec["sensitivity"] = json!(row.sensitivity);
        let mut operation = json!({"op": "insert_decision", "spec": spec});
        if let Some(before) = &row.replaces {
            operation["op"] = json!("supersede_decision");
            operation["replaced_object_id"] = json!(before);
        }
        (&[id], memory.source_kind, operation)
    };
    let intent = Intent {
        producer: PRODUCER,
        operation_key: &format!("import-{}", tagged_digest(IMPORT_TAG, parts)),
        actor: "operator",
        cause: CAUSE,
    };
    settled(
        commit_within(route, &intent, source_kind, operation, None).await,
        id,
    )
}

/// Whether `answer` confirms the write of the line `id`. The error is `None` where the data root holds the line's id, as
/// [`HELD`] says, and in every other case says in the operator's words why the line is not stored, or that nothing tells. A
/// line that was not sent, or that the host did not hand on, as at the daemon's end, reads as one whose outcome is unknown:
/// the next step is the same.
fn settled(answer: Result<Value, Failure>, id: &str) -> Result<(), Option<String>> {
    let reason = answer.as_ref().ok().and_then(rejection);
    if let Some((_, "already_exists" | "operation_key_reused" | "not_found")) = reason {
        return Err(None);
    }
    let is_unsent = matches!(&answer, Err(Failure::NoEffect(code)) if code != INVALID_PARAMS);
    let said = outcome_of(answer, id).map_err(|error| match error {
        SeedError::Rejected(words) if !is_unsent => format!("the daemon refused it ({words})"),
        SeedError::Refused(refusal) => format!("the daemon refused it ({})", word(&refusal)),
        SeedError::Rejected(words) | SeedError::Unknown(words) => {
            format!("its outcome is unknown ({words}), so run the same command again")
        }
    });
    said.map_err(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The end of a line that never reached the daemon asks for the same command again, as one that was lost on the way
    /// does, and one that a daemon at its end did not take. A refusal of the daemon's own does not.
    ///
    /// Rejects a line that says that the daemon refused what the client did not send, as behind the daemon's end.
    #[test]
    fn a_line_that_was_not_sent_asks_for_the_same_command_again() {
        let again =
            |code: &str| format!("its outcome is unknown ({code}), so run the same command again");
        let refused = |words: &str| format!("the daemon refused it ({words})");
        let rejected = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
        let unsent = Failure::NoEffect("connection_retired".to_owned());
        let lost = Failure::Unknown("eof".to_owned());
        let busy = Failure::NoEffect("host.server_busy".to_owned());
        let untaken = Failure::NoEffect("host.invalid_params".to_owned());
        for (answer, said) in [
            (Err(unsent), again("connection_retired")),
            (Err(lost), again("eof")),
            (Err(busy), again("host.server_busy")),
            (Err(untaken), refused("host.invalid_params")),
            (Ok(rejected), refused("invalid: admission_policy")),
        ] {
            assert_eq!(settled(answer, "id"), Err(Some(said)));
        }
    }
}
