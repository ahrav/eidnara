//! The export of one archived workspace's memory for an operator: one `kernel.project.export` for the workspace or the
//! existing project that a Bind names, and the file that holds its answer; behind `over`, or where the operator names
//! persons, the pages of `kernel.project.export_page`, for each person too, and the files that hold them. An export of
//! the whole workspace reads the pages of `host.project.export_page`. It is no operation of the contract.
//! `docs/host-wire-protocol.md` states the three in Sections 7.23, 7.25 and 7.26, and the module `memory_file` the
//! file's form.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::delete::{Words, archived, close_named, open_for, open_named, refused_with};
use crate::identity::{new_handle, shared_scope};
use crate::memory_file::{Revision, RevisionState, listed, written};
use crate::route::{Failure, Route};
use crate::seed::worded;
use crate::{AVAILABLE, GatewayConfig};

const WORDS: Words = ("export", "workspace_export", ["write", " to a file"]);

/// The most revisions that the daemon answers in one page, and the most MiB of them.
pub const EXPORT_BOUNDS: [usize; 2] = [8_192, 8];

/// The bytes of the longest file that an export writes: a page of revisions, and under 256 for the two lines around them.
pub(crate) const MOST_BYTES: u64 = (EXPORT_BOUNDS[1] as u64) << 20 | 256;

/// The most files that one export writes beside its list, and that an import reads by one.
pub(crate) const MOST_FILES: usize = 512;

/// How often an export or an import reads a workspace from its first page, and the reason of the daemon's answer to a
/// page of another state of the memory than the pages ahead of it, behind which they read it again.
const BEGINNINGS: usize = 4;
const MOVED: &str = "known_as_of_advanced";

/// One export. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceExport {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project, held to what
    /// [`MemoryOrder::directory`](crate::MemoryOrder::directory) is.
    pub directory: Option<String>,
    /// The persons whose own memories go into the file beside the workspace's, and with `None` all whom the workspace
    /// holds any for. The daemon answers a memory that is kept for one person on a route that names the person alone,
    /// so a file for the persons named neither holds nor counts one of any other.
    pub principals: Option<BTreeSet<String>>,
    /// The place of the file.
    pub to: PathBuf,
}

/// How many records an export leaves out, by the reason: the member `left_out` of the daemon's answer and of the
/// operator's line, with the members in the line's order.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftOut {
    pub hidden: u64,
    pub disputed: u64,
    pub stale: u64,
    pub erased: u64,
    pub joined: u64,
    pub daemon_written: u64,
}

impl LeftOut {
    fn counts(&mut self) -> [&mut u64; 6] {
        let Self {
            hidden,
            disputed,
            stale,
            erased,
            joined,
            daemon_written,
        } = self;
        [hidden, disputed, stale, erased, joined, daemon_written]
    }
}

/// What an export wrote and left out, with the members of the operator's line in their order.
#[derive(Serialize)]
pub struct Exported {
    records: usize,
    revisions: usize,
    retired: usize,
    kept_for_one_person: usize,
    left_out: LeftOut,
    /// For how many persons the file holds a memory of their own, which the line does not say.
    #[serde(skip)]
    pub persons: usize,
    /// How many files stand beside the list, where the memory is more than one file holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    files: Option<usize>,
    state: &'static str,
}

fn refused(word: &str) -> String {
    refused_with(WORDS.0, word)
}

/// The operator's line for an export that ends with `word` once its file was begun: `taken` says whether each name of the
/// file is gone.
fn ended(word: &str, taken: bool) -> String {
    if taken {
        return refused(word);
    }
    format!(
        "export refused with {word}; a file of this export may remain at the place that --to names or beside it: delete it"
    )
}

