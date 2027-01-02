//! The export of one archived workspace's memory for an operator: one `kernel.project.export` for the workspace or the
//! existing project that a Bind names, and the file that holds its answer. It is no operation of the contract.
//! `docs/host-wire-protocol.md` states the method in Section 7.23, and the module `memory_file` the file's form.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::delete::{ProjectAtPath, Words, archived, open_for, refused_with};
use crate::identity::{new_handle, shared_scope};
use crate::memory_file::{Revision, RevisionState, written};
use crate::route::{Failure, Route};
use crate::seed::worded;
use crate::{AVAILABLE, GatewayConfig};

const WORDS: Words = ("export", "workspace_export", ["write", " to a file"]);

/// The most revisions that the daemon answers in one page, and the most MiB of them.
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
    /// The name of [`MemoryOrder::project`](crate::MemoryOrder::project).
    pub project: Option<String>,
    /// The place of the file.
    pub to: PathBuf,
}

/// How many records an export leaves out, by the reason: the member `left_out` of the daemon's answer and of the
/// operator's line, with the members in the line's order.
#[derive(Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftOut {
    pub hidden: u64,
    pub disputed: u64,
    pub stale: u64,
    pub erased: u64,
    pub joined: u64,
    pub daemon_written: u64,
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
    /// Reads the workspace's memory over a route of its own, with `opened` called as
    /// [`MemoryOrder::send`](crate::MemoryOrder::send) calls it, makes the file, readable by its owner alone, and hands
    /// `tell` the operator's JSON line behind it. The error is the operator's line for every other end, `tell`'s
    /// failure among them, and then this call takes its file back, or the line says that one may remain. The connection
    /// is as a [`seed`](crate::seed) call's.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(
        &self,
        config: &GatewayConfig,
        opened: impl FnOnce(&str, Option<ProjectAtPath>),
        tell: impl FnOnce(&Exported) -> io::Result<()>,
    ) -> Result<(), String> {
        let (directory, project) = (self.directory.as_deref(), self.project.as_deref());
        let route = open_for(config, WORDS, &self.workspace, directory, project, opened).await?;
        let page = page_of(&route).await;
        let workspace = shared_scope(route.project_root());
        route.close().await;
        let (file, line) = held(&workspace, page.map_err(|word| refused(&word))?)?;
        let placed = place(file.as_bytes(), &self.to)?;
        tell(&line).map_err(|_| ended("line_not_printed", withdraw(&placed, &self.to)))
    }
}

/// What the daemon answers of a route's memory.
pub(crate) struct Page {
    pub is_archived: bool,
    /// The revisions and the count of the records left out, or the bound of a page that they pass.
    pub held: Result<(Vec<Revision>, LeftOut), String>,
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
    Ok(Page {
        is_archived: archive.is_some(),
        held,
    })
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
