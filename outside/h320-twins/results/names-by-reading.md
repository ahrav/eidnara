# The names outside a data root, by reading

A helper of seat h320 searched the sources at `b21f05bf5` (non-test code) for every name of a temporary file, a shared
memory object, a socket, a lock or a file under a home or a project directory. Its answer stands below as it gave it.
The measured list of the same question is `org1/shared.tsv`.

**Answer.** Every daemon-side name I traced is built from the data root (`<XDG_DATA_HOME>/eidnara/...` or `<XDG_DATA_HOME>/.eidnara-coordination`). So the setup socket, connection file, lock files, run records, SQLite temp directory, and shared-memory objects do not collide between the twins. The names that do collide are client-side: the plugin log under the OS temp directory, the user and harness config files, and the project-level OpenCode config files that setup and doctor can rewrite. Two fixed memfd names are identical too, but they create no namespace entry.

**1. Temporary files and directories**

- `packages/opencode-plugin/src/shared/data-path.ts:56`: `return path.join(os.tmpdir(), \`eidnara-${owner}\`);` The inputs are TMPDIR and the uid. The plugins and CLI use it. **SAME.**
- Log file: `data-path.ts:71`: `return path.join(getEidnaraTempDir(harness), "eidnara.log");`. The writer is `packages/opencode-plugin/src/shared/logger.ts:215` (`const logFile = getEidnaraLogPath();`), which appends with `O_APPEND` (`logger.ts:169`) and rotates to `.1` (`logger.ts:199`). **SAME.** Both twins append to, and rotate, one file per harness.
- History-summarizer directory: `data-path.ts:83`: `path.join(getEidnaraTempDir(harness), "history_summarizer")`. The only users are readers in `packages/cli/src/lib/diagnostics-opencode.ts:376`. **SAME name; I found no writer.**
- Issue reports: `packages/cli/src/lib/logs-opencode.ts:135`: `directory: options.directory ?? tmpdir(),` (same in `logs-pi.ts:138`; `doctor-pi.ts:144`: `reportDirectory: tmpdir,`). `packages/cli/src/lib/public-report.ts:313`: `const stem = join(file.directory, \`${file.name}-${formatTimestamp(file.now)}\`);`. `packages/cli/src/lib/fs-utils.ts:24`: `writeFileSync(path, data, { flag: "wx", mode: 0o600 });`. The name is `eidnara-issue-YYYYMMDD-HHMMSS.md`. On `EEXIST` it tries `-2`, `-3`. **SAME candidate name.**
- Random names, **DIFFERENT**:
  - `packages/pi-plugin/src/subagent-runner.ts:456`: `mkdtempSync(join(tmpdir(), "eidnara-pi-prompt-"))`.
  - `packages/opencode-plugin/src/hooks/context/memory-capture-native.ts:400`: `mkdtempSync(join(privateRootParent(), "eidnara-capture-"))`.
  - `data-path.ts:223`: `mkdtempSync(path.join(os.tmpdir(), "eidnara-test-db-backstop-"))`, used only under `bun test`.
  - `crates/host-runtime/src/model_execution/subprocess.rs:1642`: `PrivateDir::create` adds 8 random bytes, the pid, and a boot tag under the state root.
  - `crates/lease/src/lib.rs:612-615`: `tempfile::Builder::new().prefix(&creation_prefix(path)).rand_bytes(CREATION_SUFFIX).make_in(parent, …)`, where `parent` is the lease root under the kernel store.
- Other Rust `temp_dir`/`tempfile` hits are in test modules or test fixtures (`crates/portable-gateway/src/identity.rs:273`), or in `crates/power-cut`, a dev-dependency only.
- `crates/daemon/src/lib.rs:20881`: `name_sqlite_temporary_directory` sends SQLite temp files to `<data root>/eidnara/sqlite-tmp` (called at `serve.rs:1957`). **DIFFERENT.**

**2. Shared memory and memfd**

- `crates/shm-transport/src/backend/retained.rs:348`: `let fd = sys::memfd_create(c"shm-transport")`. Ring pool objects use this. **SAME string.** The memfd is anonymous and reaches the client by fd passing.
- `crates/host-runtime/src/local_embeddings/inference.rs:154`: `rustix::fs::memfd_create("host-onnxruntime", …)`. **SAME string, anonymous.**
- `packages/shm-native/src/setup.rs:669` sits in `mod tests` (line 613). `crates/shm-transport/src/backend/sys.rs:28-32` is the wrapper.
- I found no `shm_open`, `shm_unlink`, `/dev/shm`, or `MFD_` name in production. The `docs/properties/shm-transport/` files describe an older macOS `shm_open` path that the current source does not contain.

