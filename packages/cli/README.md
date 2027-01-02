# Eidnara CLI

`@eidnara/cli` installs as the `eidnara` command. It configures the Eidnara
plugin for OpenCode and Pi, checks those configurations, and
controls the shared `eidnara-host` daemon. It requires Node.js 24.15 or newer,
the same floor as the plugins it bundles; `doctor --issue` reads the OpenCode
session database through `node:sqlite`, which older Node releases lack or gate
behind a flag.

## Commands

```bash
eidnara setup                # interactive setup; add --dry-run to preview
eidnara doctor               # check configuration
eidnara doctor --force       # repair configuration conflicts
eidnara doctor --issue       # write a report for a public issue
eidnara daemon <action>      # start | stop | restart | status | doctor
eidnara review <action>      # list | show <causal-identity> | outcome <decision-object-id> | status
eidnara projects [--json]    # show projects of the data root, their stored counts and what waits; count the projects not shown
eidnara --version
eidnara --help
```

`doctor` checks the only installed harness, or asks which ones when several are
installed. Where it has to ask and has no terminal, it checks nothing and fails.
`doctor --issue` asks for the title of its report, so without a terminal it
writes none and fails, also with `--harness`.
`setup` configures one harness per run: it uses the only installed harness, or
asks which one when several are installed. Add `--harness opencode` or
`--harness pi` to either command to name the harness yourself.

## Setup

`setup` detects the harness, asks for the history_summarizer and ContextResearcher models, and
writes:

