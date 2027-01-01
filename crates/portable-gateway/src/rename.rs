//! An operator's naming of a project's folder for the memory of the project that stood at another path: one
//! `kernel.commit` of one `name_project`, sent on a route of the folder that stands. It is no operation of the contract.
//!
//! The Kernel store keeps a project's rows under a digest, by default the digest of the root's path, so a folder that is
//! renamed or moved reaches none of them. This act has the daemon record, in one commit of its own, that the new root
//! reaches the project of the old one; no row is rewritten, and each memory keeps its key and its revisions. Unless the
//! act is a link, the old name is retired: a folder that stands at the old path later is a project of its own.
//!
//! This is a prototype of an outside seat (h515); `docs/host-wire-protocol.md` does not state the operation.

use std::os::unix::ffi::OsStrExt as _;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::delete::{DEADLINE_MS, PRODUCER, Words, open_for, refused_with};
use crate::identity::tagged_digest;
use crate::route::Failure;
use crate::seed::{Intent, SOURCE_KIND, WITHHELD, commit_within, committed, rejection, worded};
use crate::show::WorkspaceShow;
use crate::{AVAILABLE, GatewayConfig};

/// The act in the operator's lines, its audit cause, and what it does in the words around the memory's name.
const WORDS: Words = ("rename", "workspace_rename", ["name", " anew"]);

/// One naming of a folder. It has no `Debug`, since no log line may hold its values.
pub struct WorkspaceRename {
    /// The workspace, as a Bind names it, in 1 to 256 bytes; the folder names the project in its place.
    pub workspace: String,
    /// The root of the project as it stands now: the folder that was renamed or moved, or the second checkout. A link can
    /// leave it out: the workspace id, which no directory then maps, is named for the project's memory, so that a host
    /// reaches an existing project under an id of its own, wherever the project's folder stands later.
    pub directory: Option<String>,
    /// The root that the project's memory is kept under: the folder's path before the rename, as `workspace show` named
    /// it then. Nothing need stand there, and for a rename nothing may.
    pub was: String,
    /// Who ordered it, in 1 to 512 bytes that are not all blank; the daemon stores it with the name.
    pub operator: String,
    /// Leaves the old path's name standing, so that both folders reach one memory, as two checkouts of one repository.
    pub link: bool,
}

/// The operator's JSON line of a naming that is done.
#[derive(Serialize)]
pub struct Renamed {
    state: &'static str,
    /// The memories that the folder reaches behind the act.
    memories: u64,
    /// Whether this act retired the old path's name; `false` for a link and for a repeat.
    retired: bool,
    /// The root that the folder resolved to, where one was given.
    #[serde(skip_serializing_if = "Option::is_none")]
    root: Option<String>,
}

/// `path` with each `.` and `..` folded out of its spelling, then with its deepest ancestor that stands resolved and the
/// names beneath it kept: the root that a bind at the folder took while it stood there, where no link beneath that
/// ancestor was part of the path.
fn root_that_was(path: &Path) -> PathBuf {
    let mut folded = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                folded.pop();
            }
            Component::CurDir => {}
            other => folded.push(other),
        }
    }
    let stands = |above: &Path| Some((above.to_owned(), std::fs::canonicalize(above).ok()?));
    match folded.ancestors().find_map(stands) {
        Some((above, real)) => match folded.strip_prefix(&above) {
            Ok(beneath) if beneath.as_os_str().is_empty() => real,
            Ok(beneath) => real.join(beneath),
            Err(_) => folded,
        },
        None => folded,
    }
}

/// The digest by which the daemon names the project of `root`: the lower-case SHA-256 of the path's bytes.
fn name_of(root: &Path) -> String {
    format!("{:x}", Sha256::digest(root.as_os_str().as_bytes()))
}