**3. Sockets, abstract names, TCP**

- `crates/host-runtime/src/instance.rs:196`: `pub(crate) const SETUP_SOCKET_NAME: &str = "setup.sock";`. It is joined under `<data root>/eidnara/run` (`instance.rs:206-212`) at `runtime.rs:856` and bound by `setup_socket.rs:32` (`bind_owner_only`). **DIFFERENT.**
- Clients read the path from `connection.json`: `packages/shm-native/src/setup.rs:153`: `let address = SocketAddrUnix::new(path)?;` and `packages/opencode-plugin/src/shared/host-client/connection-file.ts:425`: `const setupSocket = record.setup_socket;`. **DIFFERENT.**
- Abstract sockets: none. I searched for `abstract`, leading NUL, and `"@`-prefixed names.
- TCP: no production Rust listener or loopback address. The TypeScript RPC server binds `packages/opencode-plugin/src/shared/rpc-server.ts:134-137`: `Bun.serve<WsData>({ port: 0, hostname: "127.0.0.1",`. The kernel picks the port, and the port file lives in `rpc-utils.ts:43-44`: `join(storageDir, "rpc", projectHash(directory))`, under the data root. **DIFFERENT.**

**4. Locks, pid records, run records**

- `crates/host-runtime/src/lifecycle.rs:48-49`: `coordination_dir_path` = `data_dir_path(...)?.join(COORDINATION_DIR_NAME)`. `lifecycle.rs:30`: `TRANSACTION_LOCK_NAME = "transaction.lock"`; `lifecycle.rs:33`: `LIFETIME_LOCK_NAME = "lifetime.lock"`. Both are flocked (`lifecycle.rs:192`, `:407`). **DIFFERENT.**
- `instance.rs:19`: `CONNECTION_FILE_NAME = "connection.json"`; `lifecycle.rs:24`: `LIFECYCLE_RECORD_NAME = "host-lifecycle.json"`. Both sit in `<data root>/eidnara/run`. **DIFFERENT.**
- `crates/kernel/src/open.rs:391-392`: `FileLeaseStore::new(root.join("leases"))` and `LeaseKey::new("eidnara-kernel", "sqlite", "kernel")`. The root comes from `storage_init` (`serve.rs:1820`, which uses `managed_dir_path`). **DIFFERENT.** I did not trace every store descriptor to its file.
- `crates/kernel/src/commit_record.rs:125`: `rfs::flock(&self.file, FlockOperation::NonBlockingLockExclusive)` on `acknowledged-commits` (`commit_record.rs:42`), in the store root. **DIFFERENT.**
- Model-execution registry: `subprocess.rs:2921` `StateRoot::resolve` joins `managed_dir_path`. **DIFFERENT.**
- TypeScript has no `flock`, `lockf`, or `.lock` file in production. RPC port files embed the pid and a random instance id (`rpc-server.ts:109`). **DIFFERENT.**

**5. XDG and HOME paths**

- `crates/host-runtime/src/instance.rs:157-158` reads `XDG_DATA_HOME` and `HOME`; `instance.rs:183` falls back to `home.join(".local").join("share")`. **DIFFERENT.**
- User config: `crates/daemon/src/config.rs:1384-1385` reads `XDG_CONFIG_HOME` and `HOME`. The file is `eidnara/eidnara.jsonc` (`packages/cli/src/lib/paths.ts:218`, `getSharedUserConfigPath`). Setup writes it (`packages/cli/src/commands/setup-opencode.ts:914`). **SAME.** Both daemons read one file. A `host.connection_file` in it would point both clients at one daemon.
- OpenCode config directory: `packages/cli/src/lib/paths.ts:28`, `getOpenCodeConfigDir`: `OPENCODE_CONFIG_DIR`, else `$XDG_CONFIG_HOME/opencode`, else `~/.config/opencode`. **SAME.**
- Pi agent directory: `paths.ts:184-187`: `PI_CODING_AGENT_DIR` or `~/.pi/agent`. Read by `packages/cli/src/lib/pi-settings.ts:38-49`. **SAME.** I found no direct product write to `settings.json`.
- `XDG_CACHE_HOME`: `data-path.ts:242-247` defines `getCacheDir` and `getOpenCodeCacheDir`. No production caller.
- `XDG_RUNTIME_DIR`, `XDG_STATE_HOME`, `dirs::`: no production hit. The only `XDG_RUNTIME_DIR` hit is `crates/daemon/examples/eval_runner/suite_d.rs:667`.
- `crates/portable-gateway/src/lib.rs:282`: `home: std::env::home_dir()`, read for project mapping (`identity.rs:207-212`). **SAME input, no file.**
- `os.homedir()` reads, all read-only: `conflict-detector.ts:541-543` (`~/.omo`), `memory-capture-native.ts:200` (`~/.claude/CLAUDE.md`), `subagent-runner.ts:128`.
- OpenCode database: `data-path.ts:46-50` `getOpenCodeDbPath()` uses the client's `XDG_DATA_HOME`. `packages/opencode-plugin/src/features/context/compaction-marker.ts:184` opens it writable, `:188` sets WAL, `:384-386` deletes rows. **Conditional:** SAME when both clients share an `XDG_DATA_HOME`.