impl WorkspaceExport {
    /// Reads the workspace's memory over a route of its own and one for each person beside it, or whole, makes the
    /// file, readable by its owner alone, and hands `tell` the operator's JSON line behind it. The error is the
    /// operator's line for every other end, `tell`'s failure among them, and then this call takes its file back, or the
    /// line says that one may remain. The connection is as a [`seed`](crate::seed) call's. A memory that one file does
    /// not hold is read in pages and written as files of whole records at the place's name with `.1`, `.2` and so on
    /// behind it, and a list of them at the place, last.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(
        &self,
        config: &GatewayConfig,
        tell: impl FnOnce(&Exported) -> io::Result<()>,
    ) -> Result<(), String> {
        let directory = self.directory.as_deref();
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        // The one answer that can hold all of it is of nobody's route.
        let page = match &self.principals {
            Some(named) if named.is_empty() => Some(page_of(&route).await),
            _ => None,
        };
        let workspace = shared_scope(route.project_root());
        let is_over = |page: &_| {
            matches!(
                page,
                Ok(Page {
                    is_archived: true,
                    held: Err(_)
                })
            )
        };
        let page = page.filter(|page| !is_over(page));
        // The links below decide; this look saves the reading of every page where a file stands at the place already.
        let pages = match page.is_none() && fs::symlink_metadata(&self.to).is_err() {
            true => Some(self.pages(config, &route).await),
            false => None,
        };
        route.close().await;
        let Some(pages) = pages else {
            let page = page.ok_or("the file exists; nothing was written")?;
            let (file, line) = held(&workspace, page.map_err(|word| refused(&word))?)?;
            let placed = place(file.as_bytes(), &self.to)?;
            return tell(&line).map_err(|_| ended("line_not_printed", withdraw(&placed, &self.to)));
        };
        let changed = "the workspace changed while it was read; nothing was written; run the command again when nothing is changed there";
        let pages = pages.map_err(|word| refused(&word))?.ok_or(changed)?;
        if !pages.is_archived {
            return Err("archive the workspace first; nothing was written".to_owned());
        }
        let mut line = told(&pages.rows, pages.left_out);
        let parts = parted(pages.rows)?;
        if let [only] = &parts[..] {
            // What one file holds behind all, as where the memory shrank since the first answer, goes as one file.
            let placed = place(written(&workspace, only).as_bytes(), &self.to)?;
            return tell(&line).map_err(|_| ended("line_not_printed", withdraw(&placed, &self.to)));
        }
        let (mut placed, mut digests) = (Vec::new(), Vec::new());
        // What was placed last is taken back first: the list, so that none stands without its files.
        let back = |placed: &[(File, PathBuf)]| {
            let taken = |all, (file, to): &(File, PathBuf)| withdraw(file, to) && all;
            placed.iter().rev().fold(true, taken)
        };
        for (nth, rows) in (1..).zip(parts) {
            let (file, to) = (written(&workspace, &rows), numbered(&self.to, nth));
            digests.push(format!("{:x}", Sha256::digest(&file)));
            match place(file.as_bytes(), &to) {
                Ok(file) => placed.push((file, to)),
                Err(said) if back(&placed) => return Err(said),
                Err(_) => return Err(ended("file_not_written", false)),
            }
        }
        line.files = Some(digests.len());
        match place(listed(&pages.snapshot, &digests).as_bytes(), &self.to) {
            Ok(file) => placed.push((file, self.to.clone())),
            Err(said) if back(&placed) => return Err(said),
            Err(_) => return Err(ended("file_not_written", false)),
        }
        tell(&line).map_err(|_| ended("line_not_printed", back(&placed)))
    }

    /// The pages of the whole workspace, or those of `route`, which names nobody, as [`pages_of`] reads them, with the
    /// records of each person that the export names among its own. Each person's pages are read on a route of its own,
    /// and the workspace may be restored meanwhile, and an erase passes under an archive too: so the state of the
    /// first, its archive among it, is asked once more behind the last. `None` where it is another one, or a person's
    /// pages hold the workspace's own records unlike.
    async fn pages(&self, config: &GatewayConfig, route: &Route) -> Result<Option<Paged>, String> {
        let Some(principals) = &self.principals else {
            return pages_of(route, Whose::Everyones, |_| true, false).await;
        };
        let Some(mut shared) = pages_of(route, Whose::Routes, |_| true, false).await? else {
            return Ok(None);
        };
        if principals.is_empty() || !shared.is_archived {
            return Ok(Some(shared));
        }
        let bound = (WORDS.1, &*self.workspace, self.directory.as_deref());
        let mut persons = Persons {
            own: Vec::new(),
            left_out: shared.left_out.clone(),
        };
        let mut states = Sha256::new_with_prefix(&shared.snapshot);
        for name in principals {
            let named = open_named(config, route, bound, [&**name]).await?;
            let theirs = pages_of(&named[&**name], Whose::Routes, |_| true, false).await;
            close_named(config, named).await;
            let Some(theirs) = theirs? else {
                return Ok(None);
            };
            states.update(&theirs.snapshot);
            if persons.take(&shared, theirs).is_none() {
                return Ok(None);
            }
        }
        if page_behind(route, Whose::Routes, "", "").await?.snapshot != shared.snapshot {
            return Ok(None);
        }
        // The files are of all these states, and the list names them by one digest.
        shared.snapshot = format!("{:x}", states.finalize());
        shared.rows = persons.among(shared.rows);
        shared.left_out = persons.left_out;
        Ok(Some(shared))
    }
}

