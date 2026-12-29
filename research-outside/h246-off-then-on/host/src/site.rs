//! One data root with a daemon of its own, and the product's own commands under it: `start`, `stop`, `status`,
//! `gateway --seed`, `workspace erase-record` and `workspace delete-memory`. No file of the daemon's client is used.

use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde_json::Value;

#[derive(Clone)]
pub struct Site {
    pub bin: PathBuf,
    pub base: PathBuf,
    pub root: PathBuf,
}

fn private(path: &Path) {
    let made = std::fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(path);
    made.unwrap_or_else(|error| panic!("{}: {error}", path.display()));
}

impl Site {
    /// A new data root, configuration directory, home and development payload under `base`, the owner's alone.
    pub fn fresh(bin: &Path, base: &Path) -> Self {
        for name in ["d", "cfg", "home", "payload/bin"] {
            private(&base.join(name));
        }
        let tool = base.join("payload/bin/tool");
        std::fs::write(&tool, "#dev-binary-bytes").expect("the payload's tool");
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o700)).expect("its mode");
        std::fs::write(base.join("payload/notices.txt"), b"dev notices").expect("the notices");
        Self {
            bin: bin.to_owned(),
            base: base.to_owned(),
            root: base.join("d"),
        }
    }

    /// `eidnara-host` with `args`, in an environment that holds this site's roots and nothing of the login's.
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(&self.bin);
        command
            .args(args)
            .env_clear()
            .env("XDG_DATA_HOME", &self.root)
            .env("XDG_CONFIG_HOME", self.base.join("cfg"))
            .env("HOME", self.base.join("home"))
            .env("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC", "1")
            .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
            .current_dir(&self.base);
        command
    }

    /// Runs the command to its end with no input: its status, standard output and standard error.
    pub fn run(&self, args: &[&str]) -> (i32, String, String) {
        let output = self
            .command(args)
            .stdin(Stdio::null())
            .output()
            .expect("eidnara-host runs");
        let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).trim().to_owned();
        (
            output.status.code().unwrap_or(-1),
            text(output.stdout),
            text(output.stderr),
        )
    }

    pub fn start(&self) -> String {
        let payload = self.base.join("payload");
        let (_, out, err) = self.run(&["start", "--payload-dir", payload.to_str().expect("UTF-8")]);
        let marker = self.root.join("eidnara/portable-seeding.marker");
        std::fs::write(marker, b"").expect("the seeding marker");
        word(&out, "state").unwrap_or(format!("no state: {out} {err}"))
    }

    pub fn stop(&self) -> String {
        for _ in 0..40 {
            let (_, out, _) = self.run(&["stop"]);
            if !out.contains("lifecycle_busy") {
                return word(&out, "state").unwrap_or(out);
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        "lifecycle_busy".to_owned()
    }

    /// One seeding statement through `gateway --seed`: the printed `object_id` and `revision`, or what it said.
    pub fn seed(&self, statement: &Value) -> Result<(String, u64), String> {
        let text = statement.to_string();
        for _ in 0..240 {
            let (status, out, err) = self.run(&["gateway", "--seed", &text]);
            if let Ok(printed) = serde_json::from_str::<Value>(&out)
                && let (Some(id), Some(revision)) =
                    (printed["object_id"].as_str(), printed["revision"].as_u64())
            {
                return Ok((id.to_owned(), revision));
            }
            if !err.contains("store_starting") {
                return Err(format!("status {status}: {out} {err}"));
            }
            std::thread::sleep(Duration::from_millis(250));
        }
        Err("store_starting for 60 s".to_owned())
    }

    /// `workspace erase-record` or `workspace delete-memory`: the status and the printed line.
    pub fn operator(&self, act: &str, workspace: &str, key: Option<&str>) -> (i32, String, String) {
        let mut args = vec![
            "workspace",
            act,
            "--workspace",
            workspace,
            "--operator",
            "op-h246",
        ];
        if let Some(key) = key {
            args.extend(["--key", key]);
        }
        self.run(&args)
    }
}

/// The string member `name` of the JSON line `text`.
pub fn word(text: &str, name: &str) -> Option<String> {
    let value: Value = serde_json::from_str(text.lines().next()?).ok()?;
    value[name].as_str().map(str::to_owned)
}
