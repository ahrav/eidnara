// Seat h270: the three hooks of the prototype, applied to the scratch clone. bun apply-proto.ts <src dir>
import { readFileSync, writeFileSync } from "node:fs";
const src = process.argv[2] as string;
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(`${src}/${file}`, "utf8");
    for (const [a, b] of pairs) {
        if (!t.includes(a)) throw new Error(`${file} not found: ${a.slice(0, 70)}`);
        if (t.split(a).length !== 2) throw new Error(`${file} not unique: ${a.slice(0, 70)}`);
        t = t.replace(a, b);
    }
    writeFileSync(`${src}/${file}`, t);
};
edit("crates/daemon/src/kernel_routes/mod.rs", [
    ["mod payload_terms;\npub(crate) mod project;\n", "mod folder_names;\nmod payload_terms;\npub(crate) mod project;\n"],
    ["use std::sync::{Arc, LazyLock, Mutex};\n", "use std::sync::{Arc, LazyLock, Mutex, OnceLock};\n"],
    [
        "    slot: Mutex<Option<Arc<KernelStore>>>,\n    health: health::KernelHealthProjection,\n",
        "    slot: Mutex<Option<Arc<KernelStore>>>,\n    /// The directory this coordinator was told to open its store in; the table of folder names stands beside it.\n    root: OnceLock<PathBuf>,\n    health: health::KernelHealthProjection,\n",
    ],
    [
        "            slot: Mutex::new(None),\n            health: health::KernelHealthProjection::new(),\n",
        "            slot: Mutex::new(None),\n            root: OnceLock::new(),\n            health: health::KernelHealthProjection::new(),\n",
    ],
    [
        "    pub(crate) async fn open(\n        &self,\n        root: PathBuf,\n        policy: StoreOpenPolicy,\n        cancel: CancellationToken,\n    ) {\n",
        `    /// The project a route that opens at \`root\` is bound to: the project of the folder that stands there, under
    /// whatever name the folder had when the project was first seen ([\`folder_names\`]), or the project of the root's
    /// own path, as [\`ProjectBinding::new\`] names it. It reads the file system, so it belongs on a blocking thread.
    pub(crate) fn project_binding(&self, root: &Path) -> ProjectBinding {
        let by_path = ProjectBinding::new(root);
        // A coordinator that was never told to open a store has no table.
        let Some(kernel_root) = self.root.get() else {
            return by_path;
        };
        let bound = folder_names::FolderNames::beside(kernel_root)
            .project_of(by_path.root(), by_path.digest());
        if let Some(known_as) = &bound.known_as {
            reportln!(
                "daemon: the folder at {} is the one that stood at {}: its memory is read and kept under that project",
                by_path.root().display(),
                known_as.display()
            );
        }
        by_path.with_digest(bound.digest)
    }

    pub(crate) async fn open(
        &self,
        root: PathBuf,
        policy: StoreOpenPolicy,
        cancel: CancellationToken,
    ) {
        let _ = self.root.set(root.clone());
`,
    ],
]);
edit("crates/daemon/src/kernel_routes/project.rs", [
    [
        "    /// `sha256(root)` as lower hex: the project identity Kernel review inputs and MemoryReviewer holds are scoped under.\n    pub(crate) fn digest(&self) -> &str {",
        `    /// This root's binding under the project of \`digest\`: its rows are filed and read under that digest, and its
    /// configuration and files stay those of the root. A prototype of the outside seat h270.
    pub(crate) fn with_digest(mut self, digest: String) -> Self {
        let Ok(scope) = ProjectScope::new(&digest) else {
            return self;
        };
        self.digest = digest;
        self.scope = scope;
        self
    }

    /// \`sha256(root)\` as lower hex: the project identity Kernel review inputs and MemoryReviewer holds are scoped under.
    pub(crate) fn digest(&self) -> &str {`,
    ],
]);
edit("crates/daemon/src/lib.rs", [
    [
        "        let open_loads = Arc::clone(&self.open_loads);\n        tokio::task::spawn_blocking(move || {\n            // The map holds one receiver, and each open that waits another.",
        "        let (open_loads, kernel) = (Arc::clone(&self.open_loads), Arc::clone(&self.kernel));\n        tokio::task::spawn_blocking(move || {\n            // The map holds one receiver, and each open that waits another.",
    ],
    ["                (\n                    load_config(&root),\n                    kernel_routes::ProjectBinding::new(&root),\n                )\n", "                (load_config(&root), kernel.project_binding(&root))\n"],
]);
console.log("applied");
