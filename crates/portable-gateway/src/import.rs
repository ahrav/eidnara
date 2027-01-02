//! The import of an exported workspace's memory for an operator: each line of the file that the module `memory_file`
//! states, and each retirement behind one, that the operator's words carry and that the workspace or the existing project
//! of a Bind does not show yet is sent there as one `kernel.commit`, as a seeded statement is. It is no operation of the
//! contract. `docs/host-wire-protocol.md` states the read ahead of the first write in Section 7.23.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::File;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};

use portable_contract::Refusal;
use serde::Serialize;
use serde_json::value::RawValue;
use serde_json::{Value, json};

use crate::delete::{PRODUCER, Words, not_opened, open_for, operator_bind, refused_with};
use crate::export::{MOST_BYTES, page_of};
use crate::find::{Met, said};
use crate::identity::{Identity, principal_term, shared_scope, tagged_digest};
use crate::memory_file::{Revision, RevisionState, read};
use crate::route::{Failure, INVALID_PARAMS, Route, Wire, open_all_beside};
use crate::seed::{
    Intent, LINEAGE, SOURCE_KIND, SeedError, SeedMemory, commit_within, decision, outcome_of,
    rejection, worded,
};
use crate::{GatewayConfig, show, word};

const ACT: &str = "import";
/// The audit cause of each commit, and the host session and the request id of each Bind.
const CAUSE: &str = "workspace_import";
const WORDS: Words = (ACT, CAUSE, ["mix", " with the file's"]);

/// The domain tag of the digest that each commit's operation key is taken from.
const IMPORT_TAG: &[u8] = b"eidnara.import.v1";

/// The domain tag of the digest that the ids of a file of another workspace are taken from. Stores hold those ids, so it
/// never changes.
const KEY_TAG: &[u8] = b"eidnara.import.key.v1";

/// The longest object id, lineage and text, which is a category, a summary or a rationale, that a decision's commit takes,
/// in bytes, as the Kernel's `MAX_DECISION_OBJECT_ID_BYTES`, `MAX_DECISION_LINEAGE_BYTES` and `MAX_REDACTABLE_BYTES` give
/// them. A store of an earlier build can hold a longer id or lineage, and a rationale can grow by the ids of [`anew`].
const ID_BYTES: usize = 512;
const LINEAGE_BYTES: usize = 8_192;
const RATIONALE_BYTES: usize = 512 << 10;

/// The most routes of persons that an import holds at a time, beside the one that names nobody.
const ROUTES_AT_A_TIME: usize = 64;

const ANOTHER_TEXT: &str = "the workspace holds a memory of the file with another text";
const ANOTHER_PERSON: &str = "the workspace keeps a memory of the file for another person";
const ANOTHER_HISTORY: &str = "the workspace holds a memory of the file with another history";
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
    /// Whether a line of the workspace's memories that the workspace does not show, and whose author the daemon would
    /// store for a named person, is stored with no author where no pair of `principals` names that person, or refused.
    pub drops_unnamed_authors: bool,
    /// Whether the file's memories are stored in a workspace that shows records and none of the file's. Without it such a
    /// workspace is refused ahead of the first write, as an export refuses a file that stands.
    pub beside: bool,
}

/// What stands in the workspace behind an import and what the import left in the file, with the members of the operator's
/// line in their order.
#[derive(Serialize)]
pub struct Imported {
    records: usize,
    revisions: usize,
    carried_for_one_person: usize,
    pub left_behind: usize,
    /// The carried lines that stand here with no author though the file gives them one.
    authors_dropped: usize,
    state: &'static str,
}

