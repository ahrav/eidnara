//! `host.projects`: the projects that the stores of the data root hold, for the user's own command line. A session's
//! list shows the project of that session alone.
//!
//! `docs/host-wire-protocol.md` states the answer in Section 7.24.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use host_runtime::{ProjectList, StoredProject};
use kernel::applicability::EvalBudget;
use kernel::{KernelStore, ProjectScope};
use memory_store::MemoryStore;

use crate::HandlerCore;
use crate::canonical_memory::MEMORY_DOMAIN_ID;
use crate::kernel_routes::{blocking, root_digest};

const MAX_LISTED: usize = 256;

/// One read at a time. A look at a directory ends with the file system that it lies on, which can be never, so a client
/// that asks again does not hold one more thread each time.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

impl HandlerCore {
    /// `None` where a store is not open or its read did not succeed by `deadline`.
    pub(crate) async fn stored_projects(&self, deadline: Instant) -> Option<ProjectList> {
        let turn = TURN.lock().await;
        let (kernel, memory) = (self.kernel.kernel_store().ok()?, self.store()?);
        // The line is written on the job's own thread: this future can be gone by the end of the read.
        let failed = |error| reportln!("daemon: the data root's projects were not read: {error}");
        // The turn goes with the job, which can outlive this future too.
        let read = move || {
            (
                turn,
                read_stores(&kernel, &memory, deadline).map_err(failed),
            )
        };
        let (turn, list) = blocking(read).await.ok()?;
        let mut list = list.ok()?;
        // No store is held here: a stop waits for every job that holds one.
        let look = tokio::task::spawn_blocking(move || {
            let _turn = turn;
            for project in &mut list.projects {
                if Instant::now() >= deadline {
                    reportln!("daemon: the directories of the projects answer too slowly");
                    return None;
                }
                let Some(path) = &project.path else { continue };
                // A session at a path that leads through a link by now is of the project that the link names.
                let stands = |found: PathBuf| found.as_os_str() == path.as_str() && found.is_dir();
                let stands = std::fs::canonicalize(path).is_ok_and(stands);
                project.directory = Some(if stands { "present" } else { "absent" });
            }
            Some(list)
        });
        look.await.ok().flatten()
    }
}

/// The projects without a look at their directories. The waits for the stores and the running statements end at `deadline`,
/// but for a lock of SQLite's or a page that the disk does not give. The two stores are read one behind the other.
fn read_stores(
    kernel: &KernelStore,
    memory: &MemoryStore,
    deadline: Instant,
) -> Result<ProjectList, String> {
    let mut found: BTreeMap<String, StoredProject> = BTreeMap::new();
    let traces = memory.project_traces(deadline);
    let traces = traces.map_err(|error| error.to_string())?;
    for root in traces.roots {
        // The stored text, as the bind that wrote it took it: a link that stands at the path by now names another project.
        let digest = root_digest(Path::new(&root));
        found.entry(digest).or_default().path = Some(root);
    }
    for (queue, harness, count) in traces.waiting {
        // A principal's queue is the project's digest and, behind a colon, the principal's term.
        let digest = queue.split(':').next().unwrap_or_default();
        let project = found.entry(digest.to_owned()).or_default();
        *project.waiting.entry(harness).or_default() += count;
    }
    let budget = EvalBudget::new(Some(deadline), Arc::default());
    let read = kernel.preview_within_budget(&budget, |preview| {
        let with_memory: BTreeSet<String> = preview
            .projects_with_decisions(MEMORY_DOMAIN_ID)?
            .into_iter()
            .collect();
        for digest in &with_memory {
            found.entry(digest.clone()).or_default();
        }
        let more = found.len().saturating_sub(MAX_LISTED);
        let mut found: Vec<(String, StoredProject)> = found.into_iter().collect();
        if more > 0 {
            // Where the list is cut, a project with a memory or a waiting message stands ahead of one with a session root
            // alone, each kind in the digests' order. The sort is stable, and the answer is in the digests' order again.
            found.sort_by_key(|(digest, project)| {
                !with_memory.contains(digest) && project.waiting.is_empty()
            });
            found.truncate(MAX_LISTED);
            found.sort_by(|left, right| left.0.cmp(&right.0));
        }
        let mut projects = Vec::new();
        for (digest, mut project) in found {
            let scope = ProjectScope::new(&digest)?;
            let count = preview.count_project_decisions(&scope, MEMORY_DOMAIN_ID)?;
            project.memories = count.live;
            // No read serves these, and the store keeps their text until an erase: an agent's archive leaves one.
            project.retired = count.retired_with_text;
            project.digest = digest;
            projects.push(project);
        }
        Ok(ProjectList { projects, more })
    });
    read.map(|(_, list)| list)
        .map_err(|error| format!("{error:?}"))
}
