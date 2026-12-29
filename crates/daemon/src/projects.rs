//! `host.projects`: every project that the stores of the data root hold, for the user's own command line. A session's
//! list shows the project of that session alone.
//!
//! `docs/host-wire-protocol.md` states the answer in Section 7.20.

use std::collections::BTreeMap;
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
        let read = move || read_stores(&kernel, &memory, deadline).map_err(failed);
        let mut list = blocking(read).await.ok()?.ok()?;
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

/// The projects without a look at their directories. Each statement ends at `deadline`.
fn read_stores(
    kernel: &KernelStore,
    memory: &MemoryStore,
    deadline: Instant,
) -> Result<ProjectList, String> {
    let mut found: BTreeMap<String, StoredProject> = BTreeMap::new();
    let traces = memory
        .project_traces(deadline)
        .map_err(|error| error.to_string())?;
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
        for digest in preview.projects_with_decisions(MEMORY_DOMAIN_ID)? {
            found.entry(digest).or_default();
        }
        let more = found.len().saturating_sub(MAX_LISTED);
        let mut projects = Vec::new();
        for (digest, mut project) in found.into_iter().take(MAX_LISTED) {
            let scope = ProjectScope::new(&digest)?;
            project.memories = preview
                .count_project_decisions(&scope, MEMORY_DOMAIN_ID)?
                .live;
            project.digest = digest;
            projects.push(project);
        }
        Ok(ProjectList { projects, more })
    });
    read.map(|(_, list)| list)
        .map_err(|error| format!("{error:?}"))
}
