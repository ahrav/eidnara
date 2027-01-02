//! The import of an exported workspace's memory for an operator: the lines of the file that the module `memory_file`
//! states are sent to the daemon in runs, each as one `kernel.project.import`, which compares a run with what the workspace
//! or the existing project of a Bind holds and stores each line, and each retirement behind one, that the operator's words
//! carry and that is missing there, as one commit. It is no operation of the contract. `docs/host-wire-protocol.md`
//! states the order in Section 7.26.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Read as _};
use std::ops::Range;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use portable_contract::Refusal;
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::delete::{PRODUCER, Words, open_for, operator_bind, refused_with};
use crate::export::{MOST_BYTES, MOST_FILES, UNRECOGNIZED, numbered};
use crate::find::said;
use crate::identity::{Identity, principal_term, shared_scope, tagged_digest};
use crate::memory_file::{ANOTHER_FORM, Revision, RevisionState, is_line, list_of, read};
use crate::route::{Failure, INVALID_PARAMS, Route};
use crate::seed::{
    SOURCE_KIND, SeedError, SeedMemory, decision, outcome_of, rejection, request_digest, worded,
};
use crate::{AVAILABLE, GatewayConfig, word};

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

const ANOTHER_TEXT: &str = "the workspace holds a memory of the file with another text";
const ANOTHER_PERSON: &str = "the workspace keeps a memory of the file for another person";
const ANOTHER_HISTORY: &str = "the workspace holds a memory of the file with another history";
/// Why a line is not stored whose id the workspace does not show and the data root holds, or held until an erase.
const HELD: &str = "this data root already holds that memory's id, in another workspace or in a record that is hidden here";

/// The most bytes of lines and names that one order holds, which leaves the rest of a request's 1 MiB to its other members.
const RUN_BYTES: usize = 1_000_000;

/// One import. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceImport {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project, held to what
    /// [`MemoryOrder::directory`](crate::MemoryOrder::directory) is.
    pub directory: Option<String>,
    /// Who orders the import, in 1 to 512 bytes; the daemon's log names it with each commit.
    pub operator: String,
    /// The file that an export wrote.
    pub from: PathBuf,
    /// The persons whose memories come along: the name of each where the file was written, once, and the name that the
    /// person has here. Two names can become one.
    pub principals: Vec<(String, String)>,
    /// Whether a line of the workspace's memories that the workspace does not show, and whose author the daemon would
    /// store for a named person, is stored with no author where no pair of `principals` names that person, or refused.
    pub drops_unnamed_authors: bool,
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

/// A line of an order that is to be stored, or the retirement of the record that it is the last line of.
struct Missing<'a> {
    /// The line's place in the order, from 0.
    number: usize,
    row: &'a Revision,
    retires: bool,
    /// The strictest class of the line and of the ones ahead of it in its record, in the file and here: the store takes no
    /// correction of a lower class than the revision that it changes.
    class: &'a str,
    /// The person whose name the daemon stores with it; `None` for a commit in nobody's name.
    writer: Option<&'a str>,
}

/// The operator's line for an import that `reason` refuses ahead of its first write.
fn because(reason: &str) -> String {
    format!("import refused: {reason}; nothing was written")
}

/// The bytes of `from`, cut behind the first one that no export writes.
fn bounded(from: File) -> io::Result<Vec<u8>> {
    let mut file = Vec::new();
    from.take(MOST_BYTES + 1).read_to_end(&mut file)?;
    Ok(file)
}

/// The file of a set at `from`, where it is a regular file: the open waits for no writer of a FIFO, and what it opened
/// is asked for its kind.
fn part(from: &Path) -> io::Result<File> {
    let mut open = OpenOptions::new();
    let file = open.read(true).custom_flags(libc::O_NONBLOCK).open(from)?;
    let is_file = file.metadata()?.is_file();
    is_file
        .then_some(file)
        .ok_or_else(|| io::ErrorKind::InvalidInput.into())
}

