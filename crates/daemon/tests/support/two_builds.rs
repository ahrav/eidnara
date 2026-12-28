//! The daemon of this build, of the release's pinned one or of another, and the memories that its own seeding mode puts.

use std::path::{Path, PathBuf};

use portable_conformance::{BuildProvider, Launch, Memory, Provider as _, Statement, Stored};
use portable_contract::MemoryContent;

use super::held_calls::Scene;

const OWN: &str = env!("CARGO_BIN_EXE_eidnara-host");

pub fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Starts the daemon of the launcher `daemon`, or of the pinned build, under the scene's data root, and states
/// `workspace`.
pub fn opened(daemon: Option<&Path>, scene: &Scene, workspace: &str) -> BuildProvider {
    let provider = match daemon {
        None => BuildProvider::from_release(&repository(), &scene.data_root()),
        Some(launcher) => {
            assert!(
                launcher != Path::new(OWN) || cfg!(debug_assertions),
                "a payload with no manifest digest needs a debug build"
            );
            let payload = scene.scratch.path().join("payload");
            let launch = Launch {
                launcher: launcher.to_owned(),
                start_args: vec!["--payload-dir".into(), payload.into_os_string()],
                env: vec![
                    ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                    ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
                ],
            };
            BuildProvider::new(launch, &scene.data_root())
        }
    };
    let mut provider = provider.expect("the build's provider");
    provider.open(None).expect("the daemon starts");
    let stated = Statement::Workspace {
        workspace: workspace.to_owned(),
        directory: None,
        existing_project: false,
        resolves: true,
    };
    provider.seed(&stated).expect("the workspace is stated");
    provider
}

pub fn put(provider: &mut BuildProvider, workspace: &str, summary: &str) -> Stored {
    let memory = Memory {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: summary.to_owned(),
            rationale: String::new(),
        },
        writer: "assistant".to_owned(),
        lineage: "eidnara_memory".to_owned(),
    };
    let workspace = workspace.to_owned();
    let put = Statement::Put { workspace, memory };
    (provider.seed(&put).expect("the put is stored")).expect("a put returns its pair")
}
