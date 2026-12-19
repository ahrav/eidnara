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
  drops spent tool output with `eidnara_reduce`. Setting `compaction.enabled` to `false` leaves the context window
  to the harness's own compaction and keeps the memory layer on. A native compaction setting that setup turned off
  stays off after Eidnara is turned off; see
  [Turning Eidnara off or removing it](#turning-eidnara-off-or-removing-it).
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
- Context management starts once a summarizer model is configured (`history_summarizer.module_model`, which
  `eidnara setup` asks for). Until then the harness keeps its own compaction.
- The daemon takes model credentials from the environment the harness runs in. With `AWS_PROFILE` set, the profile
  must resolve from the same `HOME`. When it does not, the daemon stays off and `eidnara daemon start` reports
  `harness_unavailable`.

## Turning Eidnara off or removing it

While Eidnara manages the context window, setup turns off OpenCode's `compaction.auto` and OMP's
`compaction.enabled`, and while Eidnara memory is on it sets OMP's `memory.backend` to `off`. These settings stay
off after Eidnara is turned off or removed, and while they are off no compaction manager runs. Restore them by hand
before removing anything:

1. Set `"enabled": false` in the active user config: `eidnara/eidnara.jsonc` under `$XDG_CONFIG_HOME`, or under
   `~/.config` when that variable is unset, or `eidnara/eidnara.json` there when no `.jsonc` exists. Keep this
   setting until every registration below is gone.
2. OpenCode: set `compaction.auto` to `true` in the config file that sets it to `false`, or unset
   `OPENCODE_DISABLE_AUTOCOMPACT`. `eidnara doctor --harness opencode`, run from the project directory, names the
   file it finds. Setup also set `compaction.prune` to `false`, OpenCode's default; set it back to `true` if you
   used it. If setup removed your `@tarquinen/opencode-dcp` plugin entry, restore it. If setup added
   `context-window-monitor`, `preemptive-compaction`, and `anthropic-context-window-limit-recovery` to an
   oh-my-opencode `disabled_hooks` list (nested under `"[opencode]"` in `omo.json(c)`), remove the names you did
   not disable yourself.
3. OMP: run `omp config set compaction.enabled true`, and when `compaction.strategy` is `off`, also
   `omp config set compaction.strategy <strategy>`. For memory, run `omp config set memory.backend <backend>` with
   the backend setup named when it asked to turn memory off. These commands write the global OMP config; a project
   `.omp/config.yml` or a `PI_CONFIG_FILES` file can still set the value, and `eidnara doctor --harness omp` names
   those files.
4. Restart the harness and check the value it resolves: `opencode debug config`, run in each project directory,
   shows `compaction.auto`, and `omp config get compaction.enabled --json` shows OMP's flag. `eidnara doctor`
   reads only some of the config sources a harness loads, so a run without warnings does not show that native
   compaction is on.

Pi needs no restore step: setup writes only its package entry. To remove Eidnara:

- OpenCode: remove the `@eidnara/opencode` entry from every `plugin` list OpenCode loads: `opencode.json` or
  `opencode.jsonc` and `tui.json` or `tui.jsonc` in the OpenCode config directory, project configs, the
  `OPENCODE_CONFIG` file, and `OPENCODE_CONFIG_CONTENT`.
- Pi: remove the Eidnara entry from `packages` in `settings.json` in the Pi agent directory, which is
  `$PI_CODING_AGENT_DIR` when it is set and `~/.pi/agent` otherwise.
- OMP: run `omp plugin uninstall @eidnara/pi`.
- Run `eidnara daemon stop`. Once no harness loads the plugin, deleting `eidnara/` under `$XDG_DATA_HOME`, or
  under `~/.local/share` when that variable is unset, deletes the stored memory, and deleting the user config's
  `eidnara/` directory deletes the configuration, including `enabled: false`.

## Configuration

The user configuration is `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`; its schema is
[`assets/eidnara.schema.json`](assets/eidnara.schema.json). The defaults are the measured configuration. The keys a
user is most likely to change:

| Key | Default | Effect |
|---|---|---|
| `memory.enabled` | `true` | cross-session memory as a whole |
| `memory.auto_capture` | `true` | extraction of the user's statements after each turn, with the session's model, and the background call that sorts stored statements into standing rules and remarks; a Pi session on a Pi virtual model needs the summarizer chain for both |
| `memory.auto_inject.enabled` | `true` | the `<project-memory>` block at the start of a session |
| `memory.injection_budget_tokens` | `4000` | the block's size, from 500 to 20,000 |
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