impl WorkspaceImport {
    /// Reads the file and sends its lines to the daemon over a route of its own that names nobody, in runs that a request
    /// holds. The daemon compares each run with what the workspace holds and stores each line that is missing there, in
    /// the file's order and under the name that `principals` gives its author. Lines of more than one run are each first
    /// sent to be compared alone, so that what the comparison refuses is refused ahead of the first write. Where the file
    /// was written from another workspace, each of its ids is first given anew for the one that receives it.
    /// The error is the operator's line for every other end, and it says that nothing was written or how many lines are
    /// stored. The same import sent again goes on with what is missing, unless the store masked a text at its write that the
    /// file holds unmasked. A record that the workspace hides, as behind a mark of its reader, is sent again too, and is
    /// answered from its receipt where this import names each person that the one which stored it named, by the same names.
    /// A record that no import stored has no receipt: one that stood here ahead of the first import is passed over while the
    /// workspace shows it, and once it is hidden the same import stops at its line on every run, with nothing of it written.
    /// The connection is as a [`seed`](crate::seed) call's. Where the file is the list of an export of several files, the
    /// lines are those of all of them in the list's order, each file read as one alone is and held to the list's digest.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Imported, String> {
        let unread = |_| refused_with(ACT, "file_not_read");
        let mut files = vec![File::open(&self.from).and_then(bounded).map_err(unread)?];
        let is_list = |list: &Vec<String>| (1..=MOST_FILES).contains(&list.len());
        // No list of an export names one file twice: its files hold no line alike.
        let is_set = |list: &Vec<String>| HashSet::<&String>::from_iter(list).len() == list.len();
        if let Some(digests) = list_of(&files[0]).filter(is_list).filter(is_set) {
            files.clear();
            for (nth, digest) in (1..).zip(&digests) {
                let file = part(&numbered(&self.from, nth)).and_then(bounded).ok();
                let named = file.filter(|file| format!("{:x}", Sha256::digest(file)) == *digest);
                files.push(named.ok_or_else(|| {
                    let count = digests.len();
                    because(&format!(
                        "file {nth} of {count} is missing or is not the one that the list names"
                    ))
                })?);
            }
        }
        let (mut from, mut rows) = (None, Vec::new());
        for file in &files {
            let (of, lines) = read(file).map_err(because)?;
            if from.replace(of).is_some_and(|from| from != of) {
                return Err(because("the list's files are of more than one workspace"));
            }
            rows.extend(lines);
        }
        // One file holds neither id of a line twice, and neither do the files of one list.
        let (mut ids, mut seconds) = (HashSet::new(), HashSet::new());
        if !rows.iter().all(|row| {
            ids.insert(row.object_id.as_str()) && seconds.insert(row.decision_id.as_str())
        }) {
            return Err(because(ANOTHER_FORM));
        }
        let from = from.unwrap_or_default().to_owned();
        drop(files);
        let directory = self.directory.as_deref();
        let mut people = People::new();
        for (old, new) in &self.principals {
            // A name is one that a route takes for its person.
            let mut bind = operator_bind(CAUSE, &self.workspace, directory);
            bind.principal.clone_from(new);
            if Identity::named(&bind).is_err() || people.insert(principal_term(old), new).is_some()
            {
                return Err(refused_with(ACT, &word(&Refusal::MalformedRequest)));
            }
        }
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        let here = shared_scope(route.project_root());
        if from != here {
            rows.iter_mut().for_each(|row| anew(row, &here));
        }
        // A run of lines can end within a record. So each line goes with the strictest class of the lines ahead of it in
        // its record, of which `sensitive` is the greater word: the store takes no correction of a lower class.
        let mut raised = HashSet::new();
        for row in &mut rows {
            if (row.replaces.as_ref()).is_some_and(|before| raised.contains(before)) {
                row.sensitivity = "sensitive".to_owned();
            }
            if row.sensitivity == "sensitive" {
                raised.insert(row.object_id.clone());
            }
        }
        // The file's first line is its head. A line kept for a person whom nobody names is left behind.
        let lines: Vec<(usize, &Revision)> = (2..).zip(&rows).collect();
        let carried: Vec<(usize, &Revision)> = (lines.iter().copied())
            .filter(|(_, row)| !is_left(&people, row))
            .collect();
        let sent = self.send_on(&route, &lines, &people).await;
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