/// A line of the file that is to be sent, or the retirement of the record that it is the last line of.
struct Missing<'a> {
    /// The line's number in the file, from 1.
    number: usize,
    row: &'a Revision,
    retires: bool,
    /// The strictest class of the line and of the ones ahead of it in its record, in the file and here: the store takes no
    /// correction of a lower class than the revision that it changes.
    class: &'a str,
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
    /// Where the file was written from another workspace, each of its ids is first given anew for the one that receives it.
    /// The error is the operator's line for every other end, and it says that nothing was written or how many lines are
    /// stored. The same import sent again goes on with what is missing, unless the store masked a text at its write that the
    /// file holds unmasked. A record that the workspace hides, as behind a mark of its reader, is sent again too, and is
    /// answered from its receipt where this import names each person that the one which stored it named, by the same names.
    /// A record that no import stored has no receipt: one that stood here ahead of the first import is passed over while the
    /// workspace shows it, and once it is hidden the same import stops at its line on every run, with nothing of it written.
    /// The connection is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Imported, String> {
        let file = bounded(&self.from).map_err(|_| refused_with(ACT, "file_not_read"))?;
        let (from, mut rows) = read(&file).map_err(because)?;
        let mut people = People::new();
        for (old, new) in &self.principals {
            if people.insert(principal_term(old), new).is_some() {
                return Err(refused_with(ACT, &word(&Refusal::MalformedRequest)));
            }
        }
        let directory = self.directory.as_deref();
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        let here = shared_scope(route.project_root());
        if from != here {
            rows.iter_mut().for_each(|row| anew(row, &here));
        }
        // The file's first line is its head.
        let carried: Vec<(usize, &Revision)> = (2..)
            .zip(&rows)
            .filter(|(_, row)| row.own.is_none() || named(&people, &row.own).is_some())
            .collect();
        // Every id of the file, also of a line that is left behind: an earlier import can have stored it.
        let ids: HashSet<&str> = rows.iter().map(|row| row.object_id.as_str()).collect();
        let sent = self.send_on(config, &route, &carried, &people, &ids).await;
        route.close().await;
        let authors_dropped = sent?;
        let firsts = carried.iter().filter(|(_, row)| row.replaces.is_none());
        let records = firsts.clone().count();
        Ok(Imported {
            records,
            revisions: carried.len(),
            carried_for_one_person: firsts.filter(|(_, row)| row.own.is_some()).count(),
            left_behind: rows.iter().filter(|row| row.replaces.is_none()).count() - records,
            authors_dropped,
            state: "done",
        })
    }

    /// Sends what is missing, and counts the lines that stand with no author behind it though the file gives them one.
    async fn send_on(
        &self,
        config: &GatewayConfig,
        route: &Route,
        carried: &[(usize, &Revision)],
        people: &People<'_>,
        ids: &HashSet<&str>,
    ) -> Result<usize, String> {
        let refused = |word: &str| refused_with(ACT, word);
        let page = page_of(route).await.map_err(|word| refused(&word))?;
        if page.is_archived {
            return Err(because("the workspace is archived"));
        }
        let (held, _) = (page.held)
            .map_err(|_| because("the workspace holds more than one import can read"))?;
        let (missing, mut stored, mut dropped) =
            compared(carried, &held, people).map_err(|reason| because(&reason))?;
        let is_long = |row: &Revision| {
            let texts = [&row.category, &row.summary, &row.rationale];
            row.object_id.len() > ID_BYTES
                || row.lineage.len() > LINEAGE_BYTES
                || texts.iter().any(|text| text.len() > RATIONALE_BYTES)
        };
        if (missing.iter()).any(|line| !line.retires && is_long(line.row)) {
            return Err(because(
                "a memory of the file has a longer key, lineage, category, summary or rationale than this build stores",
            ));
        }
        // The lines whose author the daemon would store, were that person named: it takes none for the others.
        let unnamed = (missing.iter()).filter(|line| !line.retires && line.writer.is_none());
        let unnamed = unnamed.filter_map(|line| writer(line.row, false).as_deref());
        let unnamed: Vec<&str> = unnamed.collect();
        if !self.drops_unnamed_authors && !unnamed.is_empty() {
            let (lines, persons) = (unnamed.len(), BTreeSet::from_iter(&unnamed).len());
            return Err(because(&format!(
                "the file gives memories of the workspace authors whom no --principal names (lines that the workspace does not show: {lines}, persons: {persons}); name each person with --principal <old>=<new>, by the new name of an earlier import where one named that person: each line that this run stores then keeps its author, and one that an earlier import stored with no author stays so; --drop-unnamed-authors instead stores each line that is not stored yet with no author for good, and stops at a line that an earlier import stored under a name, with the lines ahead of it stored"
            )));
        }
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
        entries.ok_or_else(|| refused(&word(&Refusal::MalformedRequest)))?;
        let places: HashMap<&str, usize> = names.iter().copied().zip(0..).collect();
        // A workspace that shows records and none of the file's is another workspace's memory, or the file come back under
        // an old id: an import that has begun here, or an earlier file of the same workspace, left one of the file's. It is
        // the last refusal ahead of the first write, so what the file or the names lack is told first, and an import that
        // has nothing to write is not refused.
        let firsts = held.iter().filter(|row| row.replaces.is_none());
        let (own, others): (Vec<_>, Vec<_>) = firsts.partition(|row| ids.contains(&*row.object_id));
        let mixes = !missing.is_empty() && own.is_empty() && !others.is_empty();
        if mixes && !self.beside {
            let others = others.len();
            return Err(because(&format!(
                "the workspace holds {others} records and none of the file's; --beside stores the file's memories beside them"
            )));
        }
        let (daemon, met) = (Wire::new(config.connection_file()), Met::default());
        let mut routes = Vec::new();
        // The lines go one behind the other, so the routes of the persons of one run of lines are all that is held: a daemon's
        // routes are those of all its clients together, and an import that held one for each person of a large file took them
        // from every other workspace.
        let mut rest = &missing[..];
        let mut wrote = false;
        while !rest.is_empty() {
            let mut run_names: Vec<&str> = Vec::new();
            let mut length = 0;
            for line in rest {
                let new = line.writer.filter(|name| !run_names.contains(name));
                if new.is_some() && run_names.len() == ROUTES_AT_A_TIME {
                    break;
                }
                run_names.extend(new);
                length += 1;
            }
            let (run, behind) = rest.split_at(length);
            rest = behind;
            let number = run[0].number;
            // Behind the first write an end is no refusal of the whole: it names the line that waits and what is stored.
            let unopened = |word: String| match wrote {
                false => refused(&word),
                true => format!(
                    "import stopped at line {number}: no route opened for its run of persons ({word}), so run the same command again; {stored} lines are known to be stored"
                ),
            };
            // Each of these names made an identity above.
            let entries = run_names.iter().filter_map(|name| {
                let identity = Identity::named(&binds[places[name]]).ok()?;
                Some((identity, route.project_root().to_owned()))
            });
            let entries: Vec<_> = entries.collect();
            open_all_beside(&daemon, config, &met, route, &entries, &mut routes)
                .await
                .map_err(|failed| unopened(not_opened(&failed)))?;
            // The daemon resolves the root again at each open, and a commit does not compare it with the one of the read
            // above. The open's own read of it lets a store pass that does not answer; here it does not.
            for named in &routes {
                let shown = named.request(&named.body("kernel.project.show")).await;
                show::held(shown).map_err(|reason| unopened(worded(&reason)))?;
            }
            let persons: HashMap<&str, &Route> = run_names.iter().copied().zip(&routes).collect();
            for line in run {
                let by = line.writer.map_or(route, |name| persons[name]);
                let mut sent = commit(by, line).await;
                // The daemon keeps the receipts of each route's person apart, and an earlier run that did not name this
                // author stored the line in nobody's name. Of a file that an export wrote nothing new is stored there: the
                // line's id is taken on that route too, or the revision that it changes is no longer live.
                let is_shared = line.writer.is_some() && line.row.own.is_none();
                if is_shared
                    && sent
                        .as_ref()
                        .is_err_and(|Unstored(_, is_elsewhere)| *is_elsewhere)
                {
                    sent = commit(route, line).await;
                    dropped += usize::from(sent.is_ok() && !line.retires);
                }
                let number = line.number;
                sent.map_err(|Unstored(said, _)| {
                    format!(
                        "import stopped at line {number}: {said}; {stored} lines are known to be stored"
                    )
                })?;
                stored += usize::from(!line.retires);
                wrote = true;
            }
        }
        Ok(dropped)
    }
}

