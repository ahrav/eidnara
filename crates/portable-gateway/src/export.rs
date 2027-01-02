//! The export of one archived workspace's memory for an operator: `kernel.project.export` in pages for the workspace or the
//! existing project that a Bind names, and the file that holds its answer. It is no operation of the contract.
//! `docs/host-wire-protocol.md` states the method in Section 7.23, and the module `memory_file` the file's form.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::delete::{Words, archived, open_for, refused_with};
use crate::identity::{new_handle, shared_scope};
use crate::memory_file::{HEAD, Revision, RevisionState, last_line, line};
use crate::route::{Failure, Route};
use crate::seed::worded;
use crate::{AVAILABLE, GatewayConfig};

const WORDS: Words = ("export", "workspace_export", ["write", " to a file"]);

/// How often an export or an import reads a workspace from its first page, and the reason of the daemon's answer to a
/// page of another state of the memory than the pages ahead of it, behind which they read it again.
pub(crate) const BEGINNINGS: usize = 4;
pub(crate) const MOVED: &str = "known_as_of_advanced";

/// One export. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceExport {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; also beside a directory.
    pub workspace: String,
    /// The root of an existing project, which alone then names the project, held to what
    /// [`MemoryOrder::directory`](crate::MemoryOrder::directory) is.
    pub directory: Option<String>,
    /// The place of the file.
    pub to: PathBuf,
}

/// How many records an export leaves out, by the reason: the member `left_out` of the daemon's answer and of the
/// operator's line, with the members in the line's order.
#[derive(Default, Serialize, Deserialize)]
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
#[derive(Default, Serialize)]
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
    /// Reads the workspace's memory over a route of its own, makes the file, readable by its owner alone, and hands `tell`
    /// the operator's JSON line behind it. The error is the operator's line for every other end, `tell`'s failure among
    /// them, and then this call takes its file back, or the line says that one may remain. The connection is as a
    /// [`seed`](crate::seed) call's. Where the memory changes between two pages, the export begins again under a new name
    /// beside the place. `most` is the longest file in bytes, [`MOST_BYTES`](crate::MOST_BYTES) for an operator.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(
        &self,
        config: &GatewayConfig,
        most: u64,
        tell: impl FnOnce(&Exported) -> io::Result<()>,
    ) -> Result<(), String> {
        let directory = self.directory.as_deref();
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        let (mut placed, mut left) = (Ok(None), 0..BEGINNINGS);
        while let (Ok(None), Some(_)) = (&placed, left.next()) {
            placed = place(&route, &self.to, most).await;
        }
        route.close().await;
        let changed = "the workspace changed while it was read; nothing was written; run the command again when nothing is changed there";
        let (placed, line) = placed?.ok_or(changed)?;
        tell(&line).map_err(|_| ended("line_not_printed", withdraw(&placed, &self.to)))
    }
}

/// One page of what the daemon answers of a route's memory.
pub(crate) struct Page {
    pub is_archived: bool,
    pub rows: Vec<Revision>,
    left_out: LeftOut,
    /// The row behind which the next page begins, on each page but the last, and the name of the state that all are of.
    pub next: Option<String>,
    pub snapshot: String,
}

/// The page of `route`'s memory behind the row and of the state that `behind` names, the first page without them, or
/// the word for why there is none. The daemon judges the whole memory for every page and gives that read an hour.
pub(crate) async fn page_of(route: &Route, behind: Option<(&str, &str)>) -> Result<Page, String> {
    let mut body = route.body("kernel.project.export");
    let (after, of) = behind.unzip();
    (body["after"], body["snapshot"]) = (json!(after), json!(of));
    let hour = std::time::Duration::from_secs(60 * 60);
    let answer = route.request_in(&body, hour).await;
    let mut answer =
        answer.map_err(|(Failure::NoEffect(code) | Failure::Unknown(code))| worded(&code))?;
    let state = &answer["state"];
    let archive = archived(&answer["archive"]).filter(|_| state["kind"] == AVAILABLE);
    let Some(archive) = archive else {
        let reason = state["reason"].as_str().unwrap_or(UNRECOGNIZED);
        return Err(worded(reason));
    };
    let rows: Result<Vec<Revision>, _> = serde_json::from_value(answer["rows"].take());
    let left_out = serde_json::from_value(answer["left_out"].take());
    let snapshot = answer["snapshot"].as_str().map(str::to_owned);
    let (Ok(rows), Ok(left_out), Some(snapshot)) = (rows, left_out, snapshot) else {
        return Err(UNRECOGNIZED.to_owned());
    };
    // A page that goes on names its own last row, and a later page is of the state and behind the row that were asked.
    let last = rows.last().map(|row| row.object_id.as_str());
    let next = match answer.get("next").map(Value::as_str) {
        Some(next) if next.is_none() || next != last => return Err(UNRECOGNIZED.to_owned()),
        next => next.flatten().map(str::to_owned),
    };
    if behind.is_some_and(|(after, of)| of != snapshot || Some(after) == last) {
        return Err(UNRECOGNIZED.to_owned());
    }
    Ok(Page {
        is_archived: archive.is_some(),
        rows,
        left_out,
        next,
        snapshot,
    })
}