/// The persons' own records of one export, each row by how many of the workspace's own stand ahead of it on the person's
/// pages, and what the export leaves out.
struct Persons {
    own: Vec<(usize, Revision)>,
    left_out: LeftOut,
}

impl Persons {
    /// Takes one person's own records from that person's pages, which hold the workspace's `shared` too. `None` where they
    /// hold other records of the workspace, or leave out fewer.
    fn take(&mut self, shared: &Paged, mut theirs: Paged) -> Option<()> {
        let mut ahead = 0;
        for row in theirs.rows {
            if row.own.is_some() {
                self.own.push((ahead, row));
            } else if shared.rows.get(ahead) == Some(&row) {
                ahead += 1;
            } else {
                return None;
            }
        }
        let mut alone = shared.left_out.clone();
        let theirs = theirs.left_out.counts().into_iter().zip(alone.counts());
        for (count, (theirs, alone)) in self.left_out.counts().into_iter().zip(theirs) {
            *count += theirs.checked_sub(*alone)?;
        }
        (ahead == shared.rows.len()).then_some(())
    }

    /// The workspace's own records with those of the persons, each ahead of the one that stands behind it on the person's pages.
    fn among(&mut self, shared: Vec<Revision>) -> Vec<Revision> {
        let mut own = std::mem::take(&mut self.own);
        own.sort_by_key(|(ahead, _)| *ahead);
        let mut rows = Vec::with_capacity(shared.len() + own.len());
        let mut own = own.into_iter().peekable();
        for (at, row) in shared.into_iter().enumerate() {
            while let Some((_, own)) = own.next_if(|(ahead, _)| *ahead <= at) {
                rows.push(own);
            }
            rows.push(row);
        }
        rows.extend(own.map(|(_, row)| row));
        rows
    }
}

/// The name of the `nth` file of an export to `to`, or of an import from it.
pub(crate) fn numbered(to: &Path, nth: usize) -> PathBuf {
    let mut name = to.as_os_str().to_owned();
    name.push(format!(".{nth}"));
    name.into()
}

/// `rows` as the revisions of the files of one export, each file with whole records, within [`EXPORT_BOUNDS`] and in
/// the rows' order: a record goes into the file in hand while that one stays within the bounds, and else opens the
/// next. A reader of the form refuses a file that holds a part of a record, so a record past the bounds has no file.
fn parted(rows: Vec<Revision>) -> Result<Vec<Vec<Revision>>, String> {
    let [most, mebibytes] = EXPORT_BOUNDS;
    // The record of each revision, and each record's revisions and their bytes as a page counts them.
    let (mut of, mut records) = (HashMap::new(), Vec::new());
    let mut weights: Vec<(usize, usize)> = Vec::new();
    for row in &rows {
        let before = row.replaces.as_deref().and_then(|before| of.get(before));
        let record = *before.unwrap_or(&weights.len());
        of.insert(row.object_id.as_str(), record);
        weights.resize(weights.len().max(record + 1), (0, 0));
        let line = serde_json::to_string(row).map_or(usize::MAX >> 1, |line| line.len() + 1);
        weights[record] = (
            weights[record].0 + 1,
            weights[record].1.saturating_add(line),
        );
        records.push(record);
    }
    let (mut files, mut held) = (vec![0], (0, 1));
    for &(lines, bytes) in &weights {
        if lines > most || bytes >= mebibytes << 20 {
            return Err(format!(
                "a memory of the workspace is longer than one file carries ({most} revisions or {mebibytes} MiB of them); nothing was written"
            ));
        }
        let last = files[files.len() - 1];
        let is_full = held.0 + lines > most || held.1 + bytes > mebibytes << 20;
        held = if is_full {
            (lines, 1 + bytes)
        } else {
            (held.0 + lines, held.1 + bytes)
        };
        files.push(last + usize::from(is_full));
    }
    let count = files[files.len() - 1] + 1;
    if count > MOST_FILES {
        return Err(format!(
            "the workspace's memory is more than the {MOST_FILES} files that one import takes; nothing was written"
        ));
    }
    let mut parts: Vec<Vec<Revision>> = (0..count).map(|_| Vec::new()).collect();
    for (row, record) in rows.into_iter().zip(records) {
        parts[files[record + 1]].push(row);
    }
    Ok(parts)
}