    /// Sends the file's `lines` in runs, and counts those that stand with no author behind it though the file gives them
    /// one.
    async fn send_on(
        &self,
        route: &Route,
        lines: &[(usize, &Revision)],
        people: &People<'_>,
    ) -> Result<usize, String> {
        let names = json!(people);
        // Of a line that is left behind the daemon reads the ids, the state and the two terms, so its texts stay here.
        let sent = |row: &Revision| {
            let mut line = json!(row);
            if is_left(people, row) {
                (line["summary"], line["rationale"]) = (json!(""), json!(""));
                line["category"] = json!("-");
            }
            line
        };
        // A run holds whole lines in the file's order, as many as its bytes take, and one at the least. A file of no
        // line is one run of none: the daemon says of it what it says of any, as that the workspace is archived.
        let most = RUN_BYTES.saturating_sub(names.to_string().len());
        let (mut runs, mut start, mut held): (Vec<Range<usize>>, _, _) = (Vec::new(), 0, 0);
        for (at, (_, row)) in lines.iter().enumerate() {
            let bytes = sent(row).to_string().len() + 1;
            if held > 0 && held + bytes > most {
                runs.push(start..at);
                (start, held) = (at, 0);
            }
            held += bytes;
        }
        runs.push(start..lines.len());
        // The daemon reads the project's rows for each run and stores a run's lines one by one: it has an hour for that.
        let hour = std::time::Duration::from_secs(60 * 60);
        let order = |run: &Range<usize>, check: bool| {
            let mut body = route.body("kernel.project.import");
            let rows: Vec<Value> = lines[run.clone()]
                .iter()
                .map(|(_, row)| sent(row))
                .collect();
            body["operator_id"] = json!(self.operator);
            (body["lines"], body["people"]) = (json!(rows), names.clone());
            body["drops_unnamed_authors"] = json!(self.drops_unnamed_authors);
            body["check"] = json!(check);
            async move { answered(route.request_in(&body, hour).await) }
        };
        // A refusal names its lines by their places in its run.
        let placed = |run: &Range<usize>, mut unlike: Unlike| {
            (unlike.lines.iter_mut()).for_each(|line| *line += run.start);
            unlike
        };
        let unliked =
            |unlike: &Unlike| unliked(unlike, lines).ok_or_else(|| refused_with(ACT, UNRECOGNIZED));
        // Ahead of the first write each run is compared alone. A refusal of a later run's lines comes ahead of one for a
        // text that is too long, and that ahead of the authors whom nobody names, as where one run holds all lines.
        let (mut long, mut unnamed) = (None, Vec::new());
        for run in runs.iter().filter(|_| runs.len() > 1) {
            let compared = order(run, true).await;
            let compared =
                compared.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| {
                    refused_with(ACT, &worded(&code))
                })?;
            match compared.refused.map(|unlike| placed(run, unlike)) {
                Some(unlike) if unlike.reason == UNNAMED => unnamed.extend(unlike.lines),
                Some(unlike) if unlike.reason == LONG => long = Some(unlike),
                Some(unlike) => return Err(because(&unliked(&unlike)?)),
                None => {}
            }
        }
        let unnamed = Some(unlike(UNNAMED, unnamed)).filter(|unlike| !unlike.lines.is_empty());
        if let Some(unlike) = long.or(unnamed) {
            return Err(because(&unliked(&unlike)?));
        }
        let stopped = |number: usize, said: &str, stored: usize| {
            format!(
                "import stopped at line {number}: {said}; {stored} lines are known to be stored"
            )
        };
        let (mut stored, mut dropped) = (None, 0);
        for run in &runs {
            let first = lines.get(run.start).map_or(2, |(number, _)| *number);
            let applied = order(run, false).await;
            let applied = applied.map_err(|failure| match (failure, stored) {
                // No order has stored a line, and the daemon did not take this one.
                (Failure::NoEffect(code), None) => refused_with(ACT, &worded(&code)),
                (failure, stored) => {
                    let Unstored(said, _) = settled(Err(failure), "").expect_err("a failure");
                    stopped(first, &said, stored.unwrap_or(0))
                }
            })?;
            if let Some(unlike) = applied.refused {
                // Behind a run that was stored, the comparison refuses what it took ahead of the first write.
                let changed =
                    "the workspace changed since it was compared, so run the same command again";
                return Err(match stored {
                    Some(stored) => stopped(first, changed, stored),
                    None => because(&unliked(&placed(run, unlike))?),
                });
            }
            let stand = stored.unwrap_or(0) + applied.stored;
            (stored, dropped) = (Some(stand), dropped + applied.authors_dropped);
            if let Some(Stopped { line, answer }) = applied.stopped {
                // An answer that names no line of the run, or the commit of a line that is stored, tells nothing.
                let named = lines[run.clone()].get(line);
                let unknown = || settled(Err(Failure::Unknown(UNRECOGNIZED.to_owned())), "");
                let sent = named.map_or(Ok(()), |(_, row)| settled(Ok(answer), &row.object_id));
                let Unstored(said, _) = sent.and_then(|()| unknown()).expect_err("no answer");
                return Err(stopped(named.map_or(first, |line| line.0), &said, stand));
            }
        }
        Ok(dropped)
    }
}

