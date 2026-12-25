# Eidnara

Eidnara continuously turns project history, context, and artifacts into a trusted, evolving model of project knowledge.

It runs beside a coding agent as a local daemon and a harness plugin. The agent keeps what a user told it across
sessions, and a long session keeps working inside its context window.

## What it does

- **Project memory.** After each turn the plugin has the summarizer model extract what the user stated: standing
  rules and open work. In a Pi session working in the project's root, the daemon also records the project files
  that a user message named and the agent then opened with `read` or named in a `bash` command: paths of at most
  256 bytes of ASCII letters, digits and `._-/+@`, up to eight from one model request and 64 a session. Once this is
  saved in the background, a later session of the same project may start with those statements, word for word, and a
  list of those files, in a `<project-memory>` block of at most 4,000 tokens by default. An open session keeps its
  block while every line in it still stands: what another session adds comes in when the block is next built, and
  `eidnara_search` finds it before that. When the block is over its
  budget it tries the file and document lines first, then the lasting statements, newest first and with those that a
  model has sorted as remarks about one piece of work last among them, and then the open work, newest first, in the
  room that is left, up to a quarter of the budget. When it leaves out a standing rule or open work and room remains
  for a notice, it ends with a notice that `eidnara_search` returns the entries left out. Dropped file and document
  lines raise no notice, and a budget too small for the notice beside one entry gives none, so a block without the
  notice can still leave entries out.
- **What stays out of the block.** The block takes what you state in plain sentences. With the default settings a rule
  set out in another way reaches `eidnara_search` at most: for example a rule in a list, in a heading or in a quoted
  line, a rule that comes after a line of yours ending in a colon, a rule typed directly behind a file as in
  `pi @notes.txt "..."`, a sentence that touches a code fence with no empty line between, or a rule put as a question,
  such as "Could you always run the tests before committing?". So does any rule in a message of more than 16 KiB, such
  as one with a pasted log. When you accept the agent's proposal in a word, memory may keep your reply, but not the
  convention you agreed to. The cure is the same each time: state the rule in a message of its own, as a plain sentence
  that starts with an ordinary word and holds no question mark. `memory.statement_reading.enabled` in the user
  configuration can bring a rule into the block out of such a question, and from a list or after a colon where the
  message holds no other block of text, if the reading finds it to be your statement; a rule typed behind a file stays
  out with it on as well. It normally adds one
  model request for each whole message it reads, and a failure or a restart can lead to another. It is off by default:
  when we compared the capture readings together, the agent followed 66 % of the rules typed in long projects with them
  on and 74 % with them off, and a review of their code left findings open (`docs/DECISIONS.md`, D11).
- **Scope and lifetime.** Statements are kept per project. A Pi session's project is the Git worktree root of its
  working directory, or that directory outside a repository, and an OpenCode session's project is the directory
  OpenCode reports for it. A preference stated in one project, such as "no red or green in charts", reaches the
  block of that project's sessions only. A standing rule stated with a time limit, such as "for this week, skip
  the slow e2e suite" or "until Friday, don't push to main", is kept with those words and no expiry, and it stays
  eligible for the block after the limit passes. `/eidnara-memory-mark list` in the harness shows the memories stored
  for the project, a few a page: each one's object id, whether it can enter the block, and how its text starts. A
  page number or words to look for may follow `list`. Both cover one read of the newest rows, which the daemon
  bounds: the list says when older rows were not read, and no page and no word reaches those. Rejected, contradicted
  and quarantined memories and the named files are not listed. When a rule no longer applies, run
  `/eidnara-memory-mark mark_stale <object_id>` with its id. For a rule that can enter the block the first answer
  only names the change, and nothing is written until you confirm it: in Pi's dialog, or by running the command that
  the answer gives, which ends in `--yes`. A stale rule leaves the block and stays listed, and stating it again can
  store it as a new rule. After `explicit_reject` no read shows the memory. If it is a rule of yours that capture had
  approved for the block, the same words stated again are normally kept out as well; a memory stored for search alone
  is only hidden. To take a rejection back, run the command that the reply to it names, then state the rule again: it
  is normally stored as a new memory with its own id. That command is refused if the memory has no valid approval.
  In OpenCode the answers of Eidnara's commands are no part of the conversation. In its terminal they open through
  Eidnara's terminal plugin. An answer that comes while the terminal shows another session or an open dialog waits
  until that is over, and of one command in one session the newest waits alone. Where no terminal has shown it at
  once, or none has the plugin, a notice names the outcome alone, and of `/eidnara-status` and the list of memories
  only whether they could be read. Every other client of OpenCode gets the answer as the text of a failed request,
  also when the command succeeded: the web app shows it as its error message, under a title that says that sending
  failed, and puts the command back into the input if nothing was typed there since, and `opencode run` prints it
  behind `Error:`, or in the `error` field of one JSON line with `--format json`, and exits with 1. The text says what
  was done, and neither the title nor the exit status does. `/eidnara-aug` alone returns no text when it succeeds: it
  sends your prompt, and the agent's turn follows. For scripts, `eidnara doctor` exits with 1 on a failure.
  When you change a convention that a document of the project states, change the document too: Eidnara does not compare
  the two, and a session can be given both.