/// Gives each id of `row`, a line of another workspace's file, anew for the workspace of the term `here`. A data root holds
/// an id once, whatever the workspace, so the file's own ids stay free for the workspace that they came from. The new ones
/// depend on `here` and the old ones alone, so a later import of the same file finds what an earlier one stored. The record
/// that capture keeps in a memory's rationale names other memories by their ids, and is given the new ones too; of a memory
/// that the file lacks, the one that stands or will stand under that id here. Nothing else of the rationale changes.
fn anew(row: &mut Revision, here: &str) {
    let id = |kind: &str, old: &str| {
        let digest = tagged_digest(KEY_TAG, &[here, old]);
        format!("{kind}_{}", &digest[..32])
    };
    row.object_id = id("mem", &row.object_id);
    row.decision_id = id("dec", &row.decision_id);
    row.replaces = row.replaces.as_deref().map(|old| id("mem", old));
    if !holds_capture_record(row) {
        return;
    }
    let (mut moved, mut end) = (String::new(), 0);
    for name in names(&row.rationale) {
        let old = serde_json::from_str::<String>(name).unwrap_or_default();
        if !old.trim().is_empty() {
            // Each name is a slice of the rationale, and they stand apart and in order.
            let at = name.as_ptr().addr() - row.rationale.as_ptr().addr();
            moved += &row.rationale[end..at];
            moved += &json!(id("mem", &old)).to_string();
            end = at + name.len();
        }
    }
    moved += &row.rationale[end..];
    row.rationale = moved;
}