/// What the daemon answers an order where its state is `available`. A state in which the daemon decided ahead of a write
/// that it takes no line is a call that took no effect, under the state's reason, and every other answer one whose
/// outcome is unknown.
fn answered(answer: Result<Value, Failure>) -> Result<Applied, Failure> {
    let mut answer = answer?;
    if let Some((_, reason)) = rejection(&answer) {
        return Err(Failure::NoEffect(reason.to_owned()));
    }
    let state = answer
        .as_object_mut()
        .and_then(|answer| answer.remove("state"));
    let applied = serde_json::from_value(answer).ok();
    applied
        .filter(|_| state.is_some_and(|state| state["kind"] == AVAILABLE))
        .ok_or_else(|| Failure::Unknown(UNRECOGNIZED.to_owned()))
}

/// Why the comparison of an order refuses it: a word, and the places of the lines that it names, from 0.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unlike {
    pub reason: String,
    pub lines: Vec<usize>,
}

fn unlike(reason: &str, lines: impl IntoIterator<Item = usize>) -> Unlike {
    let (reason, lines) = (reason.to_owned(), lines.into_iter().collect());
    Unlike { reason, lines }
}

/// The words of two refusals that the command gathers over the runs of a file.
const LONG: &str = "too_long";
const UNNAMED: &str = "authors_unnamed";

/// The operator's words for what `unlike` refuses, with the numbers that the file's `lines` have; `None` for a reason, or
/// a place, that this build does not know.
fn unliked(unlike: &Unlike, lines: &[(usize, &Revision)]) -> Option<String> {
    let named: Option<Vec<_>> = unlike.lines.iter().map(|at| lines.get(*at)).collect();
    let named = named?;
    let line = named.first().map(|(number, row)| (number, &row.author));
    Some(match (unlike.reason.as_str(), line) {
        ("another_text", _) => ANOTHER_TEXT.to_owned(),
        ("another_person", _) => ANOTHER_PERSON.to_owned(),
        ("another_history", _) => ANOTHER_HISTORY.to_owned(),
        ("another_form", _) => ANOTHER_FORM.to_owned(),
        ("archived", _) => "the workspace is archived".to_owned(),
        (LONG, _) => "a memory of the file has a longer key, lineage, category, summary or rationale than this build stores".to_owned(),
        ("own_author", Some((number, _))) => format!(
            "line {number} gives a memory kept for one person another author, or none; leave that person's --principal out, which leaves the memory behind"
        ),
        ("another_author", Some((number, _))) => format!(
            "line {number} stands here with another author than this import names for it; give that person the name that the author has here"
        ),
        // What the file says of a line that stands live changes it here: not one whose author this import does not name.
        ("author_unnamed", Some((number, author))) => {
            let way = match author {
                Some(_) => "name the line's author with --principal <old>=<new>",
                None => "the file gives the line no author",
            };
            format!(
                "line {number} would change a memory that has an author here, whom this import does not name; {way}"
            )
        }
        (UNNAMED, Some(_)) => {
            let authors = named.iter().filter_map(|(_, row)| row.author.as_deref());
            let (lines, persons) = (named.len(), BTreeSet::from_iter(authors).len());
            format!(
                "the file gives memories of the workspace authors whom no --principal names (lines that the workspace does not show: {lines}, persons: {persons}); name each person with --principal <old>=<new>, by the new name of an earlier import where one named that person: each line that this run stores then keeps its author, and one that an earlier import stored with no author stays so; --drop-unnamed-authors instead stores each of these lines that is not stored yet with no author for good, and stops at one that an earlier import stored under a name, with the lines ahead of it stored"
            )
        }
        _ => return None,
    })
}