- OpenCode: the plugin entry in `opencode.jsonc` and `tui.jsonc`: the `file://`
  URL of the `@eidnara/opencode` package installed beside the CLI. OpenCode
  loads the server and TUI plugins from that directory; a bare package name
  would send OpenCode to the npm registry, where the package is not published,
  so setup replaces one it finds. With `OPENCODE_CONFIG_DIR` set, setup writes
  these entries to the directory it names; take a bare package name out of a
  file in your own configuration directory by hand. A conflict fix that you
  accept here, with `doctor --force` or in OpenCode's dialog can edit a file
  in your own directory too, such as one that lists `@tarquinen/opencode-dcp`.
  That dialog opens by itself, and only the typed word `yes` is an answer to it.
  When Eidnara compaction is on (the default), setup also turns off OpenCode's
  native `compaction.auto` and `compaction.prune`. When
  Eidnara compaction is off (no summarizer model, `history_summarizer.disable`
  is `true`, or `compaction.enabled` is `false` in `eidnara.jsonc`), setup sets
  `compaction.auto` to `true` and leaves `compaction.prune` as it is. On an
  existing setup, declining a
  conflict fix that includes a compaction conflict leaves both fields as they
  are. Where a fix takes opencode-dcp out or turns off hooks of oh-my-opencode,
  Enter means no, and Eidnara stays off in OpenCode until that conflict is
  gone. With `enabled: false`, setup leaves both fields as they are;
  [Turning Eidnara off](../../README.md#turning-eidnara-off) lists the
  settings Eidnara changes.
- Pi: the package entry in `settings.json`: the path of the `@eidnara/pi`
  package installed beside the CLI. A local entry that Pi loads is kept as it
  is. An `npm:@eidnara/pi` entry and one whose directory is gone are replaced:
  the package is not published to the npm registry, and Pi passes over a
  directory that is not there without a word. Of several such entries the first
  with filters gives its place and its filters, and the others are removed. An
  entry that the system refuses to look up stays as it is, and setup names it.
  Setup looks for the package ahead of its first question and stops without it.
  It stops there too where `settings.json` holds a comment or a comma behind a
  last value: Pi reads that file as strict JSON and loads nothing from it then.
  When a later step fails, setup puts `settings.json` back as it was, unless
  another program has saved the file since; then it leaves the file and says
  which entry to take out. For OpenCode it does the same with each file that it
  has written, and names those that it leaves.
- Both: the user configuration at
  `$XDG_CONFIG_HOME/eidnara/eidnara.jsonc` with its `$schema` URL.

You can run setup again. Where your user file names a summarizer, keeping it is
the first answer, and the question on the ContextResearcher has as its default
what the file says, with the model that stands there. So Enter at each question
leaves both as they are, letter for letter, and a file in which no value changes
is not written. The old key `enabled` of the ContextResearcher is the exception:
the plugins refuse a file that has it, so setup takes it out, and a `false` there
becomes `disable: true`. Where the ContextResearcher is on without a model, Pi
runs none and OpenCode runs it with its own; setup says so and asks whether to
change that, and Enter leaves it.

Behind the summarizer model setup asks whether Eidnara may keep the fenced blocks
of your messages for later search (`memory.pasted_text.enabled`). It says first
what is kept, how to turn it off, who reads a block, where it lies and for how
long. Enter means no. A yes writes `true` and a no writes `false` into the user
configuration. A yes can also keep blocks of messages that you sent already and
that Eidnara has not finished with. When you set the key to `false` later, a save
that is under way can still finish. Setup does not ask where the key is in that file
already, and shows it; where `memory` or `memory.pasted_text` is there and is no
object, which it names and leaves as it is; where the plugins refuse that file, as
with a key that they do not know, or where it is above 1 MiB, and it says nothing
of that at this point; or where no block would be kept, as with memory or capture turned
off. It leaves the key as it is then.

For Pi, setup then asks whether to fetch the Pi and the Node.js that the daemon
makes its own Pi calls with. It names the releases, the sizes, and the registry of
your npm as the source. Enter means no. The fetch writes nothing ahead of a yes;
what setup had saved of your other answers by then stays, whatever you answer here.
A yes runs one `npm ci` without scripts beside a `package.json` and a
`package-lock.json` of Eidnara, which name each package by its version and its
SHA-512. The registry, the proxy and the certificates are those of your npm. Below
another npm, as under `npx`, or below another package manager, no `npm_config_`
variable in small letters counts, since that one can have written it, but for where
your own settings and the cache lie (`userconfig`, `globalconfig`, `cache`): these
three are taken as they come, whoever named them. One in capitals counts, as
`NPM_CONFIG_REGISTRY` from your shell. Then setup compares each
file with the size and the digest that the daemon has for it, and only a whole one
gets its place, `eidnara/pi-runner` in the data root. A no and a fetch that fails
end setup as well as before, with what is missing, and leave what was there. What a
fetch left that was killed is removed by the next one, but for an earlier Pi that it
had moved aside and put no other in the place of: that one gets its place back. If
setup itself is killed by `kill -9`, the npm that it had started goes on to its end
and fills such a part.

Your Pi can be of a release that Eidnara names and still have another file than that
release, as with a Node.js that your distribution built. A session cannot see that,
and the daemon refuses the file. So setup writes beside what it fetched which file of
which Pi that is (`in-place-of.json`), and a session on that Pi gives the daemon what
was fetched, for as long as the file is another one. Each later setup brings this
note up to date without a question.

Setup does not ask where each file of the Pi that you have, and of the Node.js that
runs it, is one that the daemon takes; where a session on your Pi gives the daemon
what an earlier run fetched, and that is whole and of the newest release that Eidnara
names; where the daemon's own copy is that; where
the daemon would have nothing to do, as without a summarizer model; where
`host.connection_file` names a daemon; or on another platform than x64 Linux. It
says why it does not ask where the daemon could not take the files, as where the
`eidnara` directory in the data root is a link or open to others, or where the disk
has too little room.

Without a terminal on its standard input setup does not run: it says so, asks
nothing, writes nothing and ends with status 1.

Setup takes the user configuration once, ahead of its first question, and stops
there if it could not write the file back as it is, as with a property that stands
twice, or with a comment that holds U+2028 or U+2029 and JSON behind it. Under a
configuration home that nobody reads (the main README's section Configuration) it
stops there too. It looks at
the file again ahead of its first write, and once more right before it writes this
file, since it registers the plugin in between. If the text of the file has changed,
or a file of another name is your user configuration now, it stops, keeps your edit,
and takes back what it had written elsewhere. A save in the moment between that last
look and the write is lost. It also stops, ahead of any write, where the file with
your answers would hold more than 1 MiB (1,048,576 bytes), since the plugins and the
daemon do not read such a file.

Setup reads local files and makes no network request itself. It asks the harness
for its models, in a dry run too. Pi is started offline for that, so it installs
no package that its settings name. OpenCode is started without its plugins where
its configuration names `@eidnara/opencode` by package name, since it would fetch
that package first; models that another plugin adds are then not in the list.
What else OpenCode fetches when it starts is its own.

## Doctor

`doctor` reports the harness installation, the plugin entry, the user and
project configuration, the keys in the user's file that have no effect, the
project that the working directory's memory is kept under, configuration
conflicts, the log file, history_summarizer dumps, whether the messages of your
sessions can give pasted blocks for search
(`memory.pasted_text.enabled`) and what keeps them from it, both by the files
that doctor reads and not by what a running daemon has read, and one line on
the managed daemon for the CLI's data directory. For a daemon that answers
its readiness probe it is the `readiness.storage` check. For one that runs
and gives no report in five seconds it is a warning, `readiness.transport`
with `host_status_unobserved`. Where no daemon can start it is a failure
with the daemon's reason and what helps. A daemon that merely does not run
is no failure. A damaged daemon package is a failure where the plugin finds
the same one, as in an install into one directory, and a warning where the
plugin has another copy, is of another release, or cannot be located, as with
a relative path in OpenCode's `plugin` list or an `extensions` filter in Pi's
`packages`. Doctor looks at the plugin's own copy only where the one beside
this command is at fault, and compares sizes and modes and not the bytes.
What only a start finds, such as damaged bytes, a full disk or AWS settings
that the daemon does not take, the notice of that start names. A failing line
makes doctor exit 1, and a harness configured with `host.connection_file`
reports the check as not run. A configuration that does not load is a failure
of its own; doctor then sees no `host.connection_file` in it and checks the
managed daemon. One `doctor` run observes the daemon once for every harness.
It names each file, the user's or the project's, that says `false` for
`memory.enabled`, by the files and not by what a running daemon has read.
It writes nothing. The project is the root of the checkout, or the directory
itself outside of one. For a folder below that root a line says that OpenCode
goes by the folder where Eidnara already holds a memory or a message under it.
No project is named where a session has none.
`doctor --force` repairs configuration only, and what it repairs depends on the harness:

- OpenCode: applies the conflict fixes it reports (native compaction, DCP,
  OMO hooks). A missing plugin entry in `opencode.jsonc` or `tui.jsonc`, a
  plugin entry by package name, and a missing `eidnara.jsonc` are reported;
  run `setup` to write them (with `OPENCODE_CONFIG_DIR` set, see [Setup](#setup)
  for a file in your own configuration directory). Under such a home it says why
  no file is read. A reported OpenCode version
  other than the release the harness closure pins
  ([Supported harnesses](../../README.md#supported-harnesses-and-platform))
  fails, unless the daemon has its copy of the pinned release from before.
  OpenCode Desktop, an unreadable version, a release below the plugin
  minimum, an off-pin release without that copy, a missing local server plugin
  entry, and, with `OPENCODE_CONFIG_DIR` set, a user OpenCode file that cannot
  be parsed each make `--force` withhold the repairs that turn off native
  compaction, remove DCP, or disable OMO hooks; turning `compaction.auto` back on under native
  folds still runs. With `enabled: false`, doctor runs no conflict detection
  and `--force` changes none of these settings.
- Pi: registers the installed `@eidnara/pi` package as setup does, where no
  entry loads it or an entry cannot be loaded, and writes a missing
  `eidnara.jsonc`, which names no setting, but none under a configuration
  home that nobody reads (the main README's section Configuration). It does
  not set a summarizer. Run
  `eidnara setup --harness pi` before the first session and choose a summarizer
  model there, or that session stores no memory.

`doctor --issue` writes `eidnara-issue-*.md` or `eidnara-pi-issue-*.md` in the
system's directory for temporary files and prints its path. It holds the title and
the description that you type, and below them numbers, switches and names from
Eidnara's own lists: the versions, which keys of `eidnara.jsonc` are set, what is
registered, the state of the daemon's storage, and, in a report on all sessions,
why the last summary failed. It shows the value of a key where that is a switch, a
number or a choice that the key takes, and says of any other key only that it is
set. A model is named where its provider and every part of its name are on those
lists; of more than twenty models, the report tells the first twenty and how many
follow. A report on one session tells of that session's project in each part. Where
it grows too long for GitHub, the end of your description is cut. Of the log it
holds the facts alone: lines that the plugins write for it, such as what the daemon
decided about a request, a start that was refused, or the class and the code of an
error, with their times in UTC. A session is a number there, and a report on one
session leaves out a failure whose line names none. It reads the last 4 MiB of the
log. Every other line in these is counted, and so is each line there that an
earlier version wrote. The report holds no path, no name of a session, no error
text and no other line of the log.

In the title and the description, secrets and personal paths are redacted. From
the first sign of a secret on everything goes, up to the next blank line: a name
such as `password:`, `Pwd=` or `--token`, the user of a URL, a word behind
`Bearer`, a key of a known provider, or an option of `curl`, `mysql` and
programs like them. In a block of code it goes to the end of the block, and
where the part leaves a quote or a bracket open, to the end of the text. The
report says how often that was, so look there: you can write in the file what
was lost. A secret that is said once more without its name goes as well, but a
password of several words is not found there. A value that stands ahead of its
name, as in a list of `value` and `name`, is found only where it is short. The
report cannot know a secret that no word beside it names, such as in "I set it
to ...", so read the report before you send it. `[project]`, `[project 2]` stand
for the project that you run it in and those of your last sessions. The
directory of another project can stay, and so can one inside a `file://` address
with encoded signs, such as `%20` for a blank.

It then offers to post the report as a GitHub issue through `gh` when it is
installed and authenticated. The issue is public, and you may not be able to
delete it yourself, so read the file before you post it. You can change it while
the question stands: doctor then asks once more, and posts what the file held at
your last yes. The title of the issue is the line below `## Title` in the file, so
change it there. A file without one is not posted, and doctor asks again. Enter
means no. For OpenCode without such a `gh`, a yes opens GitHub's form in the
browser and posts nothing by itself.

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

The text output of each action but `stop` names the builds: `command` is this CLI,
`installed` the daemon's package beside it, and `running` the daemon that is up. The
name is the release's tag, or the commit that the build was made from, with
`-changed` where its checkout was not that commit's. A build from before it had a
name, or from outside a git checkout, is `unnamed`. A name helps a person to compare:
two builds with one name can still differ, and it says nothing of the plugins. The
JSON object has no names.

`status` and `doctor` are read-only. They do not start, stage, repair, or stop
the daemon. Right behind a start `status` can say `running (kernel_starting)`
with `wait_and_retry` and end with status 1: the daemon runs, and its memory
store is still opening, so a script asks again. A `warn` with
`no_required_consumer` is no fault and no sign of an update, and by itself it
leaves the exit status at 0. `restart` is one serialized lifecycle transaction,
not separate CLI stop and start calls. `stop` uses authenticated lifecycle control
and does not signal a publication PID.

Run `restart` while no agent is at work. It ends the calls that the daemon makes.
Requests that a harness sends in the meantime go out without memory and
summaries, and a summary that was being written begins anew a minute later and
is paid for again. Nothing that is stored is lost, and open sessions connect
again by themselves.

A `start`, a `status` or a `doctor` that meets a daemon which is not confirmed as
this install's, as behind an upgrade, fails and names two commands in its text
output. Close every harness first. After an update of Eidnara alone run
`eidnara daemon restart` with the `HOME`, `XDG_DATA_HOME`, `XDG_CONFIG_HOME`, API
keys, AWS variables and proxy and certificate variables that the harness has; it
keeps the harness release that the daemon was started with. After an update of Pi or
OpenCode, or where the restart answers `harness_unavailable`, run
`eidnara daemon stop` instead, with the same `HOME` and `XDG_DATA_HOME`. Then open
the harness. The remediation beside it, in the JSON object too, is the one that the
reason always has, `reinstall_eidnara` or `align_versions`: the next step, where
these commands do not end it.

Where `@eidnara/cli` and the daemon's package in one install are of two builds, as
where one of a release's five packages was left out of an update, each start brings
the same daemon up again. `start`, `restart`, `status` and `doctor` then fail with
`incompatible_daemon`, and the text output names both packages and the way out: with
every harness closed, load all five packages of one release, remove `node_modules`
and `package-lock.json` in the install directory, run `npm install`, and then
`eidnara daemon stop` with the `HOME` and `XDG_DATA_HOME` that the harness has. The
JSON object has the remediation `align_versions` beside that reason. A `restart` that
would lose the daemon's Bedrock address is not made there either, as below, and says
that alone. The commands find the two builds by the daemon's version and by the wire
document that each package was built from, so two builds that agree in both are not
told apart here.

A build that has not started or stopped a daemon there yet cannot look: its
`status` and `doctor` say so and name the stop alone, which holds after each update.
The JSON object has the state `wedged` and the reason `native_probe_unavailable`
then.

The first `start` of a release copies the daemon's files. It answers after a minute
at the latest. Where the copy is not done by then, as on a slow disk, it answers
`startup_timeout`, the text output says that the copy is not finished, and it goes
on for up to ten minutes. A `start` behind it finds the files. Meanwhile `status`
reads `starting`, and another `start` can answer `lifecycle_busy`.

A `start` goes on where you close its terminal or type Ctrl+C, and so does one
that a harness made. `eidnara daemon stop` ends the daemon that it brought and
not a start that is still at work: it can answer `lifecycle_busy` then. Run it
again when the start is over.

Where one of Eidnara's directories keeps the daemon from starting, the text
output names the directory, how it is right and a command that shows how it is.
The JSON object holds the reason alone. `doctor` answers with the reason of a
damaged package, and `status` with the daemon's state.

The gateway of the [portable contract](../../docs/portable-contract.md),
`eidnara-host gateway`, connects to a daemon that runs and never starts one. On
a machine where a harness runs the product, let the harness make the first
start. A daemon started by hand, as `eidnara daemon start` starts one, holds no
harness and makes no model calls. After admission, a `start` from a session of a
harness the running daemon does not hold copies and verifies its runner, or takes
a copy from before, and answers `already_running`. The daemon takes the added
runner in at its next model call for that harness. If the runner cannot be copied,
or the `start` does not show each API key and the AWS profile that the daemon was
started with, the join still succeeds, and the harness runs Eidnara without those
calls. The check `artifact.harness_copy` of the answer names the reason then.

A managed plugin names its Eidnara payload. A different payload from the running
daemon's is refused with `native_payload_invalid`, or with `incompatible_daemon`
where the session's build finds that the running daemon was built from another
wire document than its own, before any runner can be added.
That session runs with Eidnara off. In an open OpenCode session whose own start is
refused, each request that meets the refusal goes out without the project's
rules, and can still have the summaries that it was last sent, until the
OpenCode that serves it is closed; with `opencode attach` that is the server.
Close every OpenCode and Pi, install the same Eidnara release for both
harnesses, run `eidnara daemon stop`, and open the harness again. For an otherwise
admissible native `start` that names no payload digest, a different production
inputs lock prevents a runner from being added but does not refuse the join.

A `start` with other API keys or another AWS profile answers `already_running`
too, and the daemon keeps its own: that session has its memory. While it runs
under those other keys, a fold by a provider whose key differs is refused, and
nothing is learned from it. A daemon that has no key for the provider goes by the
first one that a session of the harness shows it. `restart` with other API keys
or another AWS profile answers `harness_unavailable`. Static AWS keys, those of
`AWS_ACCESS_KEY_ID`, are not compared, since they are renewed: `restart` starts
the daemon with the ones that it is given. A `start`
from a Pi session behind an upgrade of Pi alone, with the same Eidnara payload, answers
`already_running` too, and the daemon goes on with the release that it holds,
also through `restart`, until it is stopped and a Pi session starts it.
The root README's section
[The contract release's pinned build](../../README.md#the-contract-releases-pinned-build)
says how a gateway is started and what its log tells a host to do.

`start` waits for another lifecycle transaction to finish within its existing
60-second startup budget. Waiting does not reset that budget. The wait stops
after 45 seconds so the remaining startup stages keep their 15 seconds of
budget. If the lock is still busy at that point, startup reports
`lifecycle_busy` with remediation `wait_and_retry` and sends no application
operation. Filesystem and ownership validation failures are not retried.
`stop`, `restart`, and read-only probes retain their shorter lock-contention
policy.

Exit code `0` means the v1 result has `ok: true`. Exit code `1` means an
operational lifecycle failure. Exit code `2` means invalid CLI arguments and
does not invoke lifecycle policy.

Where the daemon or this terminal has an address of its own for Bedrock
(`AWS_ENDPOINT_URL_BEDROCK_RUNTIME` or `AWS_ENDPOINT_URL`), `doctor` names the
host that the daemon's Bedrock calls through Pi go to, and what the terminal
names beside it when the two differ. `eidnara doctor` warns of a difference.
`restart` takes the terminal's environment, so where the daemon has an address
that the terminal does not name, or one that cannot be shown, it changes nothing
and answers `harness_unavailable`. A daemon that gives no report is restarted.
Otherwise, where a daemon of another build tells no such address or no network
settings, it is restarted with a line that says so; with `--json` there is no
such line.
With `--json` the host stands in `bedrock_endpoint`, of `status` too, and `null`
is the public address.

`doctor` also names the proxy and certificate settings available to the daemon's
model calls, settings left out with the reason, and settings that only the
terminal or only the daemon has. It compares names, shows no value, and does
not tell whether a particular request used a proxy. With `--json` the settings
stand in `network`, of `status` too, with the members `taken` and `left_out`.
`eidnara doctor` warns where the daemon runs without the certificates of
`NODE_EXTRA_CA_CERTS`. `restart` gives the daemon the proxy settings and
certificates of the terminal, or none where the terminal has none. Where that
drops a proxy or certificate setting, a line says so; with `--json` it does not.

While the daemon runs, `status` and `doctor` ask it for its own report. When none
comes in five seconds they print `running (no report)` and the warning
`host_status_unobserved`, and the exit code stays `0`: the daemon holds its
locks, and nothing more is known. With `--json` the object keeps `ok: true` and
`reason: "healthy"`, which then rest on the locks and the lifecycle record alone.
A script that needs the daemon's own report looks in `checks` for
`readiness.transport` with status `warn` and reason `host_status_unobserved`.

A daemon that works can miss the question too, when it is busy or when its
clients hold all sixteen of its connections. Run the command again, and check
whether your sessions still get answers from Eidnara. If they do, close one
harness and try once more. `start`, `stop` and `restart` name the second case:
they answer `connections_full` with remediation `close_a_terminal`, and change
nothing.

At its start the daemon raises its own limit on open files to what sixteen
connections need. Where the hard limit of the shell that started it is lower,
its log, `status` and `doctor` give the present and the needed number. Raise the
hard limit (`ulimit -Hn`) there and run `eidnara daemon restart`; until then a
session can be refused before the sixteenth.

If no session gets an answer, quit the harnesses and run `eidnara daemon stop`.
It asks the daemon itself, so with one that hangs it can fail with
`shutdown_timeout`, and Eidnara has no other command that ends it. To end the
process by hand, find the process that holds the lock on
`.eidnara-coordination/lifetime.lock` under the data directory. On Linux,
`lslocks --notruncate --output PID,TYPE,MODE,PATH` lists it as the `FLOCK` row
with mode `WRITE` and that path. Confirm that its command line is
`eidnara-host serve`. A daemon of another data directory has the same command
line, and neither that line nor its environment names the directory. Do not go by
the `pid` in `eidnara/run/host-lifecycle.json` alone: the daemon wrote it
earlier, and the number can belong to another process by now.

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
routes bind it. A session review writes no outcome for `eidnara review` to list.
To see what changed, run `/eidnara-memory-mark list` in Pi or OpenCode in the
project whose session was reviewed. Each `eidnara review`
invocation opens one connection to the running daemon and asks it for its build,
and at a daemon of another build it says so and ends. `list`, `show` and `outcome` then bind one
observational route under the `cli` harness with a fresh `eidnara-review:` session, send one
request, print the validated answer, and close. Nothing here changes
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
that finds the Kernel not ready or every write slot taken records nothing. A
decision that the daemon keeps for one principal alone (the
`identity.principal` of `route.open` in the wire document) prints `0` for both
numbers, since the command opens its route without a principal; that `0` does
not say that no session was served the decision. Each count is exact through
2^53. An unready Kernel, a count outside that range, or any other answer
prints `unavailable`, never zero, and exits `1`. On a route whose memory is off
both counts are 0.

`status` asks the daemon for `host.status` only and names no project: the
MemoryReviewer store state, the activation state, whether your own
configuration file turns the session review on, whether the file of the working directory's project keeps that project out of review, and every counter the wire
document lists. `--json` prints the host's health and the block as the command
decoded it, with `null` for a counter that is unavailable, and nothing of your
file.
A counter prints as `unavailable` when the store is not ready or the value is
missing or outside its domain, never as zero; a store or activation state the
host did not report prints as `unreported`, which is not a state the wire
defines. The counters other than the three of the session review, which count
events since the daemon started, are overlapping populations over the whole data
home; no total or ratio is derived. An `open`
activation state means model disclosure for review is admitted, by the
deployment owner's activation record or by the user's `memory_reviewer.enabled`
switch; it is not compaction status, and it applies nothing. Its line "Session
review" says whether your own configuration file turns the session review on;
that review changes memory without asking.

Integers print with their exact digits in text and as exact number tokens in
JSON. Text output strips control and escape sequences; `--json` output is for
programs and is not made terminal-safe. A refusal prints as the protocol's closed terminal, the Kernel's state, or
a validation message; peer payloads, provider text, and error bodies are never
echoed. Exit code `0` means an outcome, proposal, counts, or status was rendered; `1`
means a refusal, a transport failure, or a response that failed validation;
`2` means invalid arguments. The daemon connection is a bearer key, not an OS
sandbox.
