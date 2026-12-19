# Eidnara

Eidnara continuously turns project history, context, and artifacts into a trusted, evolving model of project knowledge.

It runs beside a coding agent as a local daemon and a harness plugin. The agent keeps what a user told it across
sessions, and a long session keeps working inside its context window.

## What it does

- **Project memory.** After each turn the plugin has the session's model extract what the user stated: standing
  rules, open work, and the documents the user named. A later session of the same project starts with those
  statements, word for word, in a `<project-memory>` block of at most 4,000 tokens by default. When the block is
  over its budget it admits standing rules ahead of remarks about one piece of work. When it leaves out a standing
  rule or open work and room remains for a notice, it ends with a notice that `eidnara_search` returns the entries
  left out. Dropped file and document lines raise no notice, and a budget too small for the notice beside one
  entry gives none, so a block without the notice can still leave entries out.
- **Scope and lifetime.** Statements are kept per project. A Pi session's project is the Git worktree root of its
  working directory, or that directory outside a repository, and an OpenCode session's project is the directory
  OpenCode reports for it. A preference stated in one project, such as "no red or green in charts", reaches the
  block of that project's sessions only. A standing rule stated with a time limit, such as "for this week, skip
  the slow e2e suite" or "until Friday, don't push to main", is kept with those words and no expiry, and it stays
  eligible for the block after the limit passes. When a rule no longer applies, run
  `/eidnara-memory-mark mark_stale <object_id>` in the harness with the rule's `mem_` id, which starts its line in
  the block and appears in `eidnara_search` results. A stale rule leaves the block.
- **Search.** The agent reaches every stored memory through the `eidnara_search` tool, and edits memory through
  `eidnara_memory`.
- **Context management.** Earlier turns of a long session are folded into a summarized history, and the agent
  drops spent tool output with `eidnara_reduce`. Setting `compaction.enabled` to `false` keeps the harness's own
  compaction and leaves the memory layer on.
- **One local store.** The daemon, `eidnara-host`, keeps everything under the user's data directory on the machine.
  Text is redacted for secrets before it is stored. Eidnara's model calls go through the harness's own provider and
  credentials.

## Supported harnesses and platform

| Harness | Package | State |
|---|---|---|
| Pi 1.8.0 or a later 1.x (`@earendil-works/pi-coding-agent`); CI tests 1.10.0 | `@eidnara/pi` | supported |
| OpenCode 1.19.6 | `@eidnara/opencode` | supported |
| Oh My Pi | `@eidnara/pi` | set up by `eidnara setup --harness omp` |

The native payload targets Linux x64 with glibc 2.28 or newer and kernel 4.18 or newer. Node.js 24.15 or newer is
required.

## Install

The packages are at version 0.1.0 and are installed from tarballs built from this repository. They are not on the
npm registry.