/// The body of `kernel.project.import` beside the members of every request: one order of an import.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportOrder {
    /// Who orders it.
    pub operator_id: String,
    /// Lines of a file in the file's order, each id that of the workspace that receives them.
    pub lines: Vec<Revision>,
    /// The name that each person has in that workspace, by the term that the lines name the person by.
    pub people: HashMap<String, String>,
    /// Whether a line is stored with no author where `people` does not name its author, or the order refused.
    pub drops_unnamed_authors: bool,
    /// Whether the order compares alone, and writes nothing.
    pub check: bool,
}

/// The line at which an order stopped, by its place, and the answer of the commit that did not store it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stopped {
    pub line: usize,
    pub answer: Value,
}

/// What the daemon answers an order, beside its state: why the comparison refused it, with nothing written; or how many
/// of its lines are known to stand behind it, how many of those that the order gives an author stand with none, and the
/// line whose commit it stopped at.
#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Applied {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<Unlike>,
    pub stored: usize,
    pub authors_dropped: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Stopped>,
}

impl ImportOrder {
    /// Compares the order's lines with what the project holds and, unless the order only checks, stores each line that is
    /// missing there, and each retirement behind one, in their order and one commit each. `stands` gives, for the ids
    /// that the lines name, the rows that an export of the project would carry, whoever they are kept for, and the ids
    /// under which a live row with an author stands that it would leave out. `commit` makes the `kernel.commit` of the
    /// given members in the name of the given person, or in nobody's, and answers as that method does. A line kept for a
    /// person whom `people` does not name is left behind.
    ///
    /// # Errors
    ///
    /// What `stands` fails with.
    pub fn apply<E>(
        &self,
        stands: impl FnOnce(&HashSet<&str>) -> Result<(Vec<Revision>, HashSet<String>), E>,
        mut commit: impl FnMut(Option<&str>, Value) -> Value,
    ) -> Result<Applied, E> {
        let refused = |unlike| {
            let refused = Some(unlike);
            Ok(Applied {
                refused,
                ..Applied::default()
            })
        };
        // An order holds neither id of a line twice, as a file holds none twice.
        let (mut ids, mut seconds) = (HashSet::new(), HashSet::new());
        let is_form = self.lines.iter().all(|row| {
            is_line(row)
                && ids.insert(row.object_id.as_str())
                && seconds.insert(row.decision_id.as_str())
        });
        if !is_form {
            return refused(unlike("another_form", []));
        }
        ids.extend(self.lines.iter().filter_map(|row| row.replaces.as_deref()));
        let (held, hidden) = stands(&ids)?;
        let people: People = (self.people.iter())
            .map(|(term, name)| (term.clone(), name.as_str()))
            .collect();
        let lines: Vec<(usize, &Revision)> = self.lines.iter().enumerate().collect();
        let (missing, mut stored, mut dropped) = match compared(&lines, &held, &hidden, &people) {
            Ok(compared) => compared,
            Err(unlike) => return refused(unlike),
        };
        let is_long = |row: &Revision| {
            let texts = [&row.category, &row.summary, &row.rationale];
            row.object_id.len() > ID_BYTES
                || row.lineage.len() > LINEAGE_BYTES
                || texts.iter().any(|text| text.len() > RATIONALE_BYTES)
        };
        if (missing.iter()).any(|line| !line.retires && is_long(line.row)) {
            return refused(unlike(LONG, []));
        }
        // The lines that the file gives an author whom nobody names: the daemon would store them with none.
        let unnamed = (missing.iter())
            .filter(|line| !line.retires && line.writer.is_none() && line.row.author.is_some());
        let unnamed: Vec<usize> = unnamed.map(|line| line.number).collect();
        if !self.drops_unnamed_authors && !unnamed.is_empty() {
            return refused(unlike(UNNAMED, unnamed));
        }
        for line in missing.iter().filter(|_| !self.check) {
            let id = line.row.object_id.as_str();
            let mut commit = |writer| {
                let mut answer = commit(writer, commit_of(line));
                // The correction took the place of the revision ahead of it as the row that this commit inserted.
                if answer["merged"] == json!([id]) {
                    answer["merged"] = json!([]);
                }
                let sent = settled(Ok(answer.clone()), id);
                (answer, sent)
            };
            let (mut answer, mut sent) = commit(line.writer);
            // The daemon keeps the receipts of each person apart, and an earlier run that did not name this author stored
            // the line in nobody's name. Of a file that an export wrote nothing new is stored there: the line's id is
            // taken in nobody's name too, or the revision that it changes is no longer live.
            let is_shared = line.writer.is_some() && line.row.own.is_none();
            if is_shared
                && sent
                    .as_ref()
                    .is_err_and(|Unstored(_, is_elsewhere)| *is_elsewhere)
            {
                (answer, sent) = commit(None);
                dropped += usize::from(sent.is_ok() && !line.retires);
            }
            if sent.is_err() {
                let stopped = Some(Stopped {
                    line: line.number,
                    answer,
                });
                return Ok(Applied {
                    refused: None,
                    stored,
                    authors_dropped: dropped,
                    stopped,
                });
            }
            stored += usize::from(!line.retires);
        }
        Ok(Applied {
            stored,
            authors_dropped: dropped,
            ..Applied::default()
        })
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

/// Whether `row` is kept for a person whom nobody names, and so is left behind.
fn is_left(people: &People<'_>, row: &Revision) -> bool {
    row.own.is_some() && named(people, &row.own).is_none()
}

/// The person in whose name a line, or behind it the retirement of its record, is written; the daemon stores that person
/// as the author: the one whom the line is kept for, and of a line of the workspace its author.
fn writer(row: &Revision) -> &Option<String> {
    if row.own.is_some() {
        &row.own
    } else {
        &row.author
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

/// What of the order's `lines` is missing in what the workspace shows, `held`, how many of them stand there, and how many
/// that the file gives an author stand there with none or are missing and go in nobody's name; or the refusal where it
/// holds one of them with another text, person, author or history, has itself changed the revision that a missing line
/// follows, or would give a line another author than its person or change an authored line with no name for its author.
/// `hidden` holds the ids under which a live row with an author stands that the workspace does not show, as one that a
/// mark hides. A line kept for a person whom nobody names is left behind and counts for nothing, but for that last
/// refusal.
fn compared<'a>(
    lines: &[(usize, &'a Revision)],
    held: &'a [Revision],
    hidden: &HashSet<String>,
    people: &People<'a>,
) -> Result<(Vec<Missing<'a>>, usize, usize), Unlike> {
    let held: HashMap<&str, &Revision> = (held.iter())
        .map(|row| (row.object_id.as_str(), row))
        .collect();
    let is_retired = |row: &Revision| row.state == RevisionState::Retired;
    let (mut missing, mut stand, mut classes, mut dropped) = (Vec::new(), 0, HashMap::new(), 0);
    for &(number, row) in lines {
        let stands = held.get(row.object_id.as_str()).copied();
        let is_authored =
            |held: &Revision| held.state == RevisionState::Live && held.author.is_some();
        let is_changed = row.state != RevisionState::Live
            && (stands.is_some_and(is_authored) || hidden.contains(&row.object_id));
        if is_left(people, row) {
            if is_changed && named(people, &row.author).is_none() {
                return Err(unlike("author_unnamed", [number]));
            }
            continue;
        }
        if stands.is_some_and(|stands| told(stands) != told(row)) {
            return Err(unlike("another_text", []));
        }
        let own = named(people, &row.own).map(principal_term);
        if stands.is_some_and(|stands| stands.own != own) {
            return Err(unlike("another_person", []));
        }
        // A line kept for one person is stored in that person's name, and a line that stands keeps the author that it has.
        if stands.is_none() && row.own.is_some() && row.author != row.own {
            return Err(unlike("own_author", [number]));
        }
        let author = named(people, &row.author).map(principal_term);
        let stood = stands.and_then(|stands| stands.author.as_ref());
        if author.is_some() && stood.is_some() && author.as_ref() != stood {
            return Err(unlike("another_author", [number]));
        }
        if stands.is_some_and(|stands| history(stands) != history(row)) {
            return Err(unlike("another_history", []));
        }
        let retires = is_retired(row) && !stands.is_some_and(is_retired);
        // The revision that the line's first write changes, where the workspace shows it.
        let changed = match stands {
            Some(stands) => retires.then_some(stands),
            None => (row.replaces.as_deref()).and_then(|id| held.get(id).copied()),
        };
        if changed.is_some_and(|changed| changed.state != RevisionState::Live) {
            return Err(unlike("another_text", []));
        }
        if is_changed && author.is_none() {
            return Err(unlike("author_unnamed", [number]));
        }
        // Of the two words, `sensitive` is the greater one. The revision ahead can stand in an earlier order.
        let before = (row.replaces.as_deref()).and_then(|before| {
            let stored = || Some(held.get(before)?.sensitivity.as_str());
            classes.get(before).copied().or_else(stored)
        });
        let here = stands.map(|stands| stands.sensitivity.as_str());
        let class = (before.into_iter().chain(here)).fold(row.sensitivity.as_str(), Ord::max);
        classes.insert(row.object_id.as_str(), class);
        let act = |is_retirement| Missing {
            number,
            row,
            retires: is_retirement,
            class,
            writer: named(people, writer(row)),
        };
        match stands {
            Some(_) => stand += 1,
            None => missing.push(act(false)),
        }
        // The author behind the import: the one that stands, or the person in whose name the line goes.
        let behind = stands.map_or(act(false).writer, |stands| stands.author.as_deref());
        dropped += usize::from(row.author.is_some() && behind.is_none());
        if retires {
            missing.push(act(true));
        }
    }
    Ok((missing, stand, dropped))
}

/// Why a line that was sent is not stored, in the operator's words, and whether a commit in nobody's name can hold the
/// receipt that the line's own does not.
#[derive(Debug, PartialEq)]
struct Unstored(String, bool);

/// The members of the `kernel.commit` that stores one line, or the retirement behind it. Each has an operation key of
/// its own that is made from the line's id, so one that was made before is answered from its receipt. A correction is
/// inserted and then takes the place
/// of the revision that it changes, in one commit: a `supersede_decision` alone would join that revision to a memory that
/// stands under the correction's id already, and the insert refuses such an id.
fn commit_of(line: &Missing<'_>) -> Value {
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
    let operations = Value::Array(operations);
    json!({
        "intent": {
            "producer": PRODUCER,
            "operation_key": format!("import-{key}"),
            "request_digest": request_digest("operator", source_kind, &operations),
            "actor": "operator",
            "cause": CAUSE,
        },
        "tokens": [],
        "operations": operations,
        "source_kind": source_kind,
    })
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
