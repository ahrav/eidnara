//! The export of one archived workspace's memory for an operator: one `kernel.project.export` for the workspace or the
//! existing project that a Bind names, and the file that holds its answer. It is no operation of the contract.
//! `docs/host-wire-protocol.md` states the method in Section 7.23, and the module `memory_file` the file's form.

use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::delete::{Words, archived, open_for, refused_with};
use crate::identity::new_handle;
use crate::memory_file::{Revision, RevisionState, written};
use crate::route::Failure;
use crate::seed::worded;
use crate::{AVAILABLE, GatewayConfig};

const WORDS: Words = ("export", "workspace_export", ["write", " to a file"]);

/// The most revisions that the daemon answers in one page, and the most MiB of them.
pub const EXPORT_BOUNDS: [usize; 2] = [8_192, 8];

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
    /// Reads the workspace's memory over a route of its own, makes the file, readable by its owner alone, and hands `tell`
    /// the operator's JSON line behind it. The error is the operator's line for every other end, `tell`'s failure among
    /// them, and then this call takes its file back, or the line says that one may remain. The connection is as a
    /// [`seed`](crate::seed) call's.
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
        let answer = route.request(&route.body("kernel.project.export")).await;
        route.close().await;
        let (file, line) = held(answer.map_err(
            |(Failure::NoEffect(code) | Failure::Unknown(code))| refused(&worded(&code)),
        )?)?;
        let placed = place(file.as_bytes(), &self.to)?;
        tell(&line).map_err(|_| ended("line_not_printed", withdraw(&placed, &self.to)))
    }
}

/// The operator's line for an open workspace. One of which the daemon answers no row and counts no record that it left
/// out holds nothing, as a mistyped id does: the advice to archive it would archive an id that no memory stands under.
fn refused_open(answer: &Value) -> String {
    let counts_none =
        |counts: &serde_json::Map<String, Value>| counts.values().all(|count| count == 0);
    let holds_nothing = answer["rows"].as_array().is_some_and(Vec::is_empty)
        && answer["left_out"].as_object().is_some_and(counts_none);
    if holds_nothing {
        "nothing is stored under this workspace; nothing was written".to_owned()
    } else {
        "archive the workspace first; nothing was written".to_owned()
    }
}

/// The file and the operator's line for an answer that holds an archived workspace's memory.
fn held(mut answer: Value) -> Result<(String, Exported), String> {
    let state = &answer["state"];
    match archived(&answer["archive"]).filter(|_| state["kind"] == AVAILABLE) {
        Some(Some(_)) => {}
        Some(None) => return Err(refused_open(&answer)),
        None => {
            let reason = state["reason"].as_str().unwrap_or("unrecognized_answer");
            return Err(refused(&worded(reason)));
        }
    }
    let [rows, mebibytes] = EXPORT_BOUNDS;
    let most = match answer["over"].as_str() {
        Some("rows") => Some(format!("{rows} revisions")),
        Some("bytes") => Some(format!("{mebibytes} MiB of revisions")),
        _ => None,
    };
    if let Some(most) = most {
        return Err(format!(
            "the workspace holds more than one export can carry ({most} at most); it stays archived until `workspace restore`; nothing was written"
        ));
    }
    let rows = serde_json::from_value::<Vec<Revision>>(answer["rows"].take());
    let left_out = serde_json::from_value::<LeftOut>(answer["left_out"].take());
    let (Ok(rows), Ok(left_out)) = (rows, left_out) else {
        return Err(refused("unrecognized_answer"));
    };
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
    Ok((written(&rows), line))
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
