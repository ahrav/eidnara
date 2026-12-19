# Eidnara CLI

`@eidnara/cli` installs as the `eidnara` command. It configures the Eidnara
plugin for OpenCode, Pi, and Oh My Pi (OMP), checks those configurations, and
controls the shared `eidnara-host` daemon. It requires Node.js 24.15 or newer,
the same floor as the plugins it bundles; `doctor --issue` reads the OpenCode
session database through `node:sqlite`, which older Node releases lack or gate
behind a flag.

## Commands

```bash
eidnara setup                # interactive setup; add --dry-run to preview
eidnara doctor               # check configuration
eidnara doctor --force       # repair configuration conflicts
eidnara doctor --issue       # write a redacted diagnostics bundle
eidnara daemon <action>      # start | stop | restart | status | doctor
eidnara review <action>      # list | show <causal-identity> | outcome <decision-object-id> | status
eidnara --version
eidnara --help
```

`doctor` targets every installed harness by default. `setup` configures one
harness per run: it uses the only installed harness, or asks which one when
several are installed. Add `--harness opencode`, `--harness pi`, or
`--harness omp` to either command to name the harness yourself.

## Setup

`setup` detects the harness, asks for the history_summarizer and ContextResearcher models, and
writes:

- OpenCode: the plugin entry in `opencode.jsonc` and `tui.jsonc`: the `file://`
  URL of the `@eidnara/opencode` package installed beside the CLI. OpenCode
  loads the server and TUI plugins from that directory; a bare package name
  would send OpenCode to the npm registry, where the package is not published,
  so setup replaces one it finds. When Eidnara compaction is on (the default),
  setup also turns
  off OpenCode's native `compaction.auto` and `compaction.prune`. When
  `compaction.enabled` is `false` in `eidnara.jsonc`, setup leaves those
  native fields as they are.
- Pi: the `npm:@eidnara/pi` package entry in `settings.json`.
- OMP: the plugin enabled through `omp`, with `compaction.enabled` and
  `memory.backend` turned off so two context managers do not run at once.
- All three: the user configuration at
  `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc` with its `$schema` URL.

Setup reads only local files and the harness binaries. It makes no network
requests itself, with one exception: when OMP does not yet have `@eidnara/pi`
installed, setup runs `omp plugin install @eidnara/pi`, and OMP fetches the
package and its dependencies from the npm registry. On a host without registry
access, install the package through `omp` by another route first, or run setup
for the other harnesses only.

## Doctor

When at least one harness is selected, `doctor` first reports the shared
daemon's state and each failing or warning daemon check, such as
`readiness.storage` when the memory store reported `unavailable` or
`readiness.transport` with `connection_limit` when the readiness dial was
refused at the connection limit. A failing daemon check, or a failed daemon
verdict that no failing check explains (with its suggested fix), makes
`doctor` exit `1`; a stopped daemon, a starting or stopping daemon, a warning,
or an unreadable daemon state leaves the exit code unchanged. `doctor --issue`
skips the daemon report, and `eidnara daemon doctor` checks only the daemon.
`doctor` then reports the harness installation, the plugin entry, the user and
project configuration, configuration conflicts, the log file, and
history_summarizer dumps. It writes nothing. `doctor --force` repairs
configuration only, and what it repairs depends on the harness:

