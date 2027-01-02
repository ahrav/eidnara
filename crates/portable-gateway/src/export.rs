//! The export of one archived workspace's memory for an operator: one `kernel.project.export` for the workspace or the
//! existing project that a Bind names, one for each person whom the operator names, and the file that holds the answers.
//! It is no operation of the contract. `docs/host-wire-protocol.md` states the method in Section 7.23, and the module
//! `memory_file` the file's form.

use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::delete::{Words, archived, close_named, open_for, open_named, refused_with};
use crate::identity::{new_handle, shared_scope};
use crate::memory_file::{Revision, RevisionState, line_bytes, written};
use crate::route::{Failure, Route};
use crate::seed::worded;
use crate::{AVAILABLE, GatewayConfig};

const WORDS: Words = ("export", "workspace_export", ["write", " to a file"]);

/// The most revisions that the daemon answers in one page and that a file holds, and the most MiB of them.
pub const EXPORT_BOUNDS: [usize; 2] = [8_192, 8];

/// The bytes of the longest file that an export writes: a page of revisions, and under 256 for the two lines around them.
pub(crate) const MOST_BYTES: u64 = (EXPORT_BOUNDS[1] as u64) << 20 | 256;

/// One export. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceExport {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project, held to what
    /// [`MemoryOrder::directory`](crate::MemoryOrder::directory) is.
    pub directory: Option<String>,
    /// The persons whose own memories go into the file beside the workspace's. The daemon answers a memory that is kept for
    /// one person on a route that names the person alone, so the file neither holds nor counts one of any other person.
    pub principals: BTreeSet<String>,
    /// The place of the file.
    pub to: PathBuf,
}

/// How many records an export leaves out, by the reason: the member `left_out` of the daemon's answer and of the
/// operator's line, with the members in the line's order.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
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
    /// Reads the workspace's memory over a route of its own and one for each person beside it, makes the file, readable by
    /// its owner alone, and hands `tell` the operator's JSON line behind it. The error is the operator's line for every other
    /// end, `tell`'s failure among them, and then this call takes its file back, or the line says that one may remain. The
    /// connection is as a [`seed`](crate::seed) call's.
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
        let page = self.page(config, &route).await;
        let workspace = shared_scope(route.project_root());
        route.close().await;
        let (file, line) = held(&workspace, page?)?;
        let placed = place(file.as_bytes(), &self.to)?;
        tell(&line).map_err(|_| ended("line_not_printed", withdraw(&placed, &self.to)))
    }

    /// The page of `route`, which names nobody, with the records of each person that the export names among its own, or the
    /// bound of a file that they pass together. Each person's page is read on a route of its own, and the workspace may be
    /// restored meanwhile, and an erase passes under an archive too: so each page is held to the archive of the first, and the
    /// first is read once more behind the last. Where they differ this gives the line of a refusal.
    async fn page(&self, config: &GatewayConfig, route: &Route) -> Result<Page, String> {
        let read = async |route: &Route| page_of(route).await.map_err(|word| refused(&word));
        let changed = || {
            "the workspace changed while it was read, so run the same command again; nothing was written"
                .to_owned()
        };
        let page = read(route).await?;
        let shared = match &page.held {
            Ok(shared) if page.is_archived => shared,
            _ => return Ok(page),
        };
        let bound = (WORDS.1, &*self.workspace, self.directory.as_deref());
        let mut persons = Persons::beside(shared);
        for name in &self.principals {
            let named = open_named(config, route, bound, [&**name]).await;
            let named = named.map_err(|word| refused(&word))?;
            let theirs = read(&named[&**name]).await;
            close_named(config, named).await;
            let theirs = theirs?;
            if theirs.archive != page.archive {
                return Err(changed());
            }
            let held = match theirs.held {
                Ok(held) => persons.take(shared, held).ok_or_else(changed)?,
                Err(over) => Err(over),
            };
            if let Err(over) = held {
                let held = Err(over);
                return Ok(Page { held, ..page });
            }
        }
        if !self.principals.is_empty() && read(route).await? != page {
            return Err(changed());
        }
        let held = page.held.map(|(shared, _)| persons.among(shared));
        Ok(Page { held, ..page })
    }
}

/// The records of a page and the count of those that it leaves out.
type Held = (Vec<Revision>, LeftOut);

/// The persons' own records of one export, and what it leaves out.
struct Persons {
    /// Each row by how many of the workspace's own stand ahead of it on the person's page.
    own: Vec<(usize, Revision)>,
    left_out: LeftOut,
    /// The revisions of the file so far, and their bytes as the daemon counts those of a page.
    weight: [usize; 2],
}

impl Persons {
    fn beside((shared, left_out): &Held) -> Self {
        Self {
            own: Vec::new(),
            left_out: left_out.clone(),
            weight: [
                shared.len(),
                shared.iter().map(line_bytes).sum::<usize>() + 1,
            ],
        }
    }