const UNRECOGNIZED: &str = "unrecognized_answer";

/// Reads the archived memory behind `route` once, a page at a time, into a file of `most` bytes at the most, under a
/// name of its own beside `to`, and puts it at `to` once it is whole on the disk; `None` where the memory changed
/// between two pages and that name is gone, so that the caller begins again. With the operator's line it gives the file
/// back. A link takes the place and no rename, so a file or a link that stands there is never replaced. The mode is set
/// ahead of the first byte, since a mask of the process can take from the one that the open asks for.
async fn place(route: &Route, to: &Path, most: u64) -> Result<Option<(File, Exported)>, String> {
    let mut page = page_of(route, None).await.map_err(|word| refused(&word))?;
    if !page.is_archived {
        return Err("archive the workspace first; nothing was written".to_owned());
    }
    // The link below decides; this look saves the reading of every page where a file stands at the place already.
    if fs::symlink_metadata(to).is_ok() {
        return Err("the file exists; nothing was written".to_owned());
    }
    let unwritten = |taken| ended("file_not_written", taken);
    let beside = to.parent().filter(|path| !path.as_os_str().is_empty());
    let beside = beside.unwrap_or(Path::new("."));
    let name = format!(".eidnara-export-{}", new_handle());
    let part = beside.join(&name);
    let mut opened = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&part)
        .map_err(|_| unwritten(true))?;
    // The inner error is the daemon's word where a later page has no answer, and none ahead of a write past `most`.
    let linked = async {
        opened.set_permissions(Permissions::from_mode(0o600))?;
        let mut text = HEAD.join(&shared_scope(route.project_root()));
        let (mut ahead, mut bytes) = (Sha256::new(), 0);
        let mut told = Exported::default();
        loop {
            for row in &page.rows {
                let is_first = row.replaces.is_none();
                told.records += usize::from(is_first);
                told.retired += usize::from(row.state == RevisionState::Retired);
                told.kept_for_one_person += usize::from(is_first && row.own.is_some());
                text += &line(row);
            }
            ahead.update(&text);
            told.revisions += page.rows.len();
            if page.next.is_none() {
                text += &last_line(told.revisions, &ahead);
            }
            bytes += text.len() as u64;
            if bytes > most {
                return Ok(Err(None));
            }
            opened.write_all(text.as_bytes())?;
            text.clear();
            let Some(next) = &page.next else { break };
            page = match page_of(route, Some((next, &page.snapshot))).await {
                Ok(page) => page,
                Err(word) => return Ok(Err(Some(word))),
            };
        }
        (told.left_out, told.state) = (std::mem::take(&mut page.left_out), "written");
        opened.sync_all()?;
        fs::hard_link(&part, to)?;
        io::Result::Ok(Ok(told))
    };
    let linked = linked.await;
    let cleared = fs::remove_file(&part);
    let taken = cleared.is_ok();
    let told = linked.map_err(|error| match error.kind() {
        io::ErrorKind::AlreadyExists if taken => "the file exists; nothing was written".to_owned(),
        io::ErrorKind::AlreadyExists => format!(
            "the file exists: it was there before and this export did not touch it; delete the hidden file that this export left beside it, {name}"
        ),
        _ => unwritten(taken),
    })?;
    let long = "the workspace's memory is longer than the 4 GiB that one import takes; nothing was written";
    let told = match told {
        Ok(told) => told,
        Err(Some(word)) if word == MOVED && taken => return Ok(None),
        Err(None) if taken => return Err(long.to_owned()),
        Err(word) => return Err(ended(word.as_deref().unwrap_or("file_too_long"), taken)),
    };
    let settled = cleared.and_then(|()| File::open(beside)?.sync_all());
    settled.map_err(|_| {
        let back = withdraw(&opened, to);
        unwritten(back && taken)
    })?;
    Ok(Some((opened, told)))
}

/// Takes `placed` away from `to`, unless another file stands there by now, and says whether it did. A look and a removal
/// are two steps, so one that comes between them can still be lost.
fn withdraw(placed: &File, to: &Path) -> bool {
    let id = |at: io::Result<fs::Metadata>| at.map(|at| (at.dev(), at.ino())).ok();
    id(placed.metadata()) == id(fs::symlink_metadata(to)) && fs::remove_file(to).is_ok()
}