impl WorkspaceRename {
    /// Sends the naming over a route of the folder that stands and returns the operator's JSON line. The error is the
    /// operator's line for every other end; none holds the workspace's id or the operator's. A rename is refused while
    /// a folder stands at the old path, and every naming is refused where the folder that stands holds memories of its
    /// own, which the name would hide. A repeat changes nothing.
    ///
    /// # Panics
    ///
    /// Panics where a call that goes on to the connection runs outside a Tokio runtime with its I/O and time drivers.
    pub async fn send(&self, config: &GatewayConfig) -> Result<Renamed, String> {
        let (act, cause, _) = WORDS;
        let was = root_that_was(Path::new(&self.was));
        if !self.link && was.is_dir() {
            return Err(format!(
                "{act} refused: a folder stands at the old path; remove it, or give --link to have both folders reach one memory; nothing was written"
            ));
        }
        let directory = self.directory.as_deref();
        let route = open_for(config, WORDS, &self.workspace, directory).await?;
        let root = route.project_root().to_path_buf();
        let known_as = name_of(&was);
        let operation = json!({
            "op": "name_project",
            "operator_id": self.operator,
            "known_as": known_as,
            "link": self.link,
        });
        let mode = if self.link { "link" } else { "rename" };
        let digest = tagged_digest(b"eidnara.rename.v1", &[&self.operator, &known_as, mode]);
        let intent = Intent {
            producer: PRODUCER,
            operation_key: &format!("{act}-{digest}"),
            actor: "operator",
            cause,
        };
        let deadline = Some(DEADLINE_MS);
        let answer = commit_within(&route, &intent, SOURCE_KIND, vec![operation], deadline).await;
        route.close().await;
        let values = [self.workspace.as_str(), self.operator.as_str()];
        let said = |text: &str| {
            worded(if values.contains(&text) {
                WITHHELD
            } else {
                text
            })
        };
        let answer = answer.map_err(|failure| match failure {
            Failure::NoEffect(code) if code == "host.invalid_params" => format!(
                "{act} rejected (host.invalid_params); nothing was written; a daemon older than this command answers so"
            ),
            Failure::NoEffect(code) => refused_with(act, &said(&code)),
            Failure::Unknown(code) => format!(
                "{act} outcome unknown ({}); the name may have been written, so run the same command again",
                said(&code)
            ),
        })?;
        if let Some((kind, reason)) = rejection(&answer) {
            let reason = said(reason);
            return Err(format!(
                "{act} rejected ({kind}: {reason}); nothing was written"
            ));
        }
        let name = &answer["name"];
        let is_whole = answer["state"]["kind"] == AVAILABLE && committed(&answer).is_some();
        match (is_whole, name["state"].as_str()) {
            (true, Some("named")) => {}
            (true, Some("holds_nothing")) => {
                return Err(format!(
                    "{act} refused: no memory is kept under the other path as it was given; nothing was named"
                ));
            }
            (true, Some("holds_memories")) => {
                let held = name["memories"].as_u64().unwrap_or_default();
                return Err(format!(
                    "{act} refused: the folder or the workspace that is to be named holds {held} memories of its own, which the name would hide; nothing was named"
                ));
            }
            (true, Some("bound")) => {
                let routes = name["routes"].as_u64().unwrap_or_default();
                return Err(format!(
                    "{act} refused: {routes} sessions or gateways are open in the folder and would keep what it reached before; end them and run the command again; nothing was named"
                ));
            }
            _ => {
                return Err(format!(
                    "{act} outcome unknown; the name may have been written, so run the same command again"
                ));
            }
        }
        let retired = name["retired"].as_bool().unwrap_or_default();
        // A route that is opened behind the answer is bound by the names that now stand.
        let show = WorkspaceShow {
            workspace: self.workspace.clone(),
            directory: self.directory.clone(),
        };
        let memories = (show.send(config).await)
            .map_err(|word| format!("{act} applied; the read behind it was refused with {word}"))?
            .memories();
        Ok(Renamed {
            state: "named",
            memories,
            retired,
            root: directory.map(|_| root.to_string_lossy().into_owned()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The digest of a path is taken over its bytes as they are: the expected value is the SHA-256 of the five bytes
    /// `/a/b1`, worked outside this crate (`printf %s /a/b1 | sha256sum`).
    #[test]
    fn a_root_is_named_by_the_digest_of_its_bytes() {
        assert_eq!(
            name_of(Path::new("/a/b1")),
            "179891edd3962a9a4bbb15284bc4eacc758f8d25e9f87639081683bb35a789a7"
        );
    }

    /// A folder that is gone is named by the path it had: the part that still stands is resolved, a link among it, and
    /// the names beneath are kept as given, with `.` and `..` folded out first.
    #[test]
    fn a_folder_that_is_gone_keeps_the_names_beneath_what_stands() {
        let dir = std::env::temp_dir().join(format!("h515-rename-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let real = std::fs::canonicalize(&dir).unwrap();
        std::fs::create_dir(real.join("held")).unwrap();
        std::os::unix::fs::symlink(real.join("held"), real.join("link")).unwrap();
        assert_eq!(
            root_that_was(&real.join("link/gone/x")),
            real.join("held/gone/x")
        );
        assert_eq!(
            root_that_was(&real.join("held/./a/../gone")),
            real.join("held/gone")
        );
        assert_eq!(root_that_was(&real.join("held")), real.join("held"));
        std::fs::remove_dir_all(&real).unwrap();
    }
}