/// What the daemon answers of a route's memory.
pub(crate) struct Page {
    pub is_archived: bool,
    /// The revisions and the count of the records left out, or the bound of a page that they pass.
    pub held: Result<(Vec<Revision>, LeftOut), String>,
}

/// The daemon judges the whole memory for each answer and gives that read an hour, and so does this.
const HOUR: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// `answer` where it is `available`, and whether it says that the workspace is archived, or the word for why there is
/// none.
fn available(answer: Result<Value, Failure>) -> Result<(Value, bool), String> {
    let answer =
        answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| worded(&code))?;
    let state = &answer["state"];
    let archive = archived(&answer["archive"]).filter(|_| state["kind"] == AVAILABLE);
    let Some(archive) = archive else {
        let reason = state["reason"].as_str().unwrap_or(UNRECOGNIZED);
        return Err(worded(reason));
    };
    let is_archived = archive.is_some();
    Ok((answer, is_archived))
}

/// The page of `route`'s memory, or the word for why there is none.
pub(crate) async fn page_of(route: &Route) -> Result<Page, String> {
    let body = route.body("kernel.project.export");
    let (mut answer, is_archived) = available(route.request_in(&body, HOUR).await)?;
    let [rows, mebibytes] = EXPORT_BOUNDS;
    let held = match answer["over"].as_str() {
        Some("rows") => Err(format!("{rows} revisions")),
        Some("bytes") => Err(format!("{mebibytes} MiB of revisions")),
        _ => {
            let rows = serde_json::from_value(answer["rows"].take());
            let left_out = serde_json::from_value(answer["left_out"].take());
            let (Ok(rows), Ok(left_out)) = (rows, left_out) else {
                return Err(UNRECOGNIZED.to_owned());
            };
            Ok((rows, left_out))
        }
    };
    Ok(Page { is_archived, held })
}

/// One page of `kernel.project.export_page`, or the rows of all pages of one state with what the last one says.
pub(crate) struct Paged {
    pub is_archived: bool,
    pub rows: Vec<Revision>,
    left_out: LeftOut,
    /// The row behind which the next page begins, on each page but the last, and the name of the state that all are of.
    next: Option<String>,
    snapshot: String,
}

/// Whose records a read of a route's project takes: those that the route reads, or every person's.
#[derive(Clone, Copy)]
pub(crate) enum Whose {
    Routes,
    Everyones,
}

/// The page of the memory of `route`'s project behind the row `after` and of the state `of`, the first page where both
/// are empty, or the word for why there is none.
async fn page_behind(route: &Route, whose: Whose, after: &str, of: &str) -> Result<Paged, String> {
    let answer = match whose {
        Whose::Everyones => route.whole_page_in(after, of, HOUR).await,
        Whose::Routes => {
            let mut body = route.body("kernel.project.export_page");
            (body["after"], body["snapshot"]) = (json!(after), json!(of));
            route.request_in(&body, HOUR).await
        }
    };
    let (mut answer, is_archived) = available(answer)?;
    let rows: Result<Vec<Revision>, _> = serde_json::from_value(answer["rows"].take());
    let left_out = serde_json::from_value(answer["left_out"].take());
    let snapshot = answer["snapshot"].as_str().filter(|of| !of.is_empty());
    let (Ok(rows), Ok(left_out), Some(snapshot)) = (rows, left_out, snapshot) else {
        return Err(UNRECOGNIZED.to_owned());
    };
    // A page that goes on names its own last row, and a later page is of the state that was asked and holds a row, the
    // last of them another than the one that it was asked behind.
    let last = rows.last().map(|row| row.object_id.as_str());
    let next = match answer.get("next").map(Value::as_str) {
        Some(next) if next.is_none() || next != last => return Err(UNRECOGNIZED.to_owned()),
        next => next.flatten().map(str::to_owned),
    };
    if !of.is_empty() && (of != snapshot || last.is_none_or(|last| last == after)) {
        return Err(UNRECOGNIZED.to_owned());
    }
    let snapshot = snapshot.to_owned();
    Ok(Paged {
        is_archived,
        rows,
        left_out,
        next,
        snapshot,
    })
}