Build prerequisites: Rust 1.98 (`rust-toolchain.toml` selects it), [Bun](https://bun.sh) 1.3.14, Node.js 24.18, and
`npm`.

```bash
bun install --frozen-lockfile

# The daemon and the shared-memory addon.
cargo build --release -p daemon --bin eidnara-host --locked
bun run --cwd packages/shm-native build:native

# The TypeScript packages, then the native payload with its locked inputs
# (an embedding model, its tokenizer, and ONNX Runtime; about 600 MB).
bun run build
bun run inputs:fetch
bun run payload:release

# Five tarballs.
mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
done
```

`bun run smoke:tarballs` runs the same packing, installs the tarballs into a scratch project, and checks that the
daemon's embedding lane reports ready. CI runs it on every change to the native packages.

Install the tarballs into a directory of their own. Save this as `package.json` there, with `T` replaced by the
absolute path of `dist-tarballs`. The two `overrides` entries make the plugins resolve the shared-memory addon and
the native payload from the tarballs:

```json
{
  "name": "eidnara-install",
  "private": true,
  "dependencies": {
    "@eidnara/cli": "file:T/eidnara-cli-0.1.0.tgz",
    "@eidnara/pi": "file:T/eidnara-pi-0.1.0.tgz",
    "@eidnara/opencode": "file:T/eidnara-opencode-0.1.0.tgz"
  },
  "overrides": {
    "@eidnara/shm-native": "file:T/eidnara-shm-native-0.1.0.tgz",
    "@eidnara/host-linux-x64-gnu": "file:T/eidnara-host-linux-x64-gnu-0.1.0.tgz"
  }
}
```

```bash
npm install
export PATH="$PWD/node_modules/.bin:$PATH"
```

For Pi, register the installed package by its path and let `doctor` write the default configuration:

```bash
pi install "$PWD/node_modules/@eidnara/pi"
eidnara doctor --harness pi --force
```

For OpenCode, install the pinned release with npm (`npm install -g opencode-ai@1.19.6`): the daemon runs model calls
with that package's `bin/opencode.exe`, whose SHA-256 the harness closure pins. `eidnara setup --harness opencode`
registers the plugin by the `file://` URL of the `@eidnara/opencode` package installed beside the CLI, writes the
configuration, and asks for the summarizer model. Setup keeps an existing local entry that names a live
`@eidnara/opencode` package, so an upgrade into a different directory needs the old URL removed from every OpenCode
config that lists it (`opencode.json(c)`, `tui.json(c)`, project configs, the `OPENCODE_CONFIG` file, and
`OPENCODE_CONFIG_CONTENT`) first. To upgrade a running install: close every harness session that uses the daemon, install the
new tarballs and OpenCode, rerun setup, run `eidnara daemon stop`, and let the upgraded OpenCode make the first
demand. `eidnara daemon restart` reuses the running daemon's harness selection and reports `harness_unavailable` when
the new release does not qualify it. [`packages/cli/README.md`](packages/cli/README.md) describes every command, what
setup writes for each harness, and the daemon lifecycle.

The plugin starts the daemon when a session first needs it, and `eidnara daemon status` shows its state. The daemon
keeps about 1 GB under `$XDG_DATA_HOME/eidnara`: its own binary, the embedding model, and a verified copy of the
harness it runs model calls with.

What a fresh install does:

- Memory is on. A statement made in one session is delivered at the start of the next.
- A Pi session whose project root, as Pi resolves it from the working directory, is the home directory has a
  project only when the user configuration sets `"allow_home_project": true`; a project configuration cannot set
  it. Without a project, Pi skips its own turn checkpoint and memory extraction for the session, and its
  `eidnara_search`, `eidnara_memory`, and `eidnara_note` tools refuse to run. When Eidnara compaction is on, its
  passes still reach the daemon. While memory is on, Pi with a UI shows a warning about it once per process.
- Context management starts once a summarizer model is configured (`history_summarizer.module_model`, which
  `eidnara setup` asks for). Until then the harness keeps its own compaction.
- The daemon takes model credentials from the environment the harness runs in. With `AWS_PROFILE` set, the profile
  must resolve from the same `HOME`. When it does not, the daemon stays off and `eidnara daemon start` reports
  `harness_unavailable`.

## Turning Eidnara off or removing it

While Eidnara manages the context window, setup, `eidnara doctor --force`, and the plugin's conflict dialog in
OpenCode turn off OpenCode's `compaction.auto` and `compaction.prune`, and setup and `eidnara doctor --force` turn
off OMP's `compaction.enabled`. While Eidnara memory is on, setup and `eidnara doctor --force` also set OMP's
`memory.backend` to `off`. Turning Eidnara off or removing it leaves these settings as they are, so turn them back
on by hand. Pi needs no restore: setup and doctor write only its package entry and the Eidnara config.

1. Set `"enabled": false` in the user config: `eidnara/eidnara.jsonc` under `$XDG_CONFIG_HOME` when that is an
   absolute path, otherwise under `$HOME/.config`, or `eidnara.json` in that directory when only that file exists.
   The user config alone sets `enabled`. A session reads it when it starts, so restart running sessions. With
   `enabled: false` the plugins run no Eidnara hooks and register no tools, so the native settings come back on
   without a second context manager running beside them.
2. OpenCode: `compaction.auto` stays off while `OPENCODE_DISABLE_AUTOCOMPACT` is `true` or `1` in the environment
   that starts OpenCode, and while the config source that wins for that key holds `false`. Unset the variable, then
   set `compaction.auto` to `true` in that source. Setup writes the key to `opencode.jsonc`, or to `opencode.json`
   when only that file exists, in the OpenCode config directory: `$OPENCODE_CONFIG_DIR` when it is set, otherwise
   `opencode/` under `$XDG_CONFIG_HOME` or `~/.config`. The sources the OpenCode removal step below names can also
   set it. The `compaction.prune: false` that setup writes is OpenCode's default. OpenCode reads its config when it
   starts. In the output of `opencode debug config`, run in each project directory, `true` or no `compaction.auto`
   key means native automatic compaction is on, and `false` means a source still turns it off.
3. OMP: set `compaction.enabled` to `true`, and `memory.backend` to the backend you used before, in the config layer
   that sets each value. OMP merges project settings, such as `.omp/config.yml`, and the files `PI_CONFIG_FILES`
   names over its global config, `config.yml` in the OMP agent directory, so a project or overlay value wins. When
   the global config holds the value, `omp config set compaction.enabled true` and
   `omp config set memory.backend <backend>` write it. Setup named the backend when it asked to turn memory off, and
   `eidnara doctor` named it in its `memory.backend=<backend> duplicates Eidnara memory injection` line.
   `omp config get compaction.enabled --json` and `omp config get memory.backend --json`, run from each project
   directory, print the value OMP resolves there. Repeat this in each OMP profile (`OMP_PROFILE`) you use.

To remove Eidnara as well, take the plugin out of every source that registers it:

- OpenCode: remove the Eidnara entry from every `plugin` list. Setup writes the `file://` URL of the installed
  `@eidnara/opencode` package to `opencode.jsonc` (or `opencode.json`) and `tui.jsonc` (or `tui.json`) in the
  OpenCode config directory. OpenCode also reads `plugin` lists from `config.json`, `opencode.json(c)`, and
  `tui.json(c)` in `opencode/` under `$XDG_CONFIG_HOME` or `~/.config`; from `opencode.json(c)` and `tui.json(c)` in
  `$OPENCODE_CONFIG_DIR`, in `.opencode` directories in the project, its parents, and the home directory, and in the
  project directory and its parents; from the `OPENCODE_CONFIG` and `OPENCODE_TUI_CONFIG` files; and from
  `OPENCODE_CONFIG_CONTENT`. `opencode debug config`, run in each project directory, lists the server plugins
  OpenCode loads; check the `tui.json(c)` files by hand.
- Pi: `pi list`, run in each project directory, shows user and project packages. Remove the Eidnara package with
  `pi remove <source>`, adding `-l` for a project package. Setup writes `npm:@eidnara/pi` to `settings.json` in the
  agent directory (`$PI_CODING_AGENT_DIR`, or `~/.pi/agent`), and the install steps above register the package
  path. Pi also loads extensions named in an `extensions` entry of either settings file, placed in `extensions/` in
  the agent directory or `.pi/extensions/` in a trusted project, or passed with `-e`.
- OMP: run `omp plugin uninstall @eidnara/pi` in each OMP profile where `omp plugin list` shows it.

Then close every session and run `eidnara daemon stop`. Keep the user config with `enabled: false`: without it
`enabled` defaults to `true`, and a registration left in any source turns Eidnara back on. The stored memory and the
daemon's files are in `eidnara/` under `$XDG_DATA_HOME` when that is an absolute path, otherwise under
`$HOME/.local/share`; deleting that directory deletes the memory for good.

## Configuration

The user configuration is `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`; its schema is
[`assets/eidnara.schema.json`](assets/eidnara.schema.json). The defaults are the measured configuration. The keys a
user is most likely to change:

| Key | Default | Effect |
|---|---|---|
| `memory.enabled` | `true` | cross-session memory as a whole |
| `memory.auto_capture` | `true` | extraction of the user's statements after each turn, with the session's model, and the background call that sorts stored statements into standing rules and remarks; a Pi session on a Pi virtual model needs the summarizer chain for both |
| `memory.auto_inject.enabled` | `true` | the `<project-memory>` block at the start of a session |
| `memory.injection_budget_tokens` | `4000` | the block's token budget, from 500 to 20,000 inclusive; a number outside that range uses the default. When this key is absent or not a number, the daemon reads the deprecated `memory.budget_tokens` against the same range |
| `memory.auto_search.enabled` | `true` | a search hint beside a user message when a stored memory matches it |
| `compaction.enabled` | `true` | Eidnara's management of the context window |
| `history_summarizer.module_model` | unset | the model the daemon summarizes history with |

Keys marked user-only in the schema are read from the user file alone.

## Model calls Eidnara adds

| Call | When | Model |
|---|---|---|
| Memory extraction | after a turn, in the background | the summarizer chain, or the session's model when it is a provider model; a Pi virtual model names none, so a Pi session on one extracts only with a chain of provider models |
| Standing or remark sorting | when the capture queue drains, in the background; up to 40 statements a call | the same |
| History summarization | when a session's history is folded | `history_summarizer.module_model` |

On public evaluation data the extraction costs about 0.05 USD per user turn with a large model, and the sorting
about 0.002 USD per session. Both run after the agent's reply.

## What the measurements say

Measured on public coding-agent histories, replayed through the real Pi agent loop:

- Probes about standing statements, open work, and named documents, asked late in 54 held-out projects of 15 or
  more sessions: Pi alone answers 8% correctly, Pi with Eidnara 80%, and Pi with the answer in its prompt 98%.
- The same probes on the ten projects of more than 1,000 turns: 73% with Eidnara.
- A pasted log with a sentence that names an identifier is the main loss: the turn is stored for 11% of such
  probes.

`docs/ROADMAP.md` ranks the remaining losses.

## Repository layout

| Path | Holds |
|---|---|
| `crates/daemon` | the daemon: capture, memory composition, search, history folding |
| `crates/kernel`, `crates/memory-store`, `crates/storage` | the stores |
| `crates/host-runtime`, `crates/shm-transport`, `packages/shm-native` | the host process and the shared-memory channel between plugin and daemon |
| `packages/pi-plugin`, `packages/opencode-plugin` | the harness plugins |
| `packages/cli` | `eidnara setup`, `doctor`, `daemon`, `review` |
| `packages/e2e-tests` | end-to-end suites against real harness processes |
| `docs/host-wire-protocol.md` | the wire contract between plugin and daemon |
| `docs/properties/` | property catalogs with their evidence |

## Development

```bash
bun run check:repo                                   # typecheck, lint, tests, and build of every package
cargo test --locked -p daemon                        # the daemon's suite
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
```

`.github/workflows/ci.yml` is the source of truth for required checks. `AGENTS.md` and `REVIEW.md` state how
changes are made and reviewed. `docs/DECISIONS.md`, `docs/SPEND.md`, and `docs/ROADMAP.md` are the project's records.

## License

MIT. Third-party notices for the native payload are in `packages/host-linux-x64-gnu/NOTICE`.
