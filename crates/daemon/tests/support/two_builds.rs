//! The daemon of this build, of the release's pinned one or of another, and the memories put there: this build's through
//! the test seeder, any other's through its own seeding mode.

use std::path::Path;
use std::process::Command;

use portable_conformance::{BuildProvider, Launch, Memory, Provider as _, Statement, Stored};
use portable_contract::MemoryContent;

use super::direct_host::workspace_root;
use super::gateway_process::seeding_launcher;
use super::held_calls::Scene;

const OWN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The build at `bin` with `args` under `data_root`, in an environment that holds nothing else.
pub fn build_command(bin: &Path, data_root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(bin);
    command.args(args).env_clear();
    command.env("XDG_DATA_HOME", data_root);
    command
}

/// Starts the daemon of the launcher `daemon`, or of the pinned build, under the scene's data root, and states
/// `workspace`.
pub fn opened(daemon: Option<&Path>, scene: &Scene, workspace: &str) -> BuildProvider {
    let provider = match daemon {
        None => BuildProvider::from_release(&workspace_root(), &scene.data_root()),
        Some(launcher) => {
            let is_own = launcher == Path::new(OWN);
            assert!(
                !is_own || cfg!(debug_assertions),
                "a payload with no manifest digest needs a debug build"
            );
            let payload = scene.scratch.path().join("payload");
            let launch = Launch {
                launcher: if is_own {
                    seeding_launcher(scene.scratch.path())
                } else {
                    launcher.to_owned()
                },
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
        has_repository: true,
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
        author: None,
        own: false,
    };
    let workspace = workspace.to_owned();
    let put = Statement::Put { workspace, memory };
    (provider.seed(&put).expect("the put is stored")).expect("a put returns its pair")
}