/// The rows that `keeps` keeps of every page of the memory of `route`'s project, each page asked behind the last row of
/// the one ahead of it and under its `snapshot`, so all are of one state. Where the memory changes between two pages
/// the read begins again; `None` says that it changed behind each beginning. A caller that lacks a page has no part of
/// the others. A memory whose first page says that it is archived, or is not, as `until` has it, is read no further.
pub(crate) async fn pages_of(
    route: &Route,
    whose: Whose,
    keeps: impl Fn(&Revision) -> bool,
    until: bool,
) -> Result<Option<Paged>, String> {
    'anew: for _ in 0..BEGINNINGS {
        let mut page = page_behind(route, whose, "", "").await?;
        let (mut rows, mut seen) = (Vec::new(), HashSet::new());
        loop {
            // The rows carry no place in the export's order, so a row behind the pages ahead is one that none of them
            // held: pages neither overlap nor turn back.
            if !(page.rows.iter()).all(|row| seen.insert(row.object_id.clone())) {
                return Err(UNRECOGNIZED.to_owned());
            }
            rows.extend(page.rows.drain(..).filter(&keeps));
            let Some(next) = page.next.take().filter(|_| page.is_archived != until) else {
                page.rows = rows;
                return Ok(Some(page));
            };
            page = match page_behind(route, whose, &next, &page.snapshot).await {
                Err(word) if word == MOVED => continue 'anew,
                page => page?,
            };
        }
    }
    Ok(None)
}

const UNRECOGNIZED: &str = "unrecognized_answer";

/// The file and the operator's line for the page of the archived workspace that the term `workspace` names.
fn held(workspace: &str, page: Page) -> Result<(String, Exported), String> {
    if !page.is_archived {
        return Err("archive the workspace first; nothing was written".to_owned());
    }
    let (rows, left_out) = page.held.map_err(|most| {
        format!(
            "the workspace holds more than one export can carry ({most} at most); nothing was written"
        )
    })?;
    Ok((written(workspace, &rows), told(&rows, left_out)))
}

/// The operator's line for the revisions `rows` and the count of the records left out.
fn told(rows: &[Revision], left_out: LeftOut) -> Exported {
    let firsts = || rows.iter().filter(|row| row.replaces.is_none());
    let retired = rows
        .iter()
        .filter(|row| row.state == RevisionState::Retired);
    let persons: HashSet<&String> = rows.iter().filter_map(|row| row.own.as_ref()).collect();
    Exported {
        records: firsts().count(),
        revisions: rows.len(),
        retired: retired.count(),
        kept_for_one_person: firsts().filter(|row| row.own.is_some()).count(),
        left_out,
        persons: persons.len(),
        files: None,
        state: "written",
    }
}

/// Puts `file` at `to` once it is whole on the disk, under a name of its own beside it until then, and gives the file
/// back. A link takes the place and no rename, so a file or a link that stands there is never replaced. The mode is set
/// ahead of the first byte, since a mask of the process can take from the one that the open asks for.
fn place(file: &[u8], to: &Path) -> Result<File, String> {
    let unwritten = |taken| ended("file_not_written", taken);
    let beside = to.parent().filter(|path| !path.as_os_str().is_empty());
    let beside = beside.unwrap_or(Path::new("."));
    let part = beside.join(format!(".eidnara-export-{}", new_handle()));
    let mut opened = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&part)
        .map_err(|_| unwritten(true))?;
    let linked = (opened.set_permissions(Permissions::from_mode(0o600)))
        .and_then(|()| opened.write_all(file))
        .and_then(|()| opened.sync_all())
        .and_then(|()| fs::hard_link(&part, to));
    let cleared = fs::remove_file(&part);
    let taken = cleared.is_ok();
    linked.map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists if taken => "the file exists; nothing was written".to_owned(),
        _ => unwritten(taken),
    })?;
    let settled = cleared.and_then(|()| File::open(beside)?.sync_all());
    settled.map_err(|_| {
        let back = withdraw(&opened, to);
        unwritten(back && taken)
    })?;
    Ok(opened)
}