**6. Project directory and harness directories**

- `packages/opencode-plugin/src/shared/conflict-fixer.ts:60-61` `writeFileAtomicSync(target, text)`, reached at `conflict-fixer.ts:158`. `setup-opencode.ts:903` and `:938` call `fixConflicts(process.cwd(), …)`, and `doctor-opencode.ts:746` calls it with `cwd`. Editable layers include `<project>/opencode.json(c)` and `<project>/.opencode/opencode.json(c)` (`conflict-detector.ts:308-314`). Writes happen only on repair. **SAME name** for twins with the same project path.
- `data-path.ts:151-152`: `mkdirSync(eidnaraDir, …); writeFileAtomicSync(gitignorePath, next);` writes `<project>/.eidnara/.gitignore`. No production caller.
- `data-path.ts:167`: `<project>/.eidnara/context/history_summarizer`. Diagnostics only. No writer found.
- `crates/daemon/src/confined_path.rs:17`: `const PROTECTED_COMPONENTS: [&str; 2] = [".eidnara", ".git"];`. No production Rust write into a project `.eidnara` found.
- Memory capture writes `opencode.json` into its random `eidnara-capture-*` directory (`memory-capture-native.ts:329`). **DIFFERENT.**
- Harness writes with fixed names: `packages/cli/src/adapters/opencode.ts:75,102,112` (`writeFileAtomic(file, …)` to the OpenCode config); `packages/opencode-plugin/src/shared/tui-preferences.ts:27,33,226` (`tui-preferences.jsonc`). **SAME.**
- `summarizer-off-notice.ts:91` uses the data root. **DIFFERENT.**

**Excluded:** `packages/e2e-tests` (`ab-eval/sandbox.ts:70`, `/dev/shm/abst.XXXXXX`; `rust-runner/hermetic-host.ts:48`, `direct-host-control.sock`) and `scripts/` (`mkdtempSync` under `tmpdir()`) are test or build code. All of them use random names or a data root.

**Same name for both twins**

1. `<os.tmpdir()>/eidnara-<uid>/<harness>/eidnara.log` and `eidnara.log.1` (`data-path.ts:56,71`; `logger.ts:169,199,215`).
2. `<os.tmpdir()>/eidnara-<uid>/<harness>/history_summarizer` (`data-path.ts:83`; no writer found).
3. `<os.tmpdir()>/eidnara-issue-YYYYMMDD-HHMMSS.md` and `eidnara-pi-issue-…` (`public-report.ts:313`; `fs-utils.ts:24`).
4. `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc` (`paths.ts:218`; `config.rs:1384`).
5. OpenCode config: `opencode.json(c)` and `tui-preferences.jsonc` (`paths.ts:28`; `adapters/opencode.ts:75-112`; `tui-preferences.ts:27,33`).
6. `$PI_CODING_AGENT_DIR/settings.json` or `~/.pi/agent/settings.json` (`paths.ts:184-187`; read only).
7. `<project>/opencode.json(c)` and `<project>/.opencode/opencode.json(c)` (`conflict-fixer.ts:158`; repair only).
8. `<project>/.eidnara/eidnara.jsonc` (`config-paths.ts:60`; read only).
9. memfd `shm-transport` (`retained.rs:348`) and `host-onnxruntime` (`inference.rs:154`): identical strings, no namespace entry.
10. `/proc/eidnara-workspace` (`identity.rs:16`; read-only probe).
11. `~/.omo` and `~/.claude/CLAUDE.md` (read only).
12. Conditional: `<client XDG_DATA_HOME>/opencode/opencode.db` with its `-wal` and `-shm` files (`data-path.ts:46`; `compaction-marker.ts:184`).

**Not verified:** every store path under the kernel and storage roots, and any product write to pi `settings.json`.