- OpenCode: applies the conflict fixes it reports (native compaction, DCP,
  OMO hooks). A missing plugin entry in `opencode.jsonc` or `tui.jsonc`, a
  plugin entry by package name, and a missing `eidnara.jsonc` are reported;
  run `setup` to write them. A reported OpenCode version other than the
  release the harness closure pins
  ([Supported harnesses](../../README.md#supported-harnesses-and-platform))
  fails. OpenCode Desktop, an unreadable version, a release below the plugin
  minimum, an off-pin release, and a missing local server plugin entry each
  make `--force` withhold the repairs that turn off native compaction, remove
  DCP, or disable OMO hooks; turning `compaction.auto` back on under native
  folds still runs.
- Pi: adds the missing `npm:@eidnara/pi` package entry and writes a missing
  default `eidnara.jsonc`.
- OMP: enables the plugin when OMP has it installed but disabled, writes a
  missing default `eidnara.jsonc`, and turns off `compaction.enabled` and
  `memory.backend`. A plugin that is not installed is reported; install it
  with `omp plugin install @eidnara/pi`.

`doctor --issue` writes `eidnara-issue-*.md`,
`eidnara-pi-issue-*.md`, or `eidnara-omp-issue-*.md` in the current directory
with secrets and personal paths redacted, and offers to open a GitHub issue
through `gh` when it is installed and authenticated.

## Daemon lifecycle

```bash
eidnara daemon start
eidnara daemon status
eidnara daemon doctor
eidnara daemon restart
eidnara daemon stop
```

Add `--json` after an action to emit one `eidnara.daemon/v1` object:

```bash
eidnara daemon status --json
```

`status` and `doctor` are read-only. They do not start, stage, repair, or stop
the daemon. `restart` is one serialized lifecycle transaction, not separate
CLI stop and start calls. `stop` uses authenticated lifecycle control and does
not signal a publication PID.

`start` waits for another lifecycle transaction to finish within its existing
60-second startup budget. Waiting does not reset that budget. The wait stops
after 45 seconds so the remaining startup stages keep their 15 seconds of
budget. If the lock is still busy at that point, startup reports
`lifecycle_busy` with remediation `wait_and_retry` and sends no application
operation. Filesystem and ownership validation failures are not retried.
`stop`, `restart`, and read-only probes retain their shorter lock-contention
policy.

The daemon serves at most five authenticated connections at once, and fewer
when `max_connections` is configured lower. Harness processes, their
short-lived probes, `eidnara daemon`, `eidnara doctor`, and `eidnara review`
commands, and the daemon's own model-call producers share those slots. A peer
that authenticates while every configured slot is held, or while ring
admission is exhausted by charges that return as other connections end,
reports `connection_limit` with remediation `close_another_harness_process`:
retry after current work finishes, and close an idle Eidnara client if the
refusal persists. A peer refused because quarantined shared-memory rings hold
the daemon's transport capacity reports `transport_quarantined` with
remediation `inspect_daemon_process`; only a daemon process restart frees that
capacity. `start`, `restart`, `stop`, and `eidnara-host search` report either
reason, and `status` and `doctor` report readiness `transport` as
`unavailable` with it when their readiness dial is refused.

Exit code `0` means the v1 result has `ok: true`. Exit code `1` means an
operational lifecycle failure. Exit code `2` means invalid CLI arguments and
does not invoke lifecycle policy.

## Review inspection

```bash
eidnara review list [--project PATH] [--limit 1..64] [--after CURSOR] [--json]
eidnara review show <causal-identity> [--project PATH] [--json]
eidnara review outcome <decision-object-id> [--project PATH] [--json]
eidnara review status [--json]
```

`list` and `show` read the completed MemoryReviewer outcomes of the project
bound to `PATH` or the current directory, resolved to the Git worktree root that
contains it, or to its real path outside a repository, as the OpenCode and Pi
routes bind it. Each
invocation opens one connection to the running daemon, binds one observational
route under the `cli` harness with a fresh `eidnara-review:` session, sends one
request, prints the validated answer, and closes. Nothing here changes
canonical memory, accepts a proposal, starts review work, or enrolls the project
in background work.

`list` asks for one page of `--limit` outcomes (16 by default) in causal-identity
order. A full page prints the next command, naming the bound root, any
non-default `--limit`, and the `--after` cursor, so it reruns the same walk
from any directory; the walk is live, so an outcome that completes behind the
cursor appears on a fresh walk, and the command never walks pages on its own. `show` issues exactly one read and
prints the proposal the completed receipt selects: action, exact target, text,
support and contradiction spans, limitations, uncertainty, manifest reference,
and the live review expiry. A `retain` or `no_change` proposal changes,
extends, and corroborates nothing.

`outcome` issues one `review.use_outcome` read for a decision object id and
prints the number of unretired serves of that decision and the number of those
serves a `mark_disputed` or `contradict` followed. A serve is a Kernel record
the daemon writes when a pass that composed a session's `<project-memory>`
block with the decision commits: one record per harness, session, and served
set of decisions, so a session served the decision in two different sets
counts twice. The daemon writes it whether or not the plugin then publishes
the block or sends a model request, so the count shows compositions the daemon
recorded and gives no evidence that the model received or used the rule. A pass
that finds the Kernel not ready or every write slot taken records nothing. Each
count is exact through 2^53. An unready Kernel, a count outside that range, or
any other answer prints `unavailable`, never zero, and exits `1`.

`status` reads `host.status` only and names no project: the MemoryReviewer
store state, the activation state, and every counter the wire document lists.
A counter prints as `unavailable` when the store is not ready or the value is
missing or outside its domain, never as zero; a store or activation state the
host did not report prints as `unreported`, which is not a state the wire
defines. Counters are overlapping
populations over the whole data home; no total or ratio is derived. An `open`
activation state means model disclosure for review is admitted, by the
deployment owner's activation record or by the user's `memory_reviewer.enabled`
switch; it is not compaction status, and it applies nothing.

Integers print with their exact digits in text and as exact number tokens in
JSON. Text output strips control and escape sequences; `--json` output is for
programs and is not made terminal-safe. A refusal prints as the protocol's closed terminal, the Kernel's state, or
a validation message; peer payloads, provider text, and error bodies are never
echoed. Exit code `0` means an outcome, proposal, counts, or status was rendered; `1`
means a refusal, a transport failure, or a response that failed validation;
`2` means invalid arguments. The daemon connection is a bearer key, not an OS
sandbox.