- **Search.** The agent searches stored memory through the `eidnara_search` tool, including the statements and
  open work a block leaves out. A rule marked stale leaves the block and the tool's ranked results; for a question of
  more than 16 words, and while ranked search is not available, the tool reads the stored rows and can still return it.
  The list of named files is not searchable. On Pi the tool searches the session's project, the one its block and
  capture use. On OpenCode it searches the project of the Git worktree root that holds the session's directory, or of
  that directory outside a repository, while the block and capture use the directory itself, so a session started below
  a checkout's root searches another project than its block and capture use. A question of more than 16 words is
  searched by its first 16 different words of two letters or more, and the answer says when it left some out. A
  question may have at most 4,096 bytes and 512 tokens. The search by words takes a run of letters with no space in it
  as one word, so in Chinese or Japanese text it finds a whole clause and no word inside one.
  The agent edits memory through `eidnara_memory`, which binds the same project as `eidnara_search`.
- **Context management.** Earlier turns of a long session are folded into a summarized history, and the agent
  drops spent tool output with `eidnara_reduce`. Setting `compaction.enabled` to `false` stops Eidnara's folding and
  leaves the memory layer on; the harness's own compaction then runs as its settings stand, and
  [Turning Eidnara off](#turning-eidnara-off) lists the settings Eidnara changes.
  While Eidnara folds a Pi session, `/compact` removes the turns that are already folded or is cancelled, and
  instructions typed after it are not used. A warning then says so where Pi has an interface; its print and JSON
  modes show none. No warning comes where Pi refuses the command ("Nothing to compact", "Already compacted"),
  where it is interrupted, or where Pi compacts by itself and uses the instructions, as it can after a request
  Eidnara could not fold.
- **One local store.** The daemon, `eidnara-host`, keeps everything under the user's data directory on the machine.
  Text is redacted for secrets before it is stored. Eidnara's model calls go through the harness's own provider and
  credentials. No command erases one saved statement or the memory of one project: a mark can take a memory out of the
  block and of search and leaves its text in the store, and deleting a session keeps the statements saved from it. The
  harness's own transcripts and any backup of yours are outside the store.
  On Pi a fold is also written into Pi's own session file: the summarized history and the project documents of the
  session-start message, without the project memory. `/share`, `/export` and `/bug` carry that text with the session.
  While the daemon is down, or a request goes out that it could not serve, the agent of a folded Pi session has that
  text and no project memory, and a rule given early in the session can be missing until the next request the daemon
  serves. A fold that an earlier version of Eidnara wrote holds the project memory of that day as well: while it is the
  session's latest, the agent has that memory at such a time and Pi's own compaction can read it, and the file keeps it
  also behind a later fold.

## Supported harnesses and platform

| Harness | Package | State |
|---|---|---|
| Pi 1.8.0 or a later 1.x (`@earendil-works/pi-coding-agent`); CI tests 1.10.0 | `@eidnara/pi` | supported |
| OpenCode 1.19.6 | `@eidnara/opencode` | supported |

The native payload targets Linux x64 with glibc 2.28 or newer and kernel 4.18 or newer. Node.js 24.15 or newer is
required.

In a container the daemon and its store are inside it, under `$XDG_DATA_HOME`, which is `~/.local/share` where it is not
set. A container that is removed or built anew takes the memory with it, so keep that directory on a volume that the
container's user owns. Eidnara tells projects apart by their path: two projects that are each mounted at `/work` have
one memory in one volume. Mount each at a path of its own, or give each a volume. Run one container at a time on a
volume, since a second one can join the daemon of the first, which reads the project files in its own container. An
image with musl, such as Alpine, is not supported.

Outside a container too the path is what counts. A project that is moved or renamed, or whose home directory has another
name on a new machine, begins without its statements; they stay in the store, no command moves them, and a link at the
old path does not bring them back. To take the memory to another machine, run `eidnara daemon stop` on both, remove
`$XDG_DATA_HOME/eidnara/context` there, and put a whole copy of the one here in its place, made with `cp -a` or the
like. A file of the former store that stays beside the copy can damage it.

## Install

The packages are at version 0.1.0 and are installed from tarballs built from this repository. They are not on the
npm registry.

Build prerequisites: Rust 1.98 (`rust-toolchain.toml` selects it), [Bun](https://bun.sh) 1.3.14, Node.js 24.24, and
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
the native payload from the tarballs, so both have to stay:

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

The `export` below holds for this terminal alone. Put it into your shell's profile with the directory's full path in
place of `$PWD`: Eidnara's notices come later, and they ask you to run `eidnara`.

```bash
npm install
export PATH="$PWD/node_modules/.bin:$PATH"
```

To install rebuilt tarballs over an earlier install in the same directory, remove both `node_modules` and
`package-lock.json` there before you run `npm install`: a rebuilt tarball keeps its file name, and npm 11.21.3 kept the
earlier build without an error when neither was removed, and also when `node_modules` alone was.

For Pi, register the installed package by its path and let `doctor` write the user configuration. The file it writes
names no setting. To upgrade into another directory, run `pi remove` with the old path first, or the old release runs:

```bash
pi install "$PWD/node_modules/@eidnara/pi"
eidnara doctor --harness pi --force
```

The daemon's own Pi model calls run from a verified copy of Pi 1.10.0 installed with
`npm install -g @earendil-works/pi-coding-agent@1.10.0` and run by Node.js 24.24.0; a Pi session from another
install reaches the daemon without that copy, and the plugin log names the reason.

For OpenCode, install the pinned release with npm (`npm install -g opencode-ai@1.19.6`): the daemon runs model calls
with that package's `bin/opencode.exe`, whose SHA-256 the harness closure pins. `eidnara setup --harness opencode`
registers the plugin by the `file://` URL of the `@eidnara/opencode` package installed beside the CLI, writes the
configuration, and asks for the summarizer model. Setup keeps an existing local entry that names a live
`@eidnara/opencode` package, so an upgrade into a different directory needs the old URL removed from every OpenCode
config that lists it (such as `opencode.json(c)`, `tui.json(c)`, project configs, the `OPENCODE_CONFIG` and
`OPENCODE_TUI_CONFIG` files, and `OPENCODE_CONFIG_CONTENT`) first. To upgrade a running install: stop every harness
process that uses the daemon, including an OpenCode server that `opencode attach` clients use, install the new
tarballs as described below the `npm install` step, install the new OpenCode, rerun setup, run `eidnara daemon stop`
with the harness's `HOME` and `XDG_DATA_HOME`, and let the upgraded OpenCode make the first demand. Where
the user configuration sets `host.connection_file`, the last two steps do not apply: have that daemon stopped, and the
upgraded one started, where it was started.
`eidnara daemon restart` reuses the running daemon's harness selection and reports `harness_unavailable` when the new
release does not qualify it. [The CLI's README](packages/cli/README.md) describes every command, what setup writes for
each harness, and the daemon lifecycle.

The plugin starts the daemon when a session first needs it, and `eidnara daemon status` shows its state. The daemon
stays up after the last session has ended; `eidnara daemon stop` ends it. It loads the embedding model when it finds
the two admission records of the search index, or when a client asks for the model itself. A standard installation has
neither, and `eidnara daemon status` then shows `local_embeddings` as `idle`, which is healthy. The daemon keeps about
1 GB under `$XDG_DATA_HOME/eidnara`: its own binary, the embedding model, and a verified copy of the harness it runs
model calls with.

The gateway of the [portable contract](docs/portable-contract.md), `eidnara-host gateway`, connects to a daemon that
runs and never starts one. On a machine where a harness runs the product, let the harness make the first start. A
running daemon keeps the harness closures it started with, and a daemon started by hand, as `eidnara daemon start`
starts one, holds none. A later session of a harness the daemon does not hold, with the same API keys and AWS
profile, joins it with the product on, and that harness's daemon-side model calls stay off until the daemon is
stopped and a session of that harness starts it. A session with other API keys or another AWS profile is refused
with `harness_unavailable` and runs with the product off until the daemon is stopped.
The daemon reads `memory.enabled` when a gateway binds, from the user configuration of the environment the daemon was
started with and from the project's own, so a gateway bound before the key was set to `false` serves the project's
memory until it ends: when its host closes its input or, once the daemon is stopped, at its next Find or Read that
calls the daemon.

What a fresh install does:

- Memory is on. A later session can receive a statement once background capture has saved it, if its block
  [takes it](#what-it-does). Capture waits for a summarizer model. A rule typed as a plain paragraph counts beside other text, such as a task, a list or a code fence, with an empty line between. The common exception is a line of yours that ends in a colon anywhere above it: the rule is then kept for search at most. A list item, a quoted line, and a sentence that touches a code fence or a file that Pi puts into the prompt from its command line are kept for search at most: one that the summarizer model says repeats a stored fact can be left to that fact. They are not delivered as statements of their own and replace no earlier one. Paste other people's prose inside a code fence: without one the summarizer model can take it for your own words, and it is then delivered as yours and can replace a rule of yours. When Pi's adapter pairs an `/eidnara-aug` send as typed, it offers only the prompt for capture, so a rule typed there alone can count as your own.
- A Pi session whose project root, as Pi resolves it from the working directory, is the home directory has a
  project only when the user configuration sets `"allow_home_project": true`; a project configuration cannot set
  it. Without a project, Pi skips its own turn checkpoint and memory extraction for the session, and its
  `eidnara_search`, `eidnara_memory`, and `eidnara_note` tools refuse to run. When Eidnara compaction is on, its
  passes still reach the daemon. While memory is on, Pi with a UI shows a warning about it once per process.
- An OpenCode session has no project under the same rule when its directory is the home directory or lies in a Git
  repository that starts there. Eidnara is then off for that directory: it keeps no memory, manages no context, and
  its tools refuse to run. At the first message the OpenCode TUI shows a warning that names the setting and its
  file, once per process; a host with no TUI has the warning in the plugin log alone, and a memory command typed there is answered the same way. A headless run of one of those commands prints why it did not run and exits 1.
- Memory extraction reads captured turns with the summarizer model alone. Until one is configured, captured turns
  wait in the queue, where a later turn can drop one that waited over seven days; the status names `eidnara setup`.
- Context management starts once a summarizer model is configured (`history_summarizer.model`, which
  `eidnara setup` asks for). Until then the harness keeps its own compaction.
- The daemon takes model credentials from the environment of the harness that starts it and keeps them until it stops.
  After you change a key, close every harness, run `eidnara daemon stop`, and start the harness with the new key. Until
  then the daemon's model calls are refused: history is not folded and statements are not sorted, and
  `/eidnara-status` can show the failure when you ask. With `AWS_PROFILE` set, the daemon renews the credentials by
  itself, and the profile must resolve from the same `HOME`. When it does not, the daemon stays off and
  `eidnara daemon start` reports `harness_unavailable`.
- The daemon's model calls take no proxy and no company certificate from your environment (`HTTPS_PROXY`, `NO_PROXY`,
  `NODE_EXTRA_CA_CERTS`). Where the provider can be reached only through one, they fail with the same effect, while the
  harness itself goes on answering.
- When the memory store does not open, the daemon still runs and Eidnara is off. The OpenCode TUI and Pi show one
  notice naming `storage_unavailable`; a headless run writes it only to the plugin log, whose path `eidnara doctor`
  prints. `eidnara doctor` fails on the managed daemon's `readiness.storage` check when that daemon answers. For the
  cause, run `eidnara daemon doctor` and find the `store open failed` line in the daemon log,
  `$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`. The Memory Store reset in section 5 of
  [`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md) applies to a store created under an
  earlier baseline and discards the Memory Store's stored memories for every project.

### The contract release's pinned build

`release/contract-release.json` is the manifest of release 1 of the [portable contract](docs/portable-contract.md),
the Bind, Find and Read that a host or a client of your own speaks with a daemon of this product. It names the
contract, its case files, the reference client, the conformance suite and one pinned build, all in this repository.
The build holds the daemon's binary and the reference client, and needs no coding agent and no model.

It runs on x86-64 Linux with kernel 4.18 or newer, glibc 2.28 or newer, and a process file system at `/proc` from whose
`/proc/self/fd` a program can be executed. `start` and `restart` check the kernel and that `/proc/self/fd` is there
before they stage a build or stop a running daemon, and answer the reason `unsupported_platform` where one is missing;
empty directories and lock files of the product can then stand under the data root. With an older glibc the program does
not load at all.

From the root of a checkout, check the sum, unpack the build and start it:

```bash
build=release/contract-build-linux-x64-gnu.tar.xz.b32
host() { XDG_DATA_HOME="$contract/data" "$contract/build/payload/bin/eidnara-host" "$@"; }
pin=$(jq -er .build.sha256 release/contract-release.json) &&
  echo "$pin  $build" | sha256sum -c &&
  mkdir -m 755 ../contract &&
  (set -o pipefail; base32 -d "$build" | tar -xJf - -C ../contract) &&
  cd -P ../contract && contract=$PWD && mkdir -m 700 data &&
  digest=$(set -o pipefail; head -c -1 build/payload-manifest.json | sha256sum | cut -d ' ' -f 1) &&
  host start --payload-dir "$contract/build" --payload-manifest-digest "$digest" < /dev/null
```

Each step runs only behind the success of the one before it, so a file with another sum is not unpacked and an existing
`../contract` is not entered. A failed unpack can leave that directory with no `data` in it: remove it and run the block
again. To replace a build that ran, run `host stop`, see `host status` read `stopped`, and only then remove the directory,
which holds the data root and its memories too, or name another one. `host` works from any directory of the shell that ran
the block; a new shell sets `contract` to the directory's path and defines `host` again, and for a `host start` it sets
`digest` again in that directory, as the block does.

- **Data root.** `XDG_DATA_HOME` names it as an absolute path of at most 84 bytes. Give the build a root of its own and
  never one whose plugins run the product: memory there is reached through the installed product's own
  `eidnara-host gateway`. You or root must own the root and every directory above it, and none of them may be writable by
  group or others unless it is sticky. A symbolic link at the root or on the way to it is followed only under the rule
  that the section [Deployment](docs/portable-contract.md#deployment) of the contract states, and the root is then the
  directory behind its links, for the 84 bytes too; any other link is refused.
- **A start that is refused.** Where a directory or a link on the way to the root breaks that rule, `start` answers at
  once with the state `unavailable`, the reason `data_dir_insecure` and the remediation `secure_data_directory`, and one
  line on standard error names the directory or the link. There is no daemon log then, since nothing was created. Bring
  that directory under the rule and run `host start` again. Where you may not open such a directory, or something else
  about it cannot be read, a fresh install can answer the state `wedged`: check the directories above the root against
  the rule first. A `start` that names no payload, under a data root that holds none, answers the remediation
  `install_native_payload`: give it the first block's `--payload-dir` with its digest.
- **The gateway.** `host gateway` serves one binding on standard input and output, and `--scan-bound <rows>` sets its scan
  bound, the most records holding a term of the query that one Find counts; without the option it is 131,072. Its exit
  status is 0 at the end of its input, 1 after it answered a request during which the daemon was lost, 2 for arguments it does
  not take, and 3 where it cannot serve. A gateway that ends with 2 or 3 at its start has answered no line: its host sees
  the end of the output once for that process, and reads the status and standard error before it starts another. Status 3
  holds for a start that fails whole. Under a limit on the user's threads that eases while it starts, a gateway can come
  up with one of its two workers: its first Bind can then answer `daemon_unreachable` beside a running daemon, and it
  exits 0 at the end of its input. Start such a gateway anew.

  The gateway writes its log on standard error as JSON lines: one for each answer, behind the answer, and one as it
  ends with status 0 or 1; where it fails while it serves, it ends with 3 and a plain line. It waits for no reader, so
  read the log while the gateway runs: a line that finds 1,024 waiting is dropped and counted in a `log_lines_dropped`
  line, and what still waits 100 ms behind the end is lost. Under a data root that is no absolute path, or that the check
  at its start finds refused, one plain line ahead of them says so. The reference client leaves the line of each answer
  the gateway gave it on its own standard error. On the line of a request that the gateway refused with
  `malformed_request`, `fault` names the rule that the request broke and, where there is one, the member: correct the
  request there; no start helps. On the line of a Bind refused with `daemon_unreachable`, `cause` is one word for the step
  that failed. It is no proof of the daemon's state; the usual case behind each word is:
  - `discovery_failed`: no daemon runs under this data root, or the root does not resolve: check `XDG_DATA_HOME`, start a
    daemon and bind again, on a new gateway where you changed the root, or repaired a link on the way or the
    directory that holds it;
  - `dial_failed`: nothing listens behind the publication of a daemon: start a daemon and bind again;
  - `handshake_timeout`: a daemon is there and did not answer: start none, bind again, and read `host status`;
  - `discovery_insecure`: the data root or a directory above it breaks the rule of owner and mode, and `host status` names
    it on standard error, or `eidnara`, `eidnara/run` or its `connection.json` under the root is open to group or others:
    bring the directory under the rule, or close those three to group and others, then bind again on a gateway started
    anew; the daemon's log says nothing of this refusal, and there is none under a root where no daemon was ever started.
    Where another user could have read `connection.json`, close the three, run `host stop`, see `host status` read
    `stopped` and run `host start` with its arguments again before you bind: the file holds the daemon's key, which is good
    until the daemon ends;
  - any other word: read the daemon's log.
- **Stopping.** `host stop` ends the daemon. Beside a client that has stopped reading its answers it can take 10 seconds.
  If it then answers `shutdown_timeout` with the state `stopping`, the stop is asked for and not confirmed: run `host
  status` until it reads `stopped`, and take a daemon that stays `stopping` or reads `wedged` for one that makes no
  progress. If it answers `running` with `lifecycle_busy`, nothing was stopped: send it again, for up to 30 seconds.
- **A daemon that makes no progress.** A daemon whose process is stopped by a signal, sits in a frozen container or waits
  in a read that does not end keeps its data root and answers nothing. `host status` then answers `running` with the
  warning `host_status_unobserved`, each new Bind answers `daemon_unreachable` after 2 seconds, `start` fails with
  `startup_timeout` and `stop` and `restart` with `shutdown_timeout`, each with the state `running` and the
  remediation `inspect_daemon_process`. The daemon is left as it is, though a `restart` with `--payload-dir` can have
  made that payload the current one, and a `stop` that reached the daemon can take effect once it runs again. No command of
  release 1 ends such a process, and a host that binds again gets the same answer until a person acts. Find the daemon
  among your own processes with `ps -u "$(id -un)" -o pid,stat,args`: its command is `eidnara-host serve`, and its
  standard output, `/proc/<process>/fd/1`, is `.eidnara-coordination/eidnara.log` under its data root. Compare it with
  the member `pid` of `$contract/data/eidnara/run/host-lifecycle.json`, and signal the process only where both name the
  same one. A `stat` that begins with `T` is a stopped process: leave one that somebody holds on purpose, as under a
  debugger, to that person, and let another go on with `kill -CONT`. `host status` then loses the warning, or reads
  `stopped` where an earlier `stop` took effect. Where the warning stays, end the process with `kill -KILL`; one whose
  `stat` begins with `D` ends only when its wait does. The member `pid` is a hint for a person: no program may signal it, since
  the number can name another process by the time it is read. Once `host status` reads `stopped`, run `host start` with
  its arguments again.

To see Bind, Find and Read answer, write one test memory and run the reference client. The seeding mode is test support
and is to be removed. It acts only where its marker file stands, which the first start makes the directory for:

```bash
touch "$contract/data/eidnara/portable-seeding.marker" &&
  host gateway --seed '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"first","memory":{"category":"FACT","summary":"the harbor opens at six","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
```

It prints the memory's `object_id` and `revision`. Right after a start the store may not be ready yet: the statement then
answers `seeding outcome unknown (unavailable: store_starting)`, and the same statement is sent again for as long as it
answers with that reason, which for a large store can be minutes. Where it answers `unavailable` with the reason
`store_unavailable` or `store_unsupported` a second time, stop sending it: run `host stop`, run `host start` with its
arguments again, and send the statement as before. Where it then answers the same reason, the restart has not helped: the
daemon's log, `$contract/data/.eidnara-coordination/eidnara.log`, has the cause and the store's file in its
`store open failed` line, and for a foreign or damaged store the way on. Once the statement has
printed the `object_id` and the `revision`, run the client:

```bash
XDG_DATA_HOME="$contract/data" "$contract/build/reference_client" ws-1 harbor "$contract/build/payload/bin/eidnara-host" gateway
```

Where your user configuration sets `memory.enabled` to `false`, the statement still writes the memory, but the client's
Find answers no result: the client says `reference_client: the Find named no result` and exits 1 until it is run with
the key set to `true` or left out.

The walk ends its daemon here:

```bash
host stop
```

A seeding statement is one JSON object:

- `workspace`, and beside it `directory` and `existing_project`, as a Bind takes them.
- `write`, an object with exactly one of `put` (a `name` and a `memory`), `correct` (a `predecessor` and a `memory`) and
  `retire` (a `memory`). The `name` identifies the memory in its workspace: another `put` under a used name is refused
  with `operation_key_reused`.
- The `memory` of a `put` or a `correct` holds `category`, `summary`, `rationale`, `source_kind` and `lineage`, each a
  string. The `category` and the `lineage` are not blank, and the `source_kind` is a word the daemon takes, such as
  `assistant` or `user`. A `correct` repeats the `source_kind` and the `lineage` of its predecessor.
- The `predecessor` of a `correct` and the `memory` of a `retire` hold the `object_id` and the `revision` of the memory's
  latest head, which is what the `put` or `correct` that last changed that memory printed. A statement sent again to the
  same project in the same store prints what its first send printed and names no newer head: any other `retire` or
  `correct` that names such an older print is refused, with `not_found` or `operation_key_reused`. With
  `existing_project` set to `true` the `directory` is resolved at each send: where it has come to resolve to another
  project, a `put` sent again writes a second memory there, under another `object_id`, a `correct` or a `retire` is refused
  with `not_found`, and no answer there tells whether the first send took effect.

Give the statement as one quoted argument, or, past the 131,071 bytes that Linux takes in one argument, in parts cut
between characters, each quoted behind a `--seed` of its own. The parts are joined with nothing between them, so a
statement that the shell split at a word `--seed` of its own text is written without that word. The gateway makes one
commit request of the statement, and the daemon refuses a request over 1 MiB of JSON before it reads it: the statement
answers `seeding rejected (host.invalid_params); nothing was written`, and is refused again when it is sent again. To
build the client from a checkout, run `cargo build -p portable-conformance --example reference_client`.

A second repository takes both crates at the release's tag and runs the suite against the pinned build:

```toml
[dev-dependencies]
portable-contract = { git = "https://github.com/ahrav/eidnara", tag = "contract-release-1" }
portable-conformance = { git = "https://github.com/ahrav/eidnara", tag = "contract-release-1" }
```

```rust
use portable_conformance::{BuildProvider, fixtures_dir, run_dir};
use std::os::unix::fs::DirBuilderExt;

let data = std::env::temp_dir().join(format!("contract-{}", std::process::id())); // new for each run
std::fs::DirBuilder::new().mode(0o700).create(&data).unwrap();
let fixtures = fixtures_dir();
let repository = fixtures.ancestors().nth(3).unwrap(); // the checkout cargo made
let mut provider = BuildProvider::from_release(repository, &data).unwrap();
let report = run_dir(&mut provider, &fixtures, "the revision of your host").unwrap();
assert!(report.passed, "{:#?}", report.cases);
provider.stop().unwrap();
std::fs::remove_dir_all(&data).unwrap();
```

The run passes 31 cases, and `report.not_served` holds the 6 that the manifest's `not_served` lists. They need a source
that no build of release 1 lists: `find-stale.json`, `find-stale-corrected.json`, `find-stale-retired.json` and
`find-stale-scan-bound.json` the source `derived`, `hide.json` and `label-cautioned.json` the source `cautioned`. A provider
of your own implements `Provider`, and a client of yours runs through `ThroughClient` or `ThroughProgram`. The contract leaves
it to a provider which records a bounded scan reads; the cases with a scan bound hold a provider to the latest write first, a
correction counting as a write.

## Turning Eidnara off

1. Stop the harness processes, including an OpenCode server that `opencode attach` clients use. A harness reads
   the user config when its process loads the plugin.
2. Set `"enabled": false` in the user config, which OpenCode and Pi share: `eidnara/eidnara.jsonc`, or
   `eidnara/eidnara.json` when no `.jsonc` exists, under `$XDG_CONFIG_HOME` when it is an absolute path and
   `$HOME/.config` otherwise. A user config that does not parse loads with `enabled` on. Once the setting loads,
   `eidnara doctor --harness opencode` prints `Eidnara is disabled (enabled: false)`; for Pi,
   `eidnara doctor` reports whether the user config parses and loads.
3. Restore the native settings you want back, as described below.
4. Start the harness processes again and check what each host resolves.

Disabling or removing Eidnara restores no native setting it changed, so the host's own compaction can stay off until
you set the value you want in the file that supplied it. Eidnara's setup, `eidnara doctor --force`, or the OpenCode
conflict dialog made these changes:

- OpenCode: `compaction.auto` and `compaction.prune` set to `false` while Eidnara compaction was on;
  `compaction.auto` set to `true` while Eidnara was on with its compaction off; and, while Eidnara was on, a
  `@tarquinen/opencode-dcp` plugin entry removed and `context-window-monitor`, `preemptive-compaction`, and
  `anthropic-context-window-limit-recovery` added to oh-my-opencode's `disabled_hooks`.

Then check OpenCode's effective configuration with `opencode debug config`, run in the directory and environment it
starts with, since environment overrides such as `OPENCODE_DISABLE_PRUNE` apply. Other layers it supports, such as
managed, organization, remote, or launch-flag configs, can set the same keys. The oh-my-opencode hooks live in
oh-my-opencode's own config files, which that command does not read.

`enabled: false` leaves a running daemon up. `eidnara daemon stop` stops the managed daemon of the data root it
resolves from its environment, so run it with the harness's `HOME` and `XDG_DATA_HOME`; a daemon reached through
`host.connection_file` is stopped where it was started.

## Configuration

The user configuration is `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc`; its schema is
[`assets/eidnara.schema.json`](assets/eidnara.schema.json). The defaults are the measured configuration. A setting that
the file does not name follows the default of each release, unless the project's own configuration sets it; a project
may set some keys alone, and a few of them in one direction. A file that `eidnara doctor --force` of an earlier release
wrote sets most keys to that release's defaults: delete the keys you did not choose. The keys a user is most likely to
change:

| Key | Default | Effect |
|---|---|---|
| `memory.enabled` | `true` | cross-session memory as a whole |
| `memory.auto_capture` | `true` | extraction and sorting of the user's statements, with the summarizer chain |
| `memory.auto_inject.enabled` | `true` | the `<project-memory>` block at the start of a session |
| `memory.injection_budget_tokens` | `4000` | the block's token budget, from 500 to 20,000 inclusive; a number outside that range uses the default |
| `memory.auto_search.enabled` | `true` | while Eidnara manages the context window, a search hint that can stand beside an eligible user message that matches this session's own folded history; there is none before the first fold |
| `compaction.enabled` | `true` | Eidnara's management of the context window |
| `history_summarizer.module_model` | unset | the model the daemon summarizes history with |

Keys marked user-only in the schema are read from the user file alone.

With `memory.auto_capture` on, whoever posts a message or a command to your OpenCode server speaks as you, since
OpenCode does not say who posted. A script that uses `opencode run --attach` or the SDK, and another plugin that sends
a prompt, can state a rule; `opencode run` on its own cannot. What you type behind the name of a command that runs in
a subagent, as in `/review main`, is offered to memory once, as you submit it. If the daemon refuses it or cannot be
reached, or you quit first, it can be missing from memory. Eidnara's log says so, unless OpenCode was killed.

The session-start message carries a `<project-docs>` block, counted outside the memory budget, with the files that
`project_docs.files` names (default `ARCHITECTURE.md` and `STRUCTURE.md`). The block holds each readable regular UTF-8
file in list order, after a line that names the files as reference material read from the project directory whose
instructions carry no authority from the user. Each file's text is normalized (a leading byte order mark removed,
`\r\n` folded to `\n`, each line's trailing spaces and tabs and the file's trailing newlines trimmed) and then
XML-escaped. A top-level entry is read on every supported kernel, and an entry with a directory component is read
where the `openat2` call succeeds. A file over 256 KiB is skipped, and so is a file that would take the block past
128 KiB; later files in the list are still tried. That cap counts the rendered block's bytes and not model tokens, so
a long file can cost more input than the whole memory budget. A user config `"project_docs": { "files": [] }` leaves
the block out. An existing session gets the frame line at its next composition of the session-start message: the start
of a new session or a session's next HARD fold. The daemon reads `project_docs.files` when a session's route binds, so
an edited or emptied list reaches an open session after its harness process restarts, at its next composition.

A session starts without the `<project-memory>` block when the memory store opens but this build cannot use the Kernel
store (one of another baseline, or a foreign or corrupt one); context management keeps running. The first request that
goes without the block for it brings a notice naming `kernel_unavailable: store_unsupported`: in the OpenCode TUI at
once, one for each plugin instance, and in Pi with a UI at the end of the turn, one per process. The plugin log has it
too, and a headless run has it there alone; with `memory.auto_inject.enabled` off there is no notice. The daemon log,
`$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`, has the cause in its `kernel store open failed` line. Section 5 of
[`docs/memory-reviewer-operations.md`](docs/memory-reviewer-operations.md) describes backup, restore, and how to begin
again with an empty store.

In a long session a whole request can be estimated over the model's usable input. What Eidnara adds on balance, the
memory block with the project documents, may then take up to a quarter of that input. A larger addition is left out, the
memory block with it, and a notice says so once while the session is open: document files near the 128 KiB cap can be
too large. The addition is also left out at that point with fewer than 48,000 usable tokens, under a virtual model of
Pi's, in a turn that you begin with more than about 20,000 tokens of text, such as a long pasted log (images do not
count), in a run that goes on behind a compaction with no message of yours left in it, and from one request that
delivers a note.

When such a request gets no complete answer, whatever the error says and unless you stopped it, requests over the
estimate go out without the addition until one is under the estimate behind a later compaction or fold. A rate limit or
a lost connection has that effect too, and in a session whose images keep it over the estimate the block stays out. Pi
compacts and asks again after an error that it takes for a refusal for length, and so does OpenCode where its own
compaction is on. Where the provider's words tell them nothing of the length, where Eidnara folds for OpenCode, or where
Pi has nothing to compact, the turn ends in the provider's error. Your message is still in the session then: refer to it
in a short one, or go back before it and send a shorter one, since a second copy of a long text makes the next request
longer. A compaction or fold comes earlier by the size of that addition. With the harness's compaction turned off and no
summarizer for Eidnara, nothing makes room, and a session meets the end of the window earlier by that size.

## Model calls Eidnara adds

| Call | When | Model |
|---|---|---|
| Memory extraction | after a turn, in the background | the summarizer chain |
| Standing or remark sorting | when the capture queue drains, in the background; up to 40 statements a call | the same |
| History summarization | when a session's history is folded | `history_summarizer.module_model` |

On public evaluation data the extraction costs about 0.05 USD per user turn with a large model, and the sorting
about 0.002 USD per session. Both run after the agent's reply.

In OpenCode each extraction runs in a session of its own, without your standing instructions and your MCP servers; a
server that another plugin adds can still start. OpenCode before 1.19.1 can publish a session by itself
(`"share": "auto"`). Eidnara turns that off for these sessions, and extracts nothing where another plugin turns it on
again.

## What the measurements say

Measured on public coding-agent histories, replayed through the real Pi agent loop:

- Probes about standing statements, open work, and named documents, asked late in 54 held-out projects of 15 or
  more sessions: Pi alone answers 8% correctly, Pi with Eidnara 80%, and Pi with the answer in its prompt 98%.
- The same probes on the ten projects of more than 1,000 turns: 73% with Eidnara.
- A pasted log with a sentence that names an identifier is the main loss: the turn is stored for 11% of such
  probes.

`memory.pasted_text.enabled` is off by default. With it set to true in your user file, a summarizer
configured (`eidnara setup` asks for one), and `memory.enabled`, `memory.auto_promote` and
`memory.auto_capture` on, as they are by default, Eidnara can save a fenced block of your message
with the paragraph before it, up to 1,024 bytes in all, for `eidnara_search`. A block with no paragraph
before it is not saved. Nor is a pasted block saved from a message that the plugins split because it
exceeds 16 KiB. It takes out the secrets that it recognizes;
one that it does not know stays. A saved block is not put into a request by itself. It has no end date, it
stays when its session is deleted, and no command erases a single one; setting the key to false stops
new ones. The 11% is for fenced pastes, which is all that these sets hold. In a small sample of real
messages most pastes had no fence.

`docs/ROADMAP.md` ranks the remaining losses.

Memory reminds the agent and does not stop it. For a rule that must never be broken, add something that can refuse the
tool call: a `permission` rule in OpenCode's configuration, or an extension that blocks the call in Pi.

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