/// Takes `placed` away from `to`, unless another file stands there by now, and says whether it did. A look and a removal
/// are two steps, so one that comes between them can still be lost.
fn withdraw(placed: &File, to: &Path) -> bool {
    let id = |at: io::Result<fs::Metadata>| at.map(|at| (at.dev(), at.ino())).ok();
    id(placed.metadata()) == id(fs::symlink_metadata(to)) && fs::remove_file(to).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row `id`, kept for `own` where one is given.
    fn row(id: &str, own: Option<&str>) -> Revision {
        Revision {
            object_id: id.to_owned(),
            decision_id: format!("dec-{id}"),
            replaces: None,
            revision: 1,
            lineage: "lineage".to_owned(),
            source_kind: "assistant".to_owned(),
            category: "NAMING".to_owned(),
            sensitivity: "normal".to_owned(),
            summary: id.to_owned(),
            rationale: String::new(),
            state: RevisionState::Live,
            own: own.map(str::to_owned),
            author: None,
        }
    }

    /// A page of the rows `ids`, of which those that open with `a` or `b` are kept for that person, and of as many records
    /// left out as hidden and as stale.
    fn page(ids: &[&str], hidden: u64, stale: u64) -> Paged {
        let own = |id: &str| ["a", "b"].into_iter().find(|person| id.starts_with(person));
        let rows = ids.iter().map(|id| row(id, own(id))).collect();
        let left_out = LeftOut {
            hidden,
            stale,
            ..LeftOut::default()
        };
        Paged {
            is_archived: true,
            rows,
            left_out,
            next: None,
            snapshot: String::new(),
        }
    }

    /// The rows of `shared` with those of each of `theirs`; `None` for pages of two states.
    fn joined(shared: Paged, theirs: Vec<Paged>) -> Option<(Vec<Revision>, LeftOut)> {
        let left_out = shared.left_out.clone();
        let own = Vec::new();
        let mut persons = Persons { own, left_out };
        for page in theirs {
            persons.take(&shared, page)?;
        }
        Some((persons.among(shared.rows), persons.left_out))
    }

    /// Each person's rows stand where that person's page has them among the workspace's, which stand once, and a count is the
    /// workspace's with what each person's page has beyond it.
    ///
    /// Rejects the pages one behind the other, a person's rows behind all of the workspace's, and a sum of whole counts.
    #[test]
    fn each_persons_rows_stand_in_their_places_among_the_workspaces() {
        let hers = page(&["a1", "s1", "a2", "s2", "a3"], 3, 1);
        let his = page(&["s1", "b1", "b2", "s2"], 2, 4);
        let joined = joined(page(&["s1", "s2"], 2, 1), vec![hers, his]);
        let (rows, mut left_out) = joined.expect("pages of one state");
        let ids: Vec<&str> = rows.iter().map(|row| row.object_id.as_str()).collect();
        assert_eq!(ids, ["a1", "s1", "a2", "b1", "b2", "s2", "a3"]);
        assert_eq!(left_out.counts().map(|count| *count), [3, 0, 4, 0, 0, 0]);
    }

    /// Pages that hold the workspace's own rows unlike, or of which a person's counts fewer records left out than the
    /// workspace's alone, are of two states of the store, as behind an erase between the reads, and make no file.
    ///
    /// Rejects a file of two states, with the text that an erase took out between them.
    #[test]
    fn pages_of_two_states_are_not_joined() {
        let shared = || page(&["s1", "s2"], 1, 0);
        let mut reworded = page(&["s1", "s2", "a1"], 1, 0);
        reworded.rows[1].summary = "another text".to_owned();
        for theirs in [
            page(&["s1", "a1"], 2, 0),
            page(&["s1", "s2", "s3"], 1, 0),
            page(&["s2", "s1"], 1, 0),
            page(&["s1", "s2"], 0, 0),
            reworded,
        ] {
            assert!(joined(shared(), vec![theirs]).is_none());
        }
        assert!(joined(shared(), vec![shared()]).is_some());
    }
}