    /// Takes one person's own records from that person's page, which holds the workspace's `shared` too. The error is the
    /// bound that the file passes with them. `None` where the page holds other records of the workspace, or leaves out fewer.
    fn take(&mut self, (shared, alone): &Held, page: Held) -> Option<Result<(), String>> {
        let (rows, mut left_out) = page;
        let mut ahead = 0;
        for row in rows {
            if row.own.is_some() {
                self.weight[0] += 1;
                self.weight[1] += line_bytes(&row);
                self.own.push((ahead, row));
            } else if shared.get(ahead) == Some(&row) {
                ahead += 1;
            } else {
                return None;
            }
        }
        if ahead != shared.len() {
            return None;
        }
        let mut alone = alone.clone();
        let theirs = left_out.counts().into_iter().zip(alone.counts());
        for (count, (theirs, alone)) in self.left_out.counts().into_iter().zip(theirs) {
            *count += theirs.checked_sub(*alone)?;
        }
        let [rows, mebibytes] = EXPORT_BOUNDS;
        let bounds = [rows, mebibytes << 20];
        let passed = (0..2).find(|&at| self.weight[at] > bounds[at]);
        Some(passed.map_or(Ok(()), |at| Err(most(at))))
    }

    /// The workspace's own records with those of the persons, each ahead of the one that stands behind it on the person's page.
    fn among(mut self, shared: Vec<Revision>) -> Held {
        self.own.sort_by_key(|(ahead, _)| *ahead);
        let mut own = self.own.into_iter().peekable();
        let mut rows = Vec::with_capacity(self.weight[0]);
        for (at, row) in shared.into_iter().enumerate() {
            rows.extend(
                std::iter::from_fn(|| own.next_if(|(ahead, _)| *ahead <= at)).map(|(_, row)| row),
            );
            rows.push(row);
        }
        rows.extend(own.map(|(_, row)| row));
        (rows, self.left_out)
    }
}

/// What the daemon answers of a route's memory.
#[derive(PartialEq)]
pub(crate) struct Page {
    pub is_archived: bool,
    /// The member `archive` as it stands in the answer, with the time to the millisecond.
    archive: Value,
    /// The revisions and the count of the records left out, or the bound of a page that they pass.
    pub held: Result<Held, String>,
}

/// The page of `route`'s memory, or the word for why there is none.
pub(crate) async fn page_of(route: &Route) -> Result<Page, String> {
    let answer = route.request(&route.body("kernel.project.export")).await;
    let mut answer =
        answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| worded(&code))?;
    let state = &answer["state"];
    let archive = archived(&answer["archive"]).filter(|_| state["kind"] == AVAILABLE);
    let Some(archive) = archive else {
        let reason = state["reason"].as_str().unwrap_or(UNRECOGNIZED);
        return Err(worded(reason));
    };
    let held = match answer["over"].as_str() {
        Some("rows") => Err(most(0)),
        Some("bytes") => Err(most(1)),
        _ => {
            let rows = serde_json::from_value(answer["rows"].take());
            let left_out = serde_json::from_value(answer["left_out"].take());
            let (Ok(rows), Ok(left_out)) = (rows, left_out) else {
                return Err(UNRECOGNIZED.to_owned());
            };
            Ok((rows, left_out))
        }
    };
    Ok(Page {
        is_archived: archive.is_some(),
        archive: answer["archive"].take(),
        held,
    })
}

const UNRECOGNIZED: &str = "unrecognized_answer";

/// The bound of [`EXPORT_BOUNDS`] that stands at `at`, in the operator's words.
fn most(at: usize) -> String {
    format!("{} {}revisions", EXPORT_BOUNDS[at], ["", "MiB of "][at])
}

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
    let firsts = || rows.iter().filter(|row| row.replaces.is_none());
    let retired = rows
        .iter()
        .filter(|row| row.state == RevisionState::Retired);
    let line = Exported {
        records: firsts().count(),
        revisions: rows.len(),
        retired: retired.count(),
        kept_for_one_person: firsts().filter(|row| row.own.is_some()).count(),
        left_out,
        state: "written",
    };
    Ok((written(workspace, &rows), line))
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
    fn page(ids: &[&str], hidden: u64, stale: u64) -> Held {
        let own = |id: &str| ["a", "b"].into_iter().find(|person| id.starts_with(person));
        let rows = ids.iter().map(|id| row(id, own(id))).collect();
        let left_out = LeftOut {
            hidden,
            stale,
            ..LeftOut::default()
        };
        (rows, left_out)
    }

    /// The rows of `shared` with those of each of `theirs`, or the bound that they pass; `None` for pages of two states.
    fn joined(shared: Held, theirs: Vec<Held>) -> Option<Result<Held, String>> {
        let mut persons = Persons::beside(&shared);
        for page in theirs {
            if let Err(over) = persons.take(&shared, page)? {
                return Some(Err(over));
            }
        }
        Some(Ok(persons.among(shared.0)))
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
        let (rows, mut left_out) = joined.expect("pages of one state").expect("one file");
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
        reworded.0[1].summary = "another text".to_owned();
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

    /// The rows of several persons are held to the bytes of one page of the daemon's: a bracket, and each row with what
    /// stands behind it.
    ///
    /// Rejects the bound of a whole file, which leaves room for the two lines around the revisions.
    #[test]
    fn the_rows_of_all_persons_weigh_no_more_than_one_page() {
        let weighing = |id: &str, bytes: usize| {
            let (mut rows, left_out) = page(&[id], 0, 0);
            let bare = serde_json::to_string(&rows[0]).unwrap().len() + 1;
            rows[0].rationale = "r".repeat(bytes - bare);
            (rows, left_out)
        };
        let half = EXPORT_BOUNDS[1] << 19;
        let fits = |more: usize| {
            let pages = vec![weighing("a1", half), weighing("b1", half - 1 + more)];
            joined(page(&[], 0, 0), pages).expect("one state").err()
        };
        assert_eq!(fits(0), None);
        assert_eq!(fits(1), Some("8 MiB of revisions".to_owned()));
    }
}
