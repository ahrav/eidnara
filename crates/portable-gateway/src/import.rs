//! The import of an exported file for an operator: each memory of the file under its keys and revisions, for the workspace or
//! the existing project that a Bind names. It is no operation of the contract. The module `memory_file` states the file's
//! form. A line is stored by one `kernel.commit` of one operation, sent as [`seed`](crate::seed) sends a statement, so what it
//! stores stands as a seeded statement does. A retired head takes a second commit behind that one, and the head is served
//! between the two. A line that the target already shows takes none but a retirement that it still lacks.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use portable_contract::{
    BindRequest, KEY_BYTES, MAX_LINEAGE_BYTES, MAX_TEXT_FIELD_BYTES, Malformed, Refusal,
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::delete::{PRODUCER, Words, not_opened, open_for, operator_bind, refused_with};
use crate::export::{EXPORT_BOUNDS, is_archived};
use crate::find::Met;
use crate::identity::{Identity, principal_term, tagged_digest};
use crate::memory_file::{Revision, RevisionState, revisions};
use crate::route::{Failure, Route, Wire, open_all_beside};
use crate::seed::{Intent, LINEAGE, SOURCE_KIND, SeedError, commit_within, outcome_of, worded};
use crate::{GatewayConfig, MEMORY_DOMAIN, show, word};

const WORDS: Words = ("import", "workspace_import", ["add to", ""]);

const MORE_THAN_A_PAGE: &str = "the workspace holds more than one import can read";

/// The domain tag of the digest in an import's operation keys.
const KEY_TAG: &[u8] = b"eidnara.import.v1";

/// One import. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceImport {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project, held to what
    /// [`MemoryOrder::directory`](crate::MemoryOrder::directory) is.
    pub directory: Option<String>,
    /// The new name of each person by the old one, each in 1 to 256 bytes.
    pub principals: BTreeMap<String, String>,
}

/// What stands in the target behind an import and what it left, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Imported {
    records: usize,
    revisions: usize,
    carried_for_one_person: usize,
    /// The records that are kept for a person whom the import does not name.
    pub left_behind: usize,
    state: &'static str,
    /// The records of the workspace that stand without the author of a revision, whom the import does not name.
    #[serde(skip)]
    pub without_author: usize,
}

fn refused(reason: &str) -> String {
    format!("import refused: {reason}; nothing was written")
}

fn refused_word(word: &str) -> String {
    refused_with(WORDS.0, word)
}

/// The line of an import that `error` ends at the revision `line` of the file, where `stored` of them stand in the target.
/// A line that the daemon refused is refused at a repeat too, but where an archive during the run was the reason.
fn stopped(line: usize, stored: usize, error: SeedError) -> String {
    let (words, is_rejected) = match error {
        SeedError::Rejected(words) => (words, true),
        SeedError::Unknown(words) => (words, false),
        SeedError::Refused(refusal) => (word(&refusal), false),
    };
    let (kind, reason) = words.split_once(": ").unwrap_or(("", &words));
    let is_final = is_rejected && (!kind.is_empty() || reason == "host.invalid_params");
    match reason {
        "already_exists" | "operation_key_reused" => format!(
            "import stopped at line {line}: this data root already holds that memory's id, in another workspace or in a record that is hidden here; {stored} lines are stored"
        ),
        _ if is_final => {
            format!("import stopped at line {line} with {reason}; {stored} lines are stored")
        }
        _ => format!(
            "import stopped at line {line} with {reason}; {stored} lines are stored; run the same command again"
        ),
    }
}

/// The operation that stores the revision of `line`.
fn stores(line: &Revision) -> Value {
    let mut spec = json!({
        "decision_id": line.decision_id,
        "object_id": line.object_id,
        "domain_id": MEMORY_DOMAIN,
        "decision_kind": line.category,
        "payload": {"summary": line.summary, "rationale": line.rationale},
        "source_id": line.lineage,
        "source_revision": line.revision,
        "sensitivity": line.sensitivity,
    });
    if line.own.is_some() {
        spec["principal_only"] = json!(true);
    }
    match &line.replaces {
        None => json!({"op": "insert_decision", "spec": spec}),
        Some(id) => json!({"op": "supersede_decision", "replaced_object_id": id, "spec": spec}),
    }
}

/// How many records of `lines` hold a revision for which `is_so` holds.
fn records_where(lines: &[(usize, &Revision)], is_so: impl Fn(&Revision) -> bool) -> usize {
    let mut newest = HashSet::new();
    for (_, line) in lines {
        let was_so = line.replaces.as_ref().is_some_and(|id| newest.remove(id));
        if was_so || is_so(line) {
            newest.insert(&line.object_id);
        }
    }
    newest.len()
}