/// Whether the rationale of `row` is capture's record, by the rule of the plugin's `holdsCaptureRecord` and
/// `captureRecordOf`, kept in step by hand. A finding's rationale is its evidence, and an agent that revised a captured
/// memory can have put a reason of its own in the record's place; a reader that does not ask for that follows its names too.
fn holds_capture_record(row: &Revision) -> bool {
    row.lineage == "memory_capture"
        && row.source_kind == SOURCE_KIND
        && row.category != "FINDING"
        && said(&row.rationale).is_some()
}

/// The JSON texts in `record`, capture's record of a memory, that name another memory by its id, in their order; of a member
/// that stands twice the last one. Stores hold such records, so a member joins these in the change that first writes it
/// (`crates/daemon/src/memory_capture.rs`).
fn names(record: &str) -> Vec<&str> {
    let record = members(record);
    let member = |name: &str| record.get(name).copied();
    let one = ["restates", "typed_before"].map(member);
    let by = ["contested_by", "ended_by", "changed_by"]
        .map(|name| members(member(name)?.get()).remove("memory"));
    let list = member("contests").map(|list| serde_json::from_str::<Vec<&RawValue>>(list.get()));
    let names = one.into_iter().chain(by).flatten();
    let names = names.chain(list.into_iter().flatten().flatten());
    let mut names: Vec<&str> = names.map(RawValue::get).collect();
    names.sort_by_key(|name| name.as_ptr());
    names
}