/// Whether a commit takes no row like `line`, for the length of its id, of its lineage, which it takes up to twice the
/// contract's bound, or of a text. A text can have grown past the bound behind its write, by what an export masks in it.
fn is_too_long(line: &Revision) -> bool {
    let texts = [&line.category, &line.summary, &line.rationale];
    line.object_id.len() > KEY_BYTES.1
        || line.lineage.len() > 2 * MAX_LINEAGE_BYTES
        || texts.iter().any(|text| text.len() > MAX_TEXT_FIELD_BYTES)
}

/// Whether `row`, which the target shows, is the revision of `line`: all but the class and the author, which the target can
/// hold otherwise, the state, which can have changed since, and the person, who has a name of her own there.
fn is_same_revision(row: &Revision, line: &Revision) -> bool {
    (row.revision, &row.decision_id, &row.replaces)
        == (line.revision, &line.decision_id, &line.replaces)
        && (&row.lineage, &row.source_kind, &row.category)
            == (&line.lineage, &line.source_kind, &line.category)
        && (&row.summary, &row.rationale) == (&line.summary, &line.rationale)
}

/// The revisions that the open workspace of `route` shows to an export, by their object ids.
async fn shown_by(route: &Route) -> Result<HashMap<String, Revision>, String> {
    let answer = route.request(&route.body("kernel.project.export")).await;
    let mut answer = answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| {
        refused_word(&worded(&code))
    })?;
    if is_archived(&answer).map_err(|word| refused_word(&word))? {
        return Err(refused("the workspace is archived"));
    }
    if answer["over"].is_string() {
        return Err(refused(MORE_THAN_A_PAGE));
    }
    let rows = serde_json::from_value::<Vec<Revision>>(answer["rows"].take());
    let rows = rows.map_err(|_| refused_word("unrecognized_answer"))?;
    let by_id = rows.into_iter().map(|row| (row.object_id.clone(), row));
    Ok(by_id.collect())
}

impl WorkspaceImport {
    /// Stores each memory of `file` that the import carries, line by line, and returns what the operator's line says of it.
    /// The error is the operator's line for every other end. Where the file, or what the target holds of it, refuses the
    /// import, nothing is written. A run that stops behind its first write leaves the lines ahead of the one that it names,
    /// and a repeat stores the others alone: it passes over a line that the target shows, and the daemon answers one that a
    /// read hides since from its receipt. So the import is refused where the target would then hold more rows than one page
    /// shows. The page's bound of bytes is not asked: a target that passes it by an import takes no repeat and no export.
    /// The connection is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig, file: &[u8]) -> Result<Imported, String> {
        let file = revisions(file).map_err(refused)?;
        let people: HashMap<String, &str> = (self.principals.iter())
            .map(|(old, new)| (principal_term(old), new.as_str()))
            .collect();
        let (lines, left): (Vec<_>, Vec<_>) = (1..).zip(&file).partition(|(_, line)| {
            let own = line.own.as_ref();
            own.is_none_or(|own| people.contains_key(own))
        });
        if let Some((at, _)) = lines.iter().find(|(_, line)| is_too_long(line)) {
            return Err(refused(&format!(
                "the file holds a memory that this build does not store (line {at})"
            )));
        }
        let directory = self.directory.as_deref();
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        let stored = self.store(config, &route, &people, &lines).await;
        // The other routes end with the connection.
        route.close().await;
        stored.map(|without_author| Imported {
            records: records_where(&lines, |_| true),
            revisions: lines.len(),
            carried_for_one_person: records_where(&lines, |line| line.own.is_some()),
            left_behind: records_where(&left, |_| true),
            state: "done",
            without_author,
        })
    }

    /// Stores `lines`, each with its number in the file, over `route`, which names nobody, and over one more route for each
    /// new person, and returns how many of the records lack an author. `people` holds the new name by the term of the old one.
    async fn store(
        &self,
        config: &GatewayConfig,
        route: &Route,
        people: &HashMap<String, &str>,
        lines: &[(usize, &Revision)],
    ) -> Result<usize, String> {
        let named = |term: &Option<String>| people.get(term.as_ref()?).copied();
        let shown = shown_by(route).await?;
        let mut stored = 0;
        for (_, line) in lines {
            let Some(row) = shown.get(&line.object_id) else {
                continue;
            };
            if !is_same_revision(row, line) {
                return Err(refused(
                    "the workspace holds a memory of the file with another text",
                ));
            }
            if row.own != named(&line.own).map(principal_term) {
                return Err(refused(
                    "the workspace holds a memory of the file for another person",
                ));
            }
            stored += 1;
        }
        if shown.len() + lines.len() - stored > EXPORT_BOUNDS[0] {
            return Err(refused(MORE_THAN_A_PAGE));
        }
        // Each further route is held to its root behind its open, as the first one is.
        let new: BTreeSet<&str> = people.values().copied().collect();
        let binds = new.iter().map(|&principal| BindRequest {
            principal: principal.to_owned(),
            ..operator_bind(WORDS.1, &self.workspace, self.directory.as_deref())
        });
        let binds: Vec<BindRequest> = binds.collect();
        let entries = binds.iter().map(|bind| {
            let identity = Identity::named(bind)?;
            Ok::<_, Malformed>((identity, route.project_root().to_owned()))
        });
        let entries = (entries.collect::<Result<Vec<_>, _>>())
            .map_err(|_| refused_word(&word(&Refusal::MalformedRequest)))?;
        let (wire, met) = (Wire::new(config.connection_file()), Met::default());
        let mut opened = Vec::with_capacity(entries.len());
        (open_all_beside(&wire, config, &met, route, &entries, &mut opened).await)
            .map_err(|failed| refused_word(&not_opened(&failed)))?;
        let routes: HashMap<&str, Route> = new.into_iter().zip(opened).collect();
        // The daemon resolves the root of each route by itself, and answers this read only where it is pinned to that root.
        for route in routes.values() {
            let answer = route.request(&route.body("kernel.project.show")).await;
            show::held(answer).map_err(|reason| refused_word(&worded(&reason)))?;
        }
        let send = async |line: &Revision, person: Option<&str>, source_kind, operation: Value| {
            let (act, id) = (
                operation["op"].as_str().unwrap_or_default(),
                &line.object_id,
            );
            let digest = tagged_digest(KEY_TAG, &[act, id]);
            let send_as = async |person: Option<&str>| {
                let intent = Intent {
                    producer: PRODUCER,
                    operation_key: &format!("import-{digest}"),
                    actor: person.unwrap_or(PRODUCER),
                    cause: WORDS.1,
                };
                let route = person.map_or(route, |person| &routes[person]);
                let answer =
                    commit_within(route, &intent, source_kind, operation.clone(), None).await;
                outcome_of(answer, id)
            };
            match send_as(person).await {
                // A run that did not name the author sent the line on nobody's route, where alone the daemon finds its
                // receipt. Behind another word the line may stand nowhere, and that route would store it without its author.
                Err(SeedError::Rejected(words))
                    if person.is_some()
                        && line.own.is_none()
                        && ["invalid: already_exists", "invalid: not_found"].contains(&&*words) =>
                {
                    send_as(None).await
                }
                sent => sent,
            }
        };
        for (at, line) in lines {
            let (own, author) = (named(&line.own), named(&line.author));
            // On a route that names a person the daemon changes a record of the workspace only where it is of the agent's
            // memory tool.
            let changer = own.or(author.filter(|_| line.lineage == LINEAGE));
            let row = shown.get(&line.object_id);
            if row.is_none() {
                let writer = match line.replaces {
                    None => own.or(author),
                    Some(_) => changer,
                };
                let sent = send(line, writer, &line.source_kind, stores(line)).await;
                sent.map_err(|error| stopped(*at, stored, error))?;
                stored += 1;
            }
            if line.state == RevisionState::Retired
                && row.is_none_or(|row| row.state == RevisionState::Live)
            {
                let retire = json!({"op": "retire_decision", "object_id": line.object_id});
                let sent = send(line, changer, SOURCE_KIND, retire).await;
                sent.map_err(|error| stopped(*at, stored, error))?;
            }
        }
        // An earlier run that named the author stored it.
        let is_nameless = |line: &Revision| {
            let is_lost = line.author.is_some() && named(&line.author).is_none();
            let row = shown.get(&line.object_id);
            line.own.is_none() && is_lost && row.is_none_or(|row| row.author.is_none())
        };
        Ok(records_where(lines, is_nameless))
    }
}

#[cfg(test)]
mod tests {
    use super::{SeedError, stopped};

    /// The operator is told to run the command again behind a refusal that says nothing of the line: a busy host's, and an
    /// outcome that is not known. Rejects a line that sends the operator back to a request that no daemon takes.
    #[test]
    fn a_stop_asks_for_a_repeat_only_where_the_line_was_not_refused() {
        let line = |error| stopped(3, 2, error);
        let again = |word| {
            format!(
                "import stopped at line 3 with {word}; 2 lines are stored; run the same command again"
            )
        };
        let words = |words: &str| words.to_owned();
        let busy = SeedError::Rejected(words("host.server_busy"));
        assert_eq!(line(busy), again("host.server_busy"));
        let unknown = SeedError::Unknown(words("unavailable: store_busy"));
        assert_eq!(line(unknown), again("store_busy"));
        for (refused, word) in [
            ("host.invalid_params", "host.invalid_params"),
            ("invalid: not_found", "not_found"),
        ] {
            let said = format!("import stopped at line 3 with {word}; 2 lines are stored");
            assert_eq!(line(SeedError::Rejected(words(refused))), said);
        }
    }
}