fn members(object: &str) -> HashMap<String, &RawValue> {
    serde_json::from_str(object).unwrap_or_default()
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

/// What else of a line stays as it was written, and is so on one that an earlier import stored.
fn history(row: &Revision) -> (&Option<String>, [&String; 3]) {
    (
        &row.replaces,
        [&row.decision_id, &row.lineage, &row.source_kind],
    )
}

/// What of the lines `carried` is missing in what the workspace shows, `held`, how many of them stand there, and how many
/// that the file gives an author stand there with none or are missing and go in nobody's name; or the reason of a refusal
/// where it holds one of them with another text, person, author or history, has itself changed the revision that a missing
/// line follows, or would give a line another author than its person or change an authored line with no name for its author.
fn compared<'a>(
    carried: &[(usize, &'a Revision)],
    held: &'a [Revision],
    people: &People<'a>,
) -> Result<(Vec<Missing<'a>>, usize, usize), String> {
    let held: HashMap<&str, &Revision> = (held.iter())
        .map(|row| (row.object_id.as_str(), row))
        .collect();
    let is_retired = |row: &Revision| row.state == RevisionState::Retired;
    let (mut missing, mut stand, mut classes, mut dropped) = (Vec::new(), 0, HashMap::new(), 0);
    for &(number, row) in carried {
        let stands = held.get(row.object_id.as_str()).copied();
        if stands.is_some_and(|stands| told(stands) != told(row)) {
            return Err(ANOTHER_TEXT.into());
        }
        let own = named(people, &row.own).map(principal_term);
        if stands.is_some_and(|stands| stands.own != own) {
            return Err(ANOTHER_PERSON.into());
        }
        // A person's route stores that person as the author, and a line that stands keeps the author that it has.
        if stands.is_none() && row.own.is_some() && row.author != row.own {
            return Err(format!(
                "line {number} gives a memory kept for one person another author, or none; leave that person's --principal out, which leaves the memory behind"
            ));
        }
        let author = named(people, &row.author).map(principal_term);
        let stood = stands.and_then(|stands| stands.author.as_ref());
        if author.is_some() && stood.is_some() && author.as_ref() != stood {
            return Err(format!(
                "line {number} stands here with another author than this import names for it; give that person the name that the author has here"
            ));
        }
        if stands.is_some_and(|stands| history(stands) != history(row)) {
            return Err(ANOTHER_HISTORY.into());
        }
        let retires = is_retired(row) && !stands.is_some_and(is_retired);
        // The revision that the line's first write changes, where the workspace shows it.
        let changed = match stands {
            Some(stands) => retires.then_some(stands),
            None => (row.replaces.as_deref()).and_then(|id| held.get(id).copied()),
        };
        if changed.is_some_and(|changed| changed.state != RevisionState::Live) {
            return Err(ANOTHER_TEXT.into());
        }
        // What the file says of a line that stands live changes it here: not one whose author this import does not name.
        let is_live = stands.is_some_and(|stands| stands.state == RevisionState::Live);
        if is_live && row.state != RevisionState::Live && author.is_none() && stood.is_some() {
            return Err(format!(
                "line {number} would change a memory that has an author here, whom this import does not name; name the line's author with --principal <old>=<new>, where the file gives one"
            ));
        }
        // Of the two words, `sensitive` is the greater one.
        let before = (row.replaces.as_deref()).and_then(|before| classes.get(before).copied());
        let here = stands.map(|stands| stands.sensitivity.as_str());
        let class = (before.into_iter().chain(here)).fold(row.sensitivity.as_str(), Ord::max);
        classes.insert(row.object_id.as_str(), class);
        let act = |is_retirement| Missing {
            number,
            row,
            retires: is_retirement,
            class,
            writer: named(people, writer(row, is_retirement)),
        };
        match stands {
            Some(_) => stand += 1,
            None => missing.push(act(false)),
        }
        // The author behind the import: the one that stands, or the person on whose route the line goes.
        let behind = stands.map_or(act(false).writer, |stands| stands.author.as_deref());
        dropped += usize::from(row.author.is_some() && behind.is_none());
        if retires {
            missing.push(act(true));
        }
    }
    Ok((missing, stand, dropped))
}

/// Why a line that was sent is not stored, in the operator's words, and whether nobody's route can hold the receipt that
/// the line's own does not.
#[derive(Debug, PartialEq)]
struct Unstored(String, bool);

/// Sends one line over `route`, or the retirement behind it. Each has an operation key of its own that is made from the
/// line's id, so one that was sent before is answered from its receipt. A correction is inserted and then takes the place
/// of the revision that it changes, in one commit: a `supersede_decision` alone would join that revision to a memory that
/// stands under the correction's id already, and the insert refuses such an id.
async fn commit(route: &Route, line: &Missing<'_>) -> Result<(), Unstored> {
    let row = line.row;
    let id = row.object_id.as_str();
    let parts: &[&str] = if line.retires { &[id, "retire"] } else { &[id] };
    let key = tagged_digest(IMPORT_TAG, parts);
    let (source_kind, operations) = if line.retires {
        let operation = json!({"op": "retire_decision", "object_id": id});
        (SOURCE_KIND, vec![operation])
    } else {
        let memory = SeedMemory {
            category: &row.category,
            summary: &row.summary,
            rationale: &row.rationale,
            source_kind: &row.source_kind,
            lineage: &row.lineage,
        };
        let revision = u64::try_from(row.revision).expect("a file's revision is 0 or more");
        let (mut spec, _) = decision(&key, &memory, revision, row.own.is_some());
        spec["object_id"] = json!(id);
        spec["decision_id"] = json!(row.decision_id);
        spec["sensitivity"] = json!(line.class);
        let mut operations = vec![json!({"op": "insert_decision", "spec": spec})];
        if let Some(old) = &row.replaces {
            // The daemon keeps the row of the insert and no text of this second spec, and a request holds 1 MiB.
            spec["payload"] = json!({"summary": "-", "rationale": ""});
            let op = "supersede_decision";
            operations.push(json!({"op": op, "replaced_object_id": old, "spec": spec}));
        }
        (memory.source_kind, operations)
    };
    let intent = Intent {
        producer: PRODUCER,
        operation_key: &format!("import-{key}"),
        actor: "operator",
        cause: CAUSE,
    };
    let mut answer = commit_within(route, &intent, source_kind, operations, None).await;
    // The correction took the place of the revision ahead of it as the row that this commit inserted.
    for answer in (answer.iter_mut()).filter(|answer| answer["merged"] == json!([id])) {
        answer["merged"] = json!([]);
    }
    settled(answer, id)
}

/// Whether `answer` confirms the write of the line `id`. The error says in the operator's words why the line is not
/// stored, as [`HELD`] where the data root holds its id, or that nothing tells. A line that was not sent, or that the host
/// did not hand on, as at the daemon's end, reads as one whose outcome is unknown: the next step is the same.
fn settled(answer: Result<Value, Failure>, id: &str) -> Result<(), Unstored> {
    let reason = (answer.as_ref().ok()).and_then(|answer| Some(rejection(answer)?.1));
    let is_held = matches!(reason, Some("already_exists" | "operation_key_reused"));
    let is_elsewhere = matches!(reason, Some("already_exists" | "not_found"));
    let is_unsent = matches!(&answer, Err(Failure::NoEffect(code)) if code != INVALID_PARAMS);
    outcome_of(answer, id).map_err(|error| {
        let said = match error {
            _ if is_held => HELD.to_owned(),
            SeedError::Rejected(words) if !is_unsent => format!("the daemon refused it ({words})"),
            SeedError::Refused(refusal) => format!("the daemon refused it ({})", word(&refusal)),
            SeedError::Rejected(words) | SeedError::Unknown(words) => {
                format!("its outcome is unknown ({words}), so run the same command again")
            }
        };
        Unstored(said, is_elsewhere)
    })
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
            assert_eq!(settled(answer, "id"), Err(Unstored(said, false)));
        }
    }
}
