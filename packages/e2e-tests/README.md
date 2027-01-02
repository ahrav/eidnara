# @eidnara/e2e-tests

End-to-end tests for the Eidnara adapters against real harness processes.
The package is private and never published.

## What runs

- **Rust mode only.** The OpenCode harness starts a real `opencode serve`
  with the built plugin bundle (`packages/opencode-plugin/dist/index.js`,
  loaded by `file://` URL) against the daemon's `direct_host_fixture`
  (`crates/daemon`, built with `--features direct-host-fixture`). The runner
  writes the fixture's `host.connection_file` into the user tier, and the
  plugin routes every transform through the daemon. There is no other
  transform mode and no plugin database; the
  harness reads nothing but OpenCode's own session store and the daemon's
  `session.status` route.
- **Pi load smoke.** `pi-smoke` starts the direct-host fixture and a Pi RPC
  process with the built Pi extension (`packages/pi-plugin/dist/index.js`)
  whose user tier names the fixture's connection file. It completes one mock
  turn, checks the tools are registered and that the daemon's m0 leads the
  provider request, and asserts that the isolated plugin data directory
  contains no storage file afterwards.
- **Mock provider.** `src/mock-provider/server.ts` serves the Anthropic
  Messages API shape (streaming and error bodies) so no test needs a real
  model. `new MockProvider({ forward })` instead forwards every request to one
  selected HTTPS Messages endpoint under frozen call, output, timeout, and
  spend limits (`src/mock-provider/forward.ts`); scripting is unavailable in
  that mode. `RustTestHarness.create({ forward })` runs OpenCode on
  `forward.model` at `forward.contextLimit`.
- **Bedrock-only callers.** `bedrock-only-opencode` and `bedrock-only-pi` run
  a deployment whose only model credential is the `amazon-bedrock` row and
  whose environments carry no `ANTHROPIC_*` variable. Memory capture, the
  context researcher, the Memory Classifier, the History Summarizer, and
  Wrapup each complete against `src/bedrock-peer/`, a loopback Bedrock
  runtime that answers `converse-stream` over HTTP/1.1 and cleartext HTTP/2
  only for requests whose SigV4 signature verifies under that row. The
  fixture runs ModelExecution through the real OpenCode and Pi backends
  (`--harness-runtime`): both release closures are materialized from the
  pinned binaries, the Pi closure gains one provider extension that points
  `amazon-bedrock` at the peer, and OpenCode's inline config names the peer
  as that provider's `baseURL`. The live sessions reach the peer through
  `opencode.json` and Pi's `models.json`.

## Retained suite

`mode-manifest.json` lists every test file under `tests/`; each OpenCode
Rust-mode entry is `tier: "rust-only"`, and each Pi entry, `pi-smoke`
included, is `tier: "pi-rust"`. Each
entry names the contracts it covers in `contract_refs`: the port suites carry
`["U5-PORT"]`, and `compression-fidelity-qualification` carries its
property-catalog records `cf-fixture-script-qualification` and
`cf-delivery-credit-requires-published-folded-capture`.
`validate-mode-manifest` fails when a test file lacks an entry or an entry
lacks a file. A file whose every test is `it.skip` must carry a
`quarantined` reason in its entry; the validator refuses a fully skipped
file without one and refuses a marked file that has live tests again. Run
with no argument (`bun scripts/validate-mode-manifest.ts`), it prints the
count of entries and each quarantine with its reason. `bun run
validate-mode-manifest` passes `--mode rust` and prints the retained set
instead, the manifest's own list, one file a line, with no quarantine.
`run-test-selection.ts --part payload` runs the files that name
`PAYLOAD_DIR_ENV`, which dial the built payload package, and `--part fixture`
every other one, so a new file belongs to exactly one part. `--part fixture-1` takes
the first file in start order and every other file after it. `--part fixture-2`
takes the rest. `--jobs 3`, which `test:rust` passes, runs three files at
once, each in a process of its own. So a test writes to directories and ports
of its own alone, and changes no build that other files load.
`rust-stale-preference` runs only
under `EIDNARA_EVAL_S0_BUDGET_MS`, like the S0 campaign.

### Standalone release checks

Run the four [release checks](release-checks/README.md) separately with the exact release artifacts. They are outside the mode manifest and are not part of `test:rust`.

### The walks of `whole-history`

Each walk is one conversation with a real daemon. Behind each request it asks whether
every message is there, as itself or under a summary. A summary begins at 85 percent of
the model's window, or at 800 blocks that none covers. So a loss that hangs on a full
window shows itself only in a walk that fills one.

| Walk | Messages at its start | Window filled to |
| --- | --- | --- |
| grows, in OpenCode and in Pi | 1, on to 1,000 | next to nothing |
| grows in OpenCode while each summary fails | 1, on to 1,000 | next to nothing |
| a subagent of OpenCode | 1, on to 300 | next to nothing |
| fifty messages in one step | 399, on to 451 | next to nothing |
| OpenCode compacts by itself (4) | 301 or 449, and 361 more | next to nothing |
| Eidnara meets a long conversation, in OpenCode and in Pi | 1,000 | next to nothing |
| recomp, in OpenCode and in Pi (3) | 500 | next to nothing |
| back from another first prompt, in Pi (2) | 500 | next to nothing |
| undo in OpenCode, three times | 501, then 480 behind each undo | next to nothing |
| OpenCode takes compaction over and gives it back | 499 | next to nothing |
| edit, summary there, and back, in OpenCode (4) | 501 | 86 percent |
| the same past 800 blocks, in OpenCode | 1,301 | next to nothing |
| the same with a smaller model on the second branch, in OpenCode | 501 | 86 percent |
| the same in Pi, whole and with evicted messages (3) | 500 | 90 percent |
| the same in Pi past 800 blocks | 1,300 | next to nothing |
| the same in Pi, which writes down each time what the user leaves | 500 | 90 percent |
| the same in Pi, with a night behind the first turn of the return | 500 | 90 percent |
| the same in Pi, with a cold cache behind the first turn of the return | 500 | 90 percent |
| the same in Pi with a smaller model, back by it and by the larger one (2) | 500 | 90 percent |
| edit and back in Pi, behind a compaction by an earlier build | 500 | 90 percent |
| edit or return while a summary is under way, in OpenCode (2) | 501 | 86 percent |

A number in brackets says how many walks a line stands for. A new walk gets its line here,
and it has to be red on a daemon with the fault that it looks for.

## Source capture reconciliation

`source-capture-opencode` (tier `rust-only`) and `source-capture-pi` (tier `pi-rust`) run the
scripted source-corpus mix (`src/corpus-sessions/`) with `source_capture.enabled` over a
materialized `crates/daemon/testdata/corpus/repos/ripgrep.json` checkout. Each reads its
harness's own store with the independent reader (`src/source-corpus/`), and requires every
expected unit to be a live source descriptor or a predicted loss (`unit_too_large`,
`secret_bearing`), with no unclassified unit and no descriptor the reader does not name. Both
files also run the capture-off control, and the Pi file runs the cross-harness check.
`bun scripts/freeze-source-corpus.ts --run <store-dir>` freezes the same mix into the corpus,
under the Pi version gate the corpus README's Regenerating section describes.

## Compression fidelity delivery

The direct-host fixture resolves compression fidelity scenarios through the
digest-checked corpus (`crates/daemon/testdata/compression-fidelity.json`).
Three control commands drive it:

- `script-cases` takes `entries`, up to eight corpus scenario IDs or
  `filler`, replacing any earlier queue. An unknown ID, an empty queue, or a
  ninth entry is refused with a typed error code. While a queue is armed,
  every admitted summarizer request consumes its front entry: a scenario
  entry binds its source's approved example to the ordinals the request
  presents, and a filler entry answers with compact fixture-authored
  segments. A request that does not present the source's messages fails as
  `fixture_script_mismatch`, and a request after the queue is empty fails as
  `fixture_script_exhausted`; neither returns default text. A scheduled
  `typed-failure` consumes no entry.
- `filler:N` answers one request with at most `N` compact rows, `echo`
  answers with the default segments whose bodies repeat the presented text,
  `echo:N` repeats it in at most `N` rows, and a scenario ID with
  `@p1-only` serves its approved example without the P2 and P3 bodies. A
  row count outside 1 to 64 is refused as `bad_row_count`.
- `script-status` reports the queue and the lifetime bound, filled,
  mismatched, and exhausted counts. Its `bindings` list the current
  selection's delivered answers: scenario, ordinal range, and answer digest.
  The backend counters keep their existing meaning.
- `script-source` returns a scenario source's native records and leak
  probes. `src/compression-fidelity/delivery.ts` seeds the records into
  OpenCode's own `opencode.db`; the TypeScript side never reads native text
  from the corpus file.

`compression-fidelity-delivery` runs the campaign in
`src/compression-fidelity/campaign.ts`: m1, warm, cold m0, natural decay to
P2 through P5 checked against `decay-oracle.ts`, guard pressure for C1.S5 and
C3.S5, a parser-fallback row, and the capability pins in `capabilities.ts`.
Each case runs against its own harness as a concurrent test, and `test:rust`
passes `--max-concurrency 6`, the limit Bun applies to concurrent tests.
`compression-fidelity-pi` serves C1 through the Pi `context` handler at P1 in
m1 and m0. `compression-fidelity-memory` credits C3's memory example only
when a verified copy reaches `<project-memory>`, recovers it through
`eidnara_search`, and serves C4's omitted row as a hint only while
auto-search is on. Its fixture controls are `memory-seed`, which commits a
verified project memory into an existing decision's scope,
`memory-admission`, which records one admission event on a decision, and
`user-hint-outcome`, which returns the newest auto-search decision and its
ranking trace. The pass line's `admission`, `invocation_bytes`,
`invocation_charged`, and `history_budget` fields feed both.

`review-cli.test.ts` drives the fixture's `review-witness` control for a root
whose memories authority is MODULE. It runs one production MemoryReviewer
worker pass over the host's stores against a scripted local TLS peer: two
fixture-class forms of one decision reach selected proposals, and three
production-class forms abstain `owner_sensitive` before any request. It returns
each selected read and the decision's tokens for the review command to match.

`compression-fidelity-forwarding` runs one OpenCode turn through the
forwarding mock to an in-process provider double: the double calls `read`, the
tool-result turn is forwarded and captured, the final answer reaches the
session, and the canary credential appears only on outbound requests.

`compression-fidelity-qualification` drives one scripted case to accepted
publication and judges the next session-correlated provider request: the
pass line must show an applied recipe served from the transform, the history
must serve the reviewed P1 body, and outside the `<session-history>` wrapper
the request must carry none of the source's leak probes.
`RustTestHarness.tagCaptures` files main requests under their session and
case identity, and `resetMock()`, which `runScriptedToolCall` uses, retains
them before the mock starts a fresh run. With
`EIDNARA_FIDELITY_OBSERVATIONS_DIR` set, each judgment is written there as an
owner-only `opencode-delivery.<case>.<scenario>.<stage>.json` record. CI sets
`EIDNARA_E2E_REQUIRE_FIDELITY=1`, which turns a missing Rust prerequisite
into a failure of the qualification file.

`standing-rules-pi` and `standing-rules-opencode` follow what a user states once to where it has to hold: a rule
is typed in one session, read for memory by a scripted extractor behind the harness's own sign-in, and approved.
A later session of the same project never says it again. Its first request and two behind a published fold have to
show it whole in the section on rules of their `<project-memory>` block. The replay of recorded sessions,
which counts what stands in the first request of a Pi session, sees none of the rest.
`standing-rules-older-store` has an earlier release read the rule, copies its store behind the stopped daemon, and
asks this build on the copy. What fails ahead of the tests, in `beforeAll`, was not read and says nothing of a rule.
The shared part is `src/standing-rules.ts`. `named-session-pi` changes the name in the user file under an open
session of Pi, and asks its status under whose name it goes on, also at a new session, at a reload and at a resumed session,
and the daemon in the first session and behind the reload. It also asks what a session that names a person is given of the rules stated under no name, and
what its mark on one of them takes from the others.

`statement-roads-pi` and `statement-roads-opencode` check that memory keeps apart who said a sentence. Made-up
sentences enter one session by seven roads: typed, printed by a shell command, read from a file, answered by the model,
standing in `AGENTS.md`, and written by the model with `eidnara_memory`, plain and with `User stated: ` ahead. The
scripted extractor proposes every made-up sentence in the messages that capture offers it. It names the user as the
speaker of a user's message, and another for the quotation, so what a real model would name is not judged. A later
session has to be given the typed sentence as the user's, in its block and by its search, and none of the other six so.
Three more sentences are typed after the same words came in the model's answer, in its plain write or in a quotation of
somebody else, and each has to stand in the block and be found as the user's. The shared part is
`src/statement-roads.ts`. It scripts the Anthropic mock.

`two-people-pi` and `two-people-opencode` check that a named person's words stay that person's. Two homes name a person
each in the user file and a third names nobody; all work on one project and one daemon. A sentence is typed under no name.
The first person types a preference, and her agent notes a second one and a fact of the project; the second person types
a rule too. A later session of each has to be given that person's own and the project's, which are the first sentence and
the fact, by its search, in its list and by a `get` of each id; what was typed of them, in its block; and nothing of the
other's. The second person's first session, ahead of its own rule, and a later session of the home that names nobody are
read the same way and have to be given the project's alone. Each list is read ahead of the session's first message, and
each search and `get` behind a route that the run opened last in the first person's name. No request of the second
person's sessions, capture's included, may hold a preference of the first. In Pi a message of the first person also names
a file that the agent then reads: her later session's block has to list it, and neither another reader's block nor a
request of the second person's sessions may name it. The shared part is `src/two-people.ts`.

`compare-scripted` lives one invented workflow in OpenCode on a fresh and an aged project, with each memory means,
against a scripted model (`src/ab-eval/scripted-model.ts`) that answers from what a request shows it. The driver,
`src/ab-eval/compare.ts`, takes the workflow, the harnesses as parsed harness files (`harnesses/`, in the form of
`docs/evaluator.md`), the means, the fixed inputs and the model as values and reads no label. It leaves `records/`, the
manifest and a record for each harness, age and means in the form of `docs/evaluator.md`, which
`eval_runner compare-score` reads. Each record's head says under `run` what its arm lived: whether the sandbox stood,
the search route and what the daemon reported of it, how many distinct texts its memory serves to a search, what
each turn of history sent, the calls that Eidnara took for those turns, and each search index that stood. Beside it stands
`work.json`: for each arm the count of tasks with no answer, whether
Eidnara stored a memory, the state of the daemon's fused search route, and what each turn of history sent. It names each arm's directory under `arms/` as `place` too: a harness prints
its working directory into its requests, so that directory's name states neither the arm's age nor its means.
An OpenCode arm runs with npm offline for its whole life: its first start fetches nothing from the registry and can install only what npm's cache already holds, and a task's own `npm` or `npx` command reads npm's cache alone, which a Pi arm's does not. The member is npm's own setting: a command's own word on it overrides it, and where the caller's npm user and global configuration name one file it does nothing.
A task's turn is stopped at its deadline and recorded as censored, and it ends at a call that passes another of its
budgets or would, whoever's call it is. The test removes what the driver leaves.
A comparison of record is run by `eval:compare`, below.

## Prerequisites and skipping

Every fixture-backed Rust-mode test is wrapped in `describe.skipIf(!rustPrereqs.ok)`, with five
exceptions that are gated on the payload variable alone: the payload suites
(`installed-start`, `payload-fused-search`, `payload-gateway-memory`),
`fixture-production-search` and `retention-scan-admission`. They skip only while
`EIDNARA_E2E_PAYLOAD_DIR` is unset or empty (an
empty value names no payload and skips them as an unset one does). Once it names a directory, a
missing payload file or a missing Rust prerequisite fails each of the five in `beforeAll`, and a
missing OpenCode or Pi fails the payload suites and `retention-scan-admission`.
`detectRustModePrereqs()` (`src/rust-runner/hermetic-host.ts`) requires
Linux, `cargo`, the workspace's `direct_host_fixture` example, and a
shared-memory channel the current runtime can start. The plugin reaches the
daemon only through that channel, and OpenCode embeds the same Bun release
the test runner uses, so the probe predicts the plugin. The probe gates exact
external-buffer bounds, detachment, and cleanup hooks; transfer prevention is
reported (`transferPreventionMechanism`), not gated, because Bun 1.3.x has no
working `worker_threads.markAsUntransferable` and Node refuses to transfer
external buffers on its own. A runtime that fails a gated mechanism skips the
suite and prints `shared-memory channel unavailable on this runtime: <reason>`.

`pi-smoke` is wrapped in `describe.skipIf(!prereqs.ok)`, which needs the Rust-mode
fixture prerequisites and the Pi prerequisites. `detectPiPrereqs()`
(`src/pi-runner/spawn.ts`) requires `@earendil-works/pi-coding-agent`
(installed as a dev dependency of `packages/pi-plugin`, resolved from that
package's `node_modules` or the root `node_modules/.bun`), `node` on `PATH`
at or above the floor `packages/pi-plugin/package.json` declares in
`engines.node` (Pi's CLI runs under Node and loads the extension into it),
and the built Pi extension. With
`EIDNARA_E2E_REQUIRE_PI=1` an unmet prerequisite fails the file instead of
skipping it; both fixture runners of the `native-addon` job set it because they provide
all three, so a skip there would mean a resolution or layout regression.

The Bedrock-only files, those on standing rules, `gateway-opencode`, `named-session-pi`, `compare-scripted`,
`retention-scan` and `retention-scan-admission` also need
the pinned OpenCode (`opencode` on `PATH`
resolving to the `opencode.exe` the OpenCode release closure pins), `node`
on `PATH` matching the Pi closure's interpreter pin, and `npm` with registry
access: the first run installs `@earendil-works/pi-coding-agent` at the
pinned version with `npm install --global` into `eidnara/e2e` under
`$XDG_CACHE_HOME` (or `~/.cache`), a directory the invoking user owns with
mode `0700`. The release closure pins the package's `package.json`,
its `dist/bundle/`, and three packages beside the bundle (`jiti`, `typebox`,
`@silvia-odwyer/photon-node`), each an exact version in the package's
`dependencies`, at the paths a global install gives them under the package's
own `node_modules`. The bundle also names `quickjs-wasi`, `kerberos`,
`bufferutil`, `utf-8-validate` and `@earendil-works/pi-tui`; the closure omits
them, and the daemon's `--print --no-tools` run reaches none of them. Every
existing directory above the cache must belong to the invoking user or root
and be closed to other users' writes unless it is sticky. The install goes
into a fresh directory beside its prefix, is checked there, and is renamed to
the prefix when the cache has none. A later run uses the prefix while it is
private and every file the closure pins from it matches its pin; any other
prefix stops the run with the path to delete. A different binary skips these
files, but for the tests of `compare-scripted` that score laid-out stages and
need the Rust-mode prerequisites alone, and for `retention-scan-admission`, which it fails once a payload is named.
`EIDNARA_E2E_REQUIRE_PI=1` turns that
skip into a failure.

## Commands

```bash
bun run test                      # unit tests for the harness, scripts, and incident pool
bun run test:rust                 # the retained Rust-mode suite (skips when prerequisites are unmet)
bun run test:rust --part fixture  # its files that need no built payload; `payload` for the others
bun run test:incidents:rust       # the incident pool over the Rust harness
bun run validate-mode-manifest    # every test file has an entry and every entry a file
bun run validate:incident-history # catalog, adjudications, and source inventory agree
bun run mutation:rust-fm          # apply each FM-OC mutation, run its test, revert
bun run eval:compression-fidelity --baseline <dir> --candidate <dir> --reviews <dir> --out <dir>
                                  # assemble fidelity evidence into a private manifest and report
```

`test` builds `packages/opencode-plugin/dist/index.js` when it is absent.
`test:rust` rebuilds `packages/opencode-plugin/dist/index.js` and
`packages/pi-plugin/dist/index.js` on every run, so edited plugin sources
are never exercised through a stale bundle, and builds
`packages/shm-native/index.js` (the Node entry the extension imports) when
it is absent; run `bun test tests/pi-smoke.test.ts` directly only after
`bun run ensure:pi-dist`.

Environment:

- `EIDNARA_E2E_MODE=rust` is the only accepted mode; `run-test-selection.ts`
  exits 2 for any other value.
- `EIDNARA_E2E_REQUIRE_PI=1` makes `pi-smoke` fail rather than skip when a Pi
  prerequisite is missing.
- `EIDNARA_E2E_RELEASE_FIXTURE` and `EIDNARA_E2E_RELEASE_PI_PLUGIN` name an earlier release for
  `standing-rules-older-store`: its `direct_host_fixture`, built with the `direct-host-fixture` feature, and its
  `packages/pi-plugin` with `dist` in it, behind a `bun run build` of that whole tree. Without them the
  file prints `NOT READ` and skips, and `EIDNARA_E2E_REQUIRE_RELEASE=1` turns that into a failure.
- `EIDNARA_E2E_WHOLE_HISTORY=1` makes `whole-history` look at a growing OpenCode
  conversation behind each of its thousand messages, and not behind about every
  thirtieth. It is meant for a nightly run and the one ahead of a release.
  Every run of the file prints a table behind its tests: in which states of its
  history a conversation stood, which move followed, and where none ever did.
- `EIDNARA_E2E_LOST_DAEMON=1` makes `whole-history` make each move once more while the
  daemon stands still for four seconds, while it is gone, and behind a new start of it.
  It prints a line for each: what went out, how much of the model's window it takes, how many
  messages stood in it themselves, what the user was told of a wait, and when a pass applied again.
  A request over the estimated window, no applied pass within eight probes, or a stopped Pi prompt
  reaching the scripted provider while the daemon is slow or gone fails the drill. Pi's own compaction
  calls are not user requests. OpenCode drives the messages adapter directly, including its stop
  entry point, not the event hook or a real OpenCode Escape. CI makes a prompt, an edit and the way
  back alone, while the daemon is gone.
- `EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN` and `EIDNARA_E2E_EVAL_RUNNER_BIN`
  override the daemon example binaries (defaults
  `target/debug/examples/direct_host_fixture` and
  `target/debug/examples/eval_runner`, built on demand with the
  `direct-host-fixture` and `eval-runner` features). A set variable must name
  an executable file; a stale path fails the prerequisite check and the build
  step rather than falling back to a build. A runner built before
  a change of the isolation record's form refuses the record at the report's
  step: build it anew with
  `cargo build -p daemon --example eval_runner --features eval-runner --locked`.
  `scripts/check-rust-prerequisites.ts --build` builds whichever examples are not yet resolved.
- `EIDNARA_RUST_E2E_FOLD=1` and `EIDNARA_RUST_E2E_DUPLICATE_IDS=1` enable the
  two tests that drive the daemon past its pressure thresholds.
- `EIDNARA_E2E_PAYLOAD_DIR` names a built payload package, such as
  `packages/host-linux-x64-gnu` after `bun run payload:dev`, and runs
  `tests/payload-fused-search.test.ts`. The suite starts that package's
  `eidnara-host` over the OpenCode harness's data root and points OpenCode and
  the Pi RPC process at it. It installs the fixture admission pair that the
  `search_admission_records` example writes for the payload's embedding bundle
  (`EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN` overrides that binary). Both
  `eidnara_search` tools must then rank a memory created before admission and
  one created after it through the fused route's dense lane. With the variable
  set, a missing payload file, OpenCode, or Pi fails the suite.
- The same variable runs `tests/fixture-production-search.test.ts`, which
  starts the direct-host fixture with
  `--query-route production --local-embeddings-manifest
  <payload>/payload-manifest.json` and compares it with the default fixture.
  It checks the fixture's startup line and `match=fused` results, and reports
  recall@5 and recall@10 of the legacy snapshot scan and of the production
  route for paraphrased questions over generic project memories, as one
  `[paraphrase-recall]` JSON line.
- The same variable runs `tests/payload-gateway-memory.test.ts`, which starts
  the payload daemon with no harness, writes one memory with each plugin's
  `eidnara_memory` tool in one Git repository, and finds and reads both
  through a `gateway` process of the payload's launcher, whose Find must leave
  out a memory of another workspace that the launcher's seeding mode wrote. It
  needs `git` on `PATH`, and a missing payload file, OpenCode, or Pi fails it.
- The same variable runs `tests/retention-scan-admission.test.ts`, the sessions of
  `tests/retention-scan.test.ts` with a search index that the daemon builds over that payload's embedding model.
  In them a tool that the user's `retention.transient_tools` lists returns a made-up value, which the model's
  first answer repeats and no later text. A search of every file, name and SQLite cell below the session's
  directory, and of what the programs printed, in the forms that the run lists, has to find it in the harness's
  own files alone, and with the tool unlisted in the stores that `HELD` in `src/retention-report.ts` names.
  `bun scripts/run-retention-scan.ts` runs
  the sessions of the second file there by one command, and behind them those of the first where a payload is built,
  and prints each place that it finds. Its header says what `TMPDIR` has to be. Where the temporary directory
  is none for a session (a data root below it would pass 82 bytes, or a directory at or above it is open to
  another user's writes without being sticky, or holds a repository or a file that a harness reads),
  `tests/retention-scan.test.ts` skips with that cause printed unless `EIDNARA_E2E_REQUIRE_PI=1` is set, which
  fails it, and `tests/retention-scan-admission.test.ts` fails once a payload is named.
- The same variable runs `tests/installed-start.test.ts`, the one test in which
  a harness starts its own daemon. It copies the files that the packages
  publish into an install of its own, since a plugin takes the payload from a
  real directory in its install and from no link, and writes no
  `host.connection_file`. The plugins are registered as setup registers them:
  OpenCode names the package directory, and Pi the `packages` of its settings.
  OpenCode's first message starts the daemon, and Pi
  and a second OpenCode join it; on a second data root Pi's first message
  starts it, and OpenCode joins. The start of a harness that joins brings the daemon
  the copy of that harness which it runs summaries with. The suite needs the OpenCode and Node
  versions that `release/harness-closures/` names, and `npm`, which installs the Pi
  named there once into the cache; the daemon can run no Pi of another layout. Each
  of its two daemons copies the payload once more.

### Production search in the direct-host fixture

The fixture ranks `eidnara_search` through the daemon's production query
route when it starts with both `--query-route production` and
`--local-embeddings-manifest <path>`; it refuses either flag alone. `<path>`
is a built payload's `payload-manifest.json`. The fixture then:

- installs `QueryRouteLimits::production()`, the limits `eidnara-host serve`
  installs;
- runs the embedding lane on the payload's `gte-modernbert-base-f32` bundle
  and ONNX Runtime library through the constructor `eidnara-host serve` uses
  (`crates/daemon/src/bin/eidnara_host/payload_local_embeddings.rs`). The ONNX
  Runtime library and the bundle manifest are checked against the SHA-256 the
  payload manifest records, and each model file against the bundle manifest's
  digest;
- installs the fixture search admission pair, the records the
  `search_admission_records` example writes, under its `--state-root`. The
  records carry no qualification measurement, and the repository carries no
  production manifest to copy. They admit the projection under every hook,
  and `search_admission_records/records.rs` sizes their limits for a data
  home that fills the kernel's 4 GiB artifact cap at a mean of 4 KiB of
  evidence per source descriptor revision (1,048,576 revisions), with a
  source hold of the kernel's 30-day maximum, one hour for a rebuild slice,
  and a reader lag of 1,024 commits. A rebuild scans every descriptor, holds
  the whole decoded corpus as one batch, and stages the whole projection
  file, so the row, byte, and disk limits scale with the store; the file
  states each derivation.

ModelExecution side calls keep the fixture's own routing: its controlled
backend, a cassette, or the closures `--harness-runtime` names. The memory
reviewer stays detached, because it signs requests straight to Bedrock and
changes memory visibility rather than ranking.

To build the payload, run `bun run inputs:fetch`, which downloads the locked
model, tokenizer, corpus, and ONNX Runtime archive into `target/host-inputs`
and verifies each against `release/production-inputs.lock.json`. Then run
`cargo build -p daemon --bin eidnara-host --locked`,
`bun run --cwd packages/shm-native build:native`, and `bun run payload:dev`,
which stages `packages/host-linux-x64-gnu/payload-manifest.json` and
`payload/` from that cache without a network. A cache copied from another
machine, or passed with `--inputs-dir <dir>`, is re-verified against the lock.

The route in use is observable four ways:

- the fixture prints `direct_host_fixture: search route production, embedding
  model <model>, payload <path>, admission from fixture records` on stderr at
  startup;
- `session.status` reports `search_admission.state`, which reads `admitted`
  once the projection opens;
- `eidnara-host search status`, run with `XDG_DATA_HOME` set to the fixture's
  `--state-root`, prints the lifecycle record, the admission, and a `progress`
  block with the projection's lag behind the kernel tip (`lag_commits`), the
  counts of rebuilds recorded, completed, and renewed since the fixture
  started, and the reason the last slice gave for leaving the record or its
  Current family where it was (`blocked`);
- each result the route ranks renders `match=fused lanes=<lanes>`. A search
  that falls back to the scan carries a note. Where the daemon holds no
  admission (`no_manifest`), since no admission record is installed or it has
  just started, it reads `Memory: ranked search is not set up on this
  installation, or the daemon has just started; this answer reads the stored rows.`; for every other reason
  but `disabled`, it reads `Memory: the fused search route is unavailable
  (<reason>); results come from the legacy snapshot scan.`.
  On the default fixture a search that asks the
  route has the reason `disabled`, and its note opens with `Memory: the
  daemon's ranking is off for this session (disabled)`. Prose of more than 16
  words goes to the snapshot scan without asking the route and carries no note,
  so a missing note does not show that the route served; `match=fused` does.

## Incident pool

`src/incident-pool/` runs registered incident cases in isolated child
processes over the Rust harness. Each case child appends one JSON envelope
to the file named by `EIDNARA_INCIDENT_ENVELOPE_PATH` inside its case
workspace; the runner reads it after exit and classifies a missing,
duplicate, oversized, or malformed envelope. `incidents/catalog.json`,
`incidents/adjudications.jsonl`, and `incidents/source-inventory.json` carry
the Rust variants that the source-linked regression scenarios back;
`validate:incident-history` checks them against each other.

## Mutation drills

`mutations/*.json` record text mutations of
`packages/opencode-plugin/src/hooks/context/transform-session-client.ts` and of
`crates/daemon/testdata/differential-golden.json`, with the test that must
turn red under each. The `mutation:*` scripts apply a mutation, run its test,
record the outcome, and revert. A drill refuses to record evidence from a
suite that skipped, so the records stay `null` with an `adequacy_finding`
until the runtime can start the shared-memory channel.

## CI

The `native-addon` job installs OpenCode 1.19.6 and Node 24.24.0; the Pi suites run the
Pi 1.10.0 the pi-plugin package pins, and the Bedrock-only files install the release
closure's Pi, the same 1.10.0, for model execution. Each of the three runners builds the
daemon examples it needs, exports their paths through the variables above and sets
`EIDNARA_E2E_PAYLOAD_DIR`. The `payload` runner runs `test:rust --part payload` and
the mutation drills after its payload smoke builds that directory.

The other two run `test:rust --part fixture-1` and `test:rust --part fixture-2`.
Both set `EIDNARA_E2E_REQUIRE_PI=1` and `EIDNARA_E2E_REQUIRE_FIDELITY=1`.
Neither builds a payload, so a file that dials one without `PAYLOAD_DIR_ENV` fails.
The first also runs `test:fixture-contract` and `validate-mode-manifest`.

## Eidnara on/off evaluation

What you need:

- `opencode` 1.19.6 and the pinned `node` on PATH
- `npm` on PATH for a Pi arm or an arm with Eidnara, and `git`
- the release `direct_host_fixture` (`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`), or `--fixture-bin <path>`
- the shared-memory addon (`bun run --cwd packages/shm-native build:native` at the repository's root)
- AWS credentials that Bedrock answers for in `AWS_REGION`, else `us-west-2`
- for isolation between arms, passwordless `sudo` that can create mount and PID namespaces
- an `--out` that is missing or empty

`bun run eval:ab` builds the OpenCode plugin bundle and the Pi extension
from the current sources, then runs one seeded project world through Pi and OpenCode with and without
Eidnara and records every turn and model call. `bun run eval:ab:report <out>`
prints accuracy by fact kind, a paired on/off test, turn latency, model calls
and tokens per caller, the scripted turns, and memory.

- The world (`src/ab-eval/world.ts`) is a synthetic service repository plus
  coding sessions. Fact turns plant decisions, corrections, constraints,
  incident IDs, cross-session facts, and error codes that exist only in test
  output; probe turns ask about each fact once. Grading is a whole-word token
  match, so no judge runs.
- The Bedrock gateway (`src/ab-eval/gateway.ts`) answers filler and fact turns
  with scripted assistant steps whose tool calls run in the harness, and
  forwards probes, native compaction, and every Eidnara model call to Bedrock
  with the caller's AWS credentials. A scripted turn spends no model time, so
  its wall time is harness and plugin overhead.
- Arms (`src/ab-eval/arms.ts`): `pi-off`, `pi-on`, `pi-onraw`, `pi-keyed`,
  `oc-off`, `oc-on`, `oc-keyed`. Each Pi arm launches the closure's pinned `dist/bundle/cli.js` of that Pi 1.10.0 install,
  the release the pi-plugin package pins, with Node's compile cache and jiti's transpile cache off as the
  daemon's Pi child runs. On `pi-on` and `oc-on` the
  closure gateway strips a temperature from the daemon's model calls, since
  Opus 5.6 on Bedrock takes the value 1 and refuses lower ones. `pi-onraw`
  forwards those calls as they come. The daemon asks for no temperature, so the
  two differ only for a build from before that. On every arm the gateway removes
  a `thinking` request field of type `enabled`, which the model refuses, and
  forwards one of type `adaptive`
  unchanged. The model needs the data retention mode `aws_review`, or the legacy
  `provider_data_share`, set for the `bedrock-runtime` endpoint in the gateway's
  region (`AWS_REGION`, else `us-west-2`), unless the account has zero data
  retention approval for it. Without that, Bedrock refuses each forwarded call
  with a `ValidationException`. Before any arm starts, the command sends one request to the provider and ends
  with one line where no answer comes. `pi-keyed` and `oc-keyed` load nothing of Eidnara.
  They give the harness two tools over a plain log of the turns the arm lived:
  `lookup` returns the turn of an id, and `search` the turns that hold every word
  of a query, newest first. A tool server beside the harness reads the log,
  `arms/<arm>/keyed/turns.jsonl`, and the calls it answered stand in
  `results/<arm>/keyed-calls.jsonl`. The log holds the turns alone: what `lookup`
  and `search` themselves returned is not logged again. Eidnara arms answer a search by the fixture's scan of the stored rows; `eval:compare` starts them on the
  production search route where it is given a payload's manifest. They run the release `direct_host_fixture` with the pinned
  harness closures: `target/release/examples/direct_host_fixture`, or the
  `--fixture-bin` path, built with `cargo build -p daemon --example
  direct_host_fixture --features direct-host-fixture --locked --release`, and
  the shared-memory addon from `bun run --cwd packages/shm-native
  build:native`. An unknown or repeated arm name, a flag value outside its
  documented set, a flag the command does not know or sees twice, a stray
  argument, a missing fixture, an
  addon that cannot load, or a `node` or `opencode` on PATH other than the
  pinned release fails the run before any arm starts, and an arm whose
  harness or daemon exits fails at the next turn.
- When passwordless `sudo` can create mount and PID namespaces, each harness
  runs in its own mount and PID namespace. Empty mounts cover `/tmp`, the
  home directory, and the run directory, and the arm's own directory is
  mounted back; the arm's `/proc` lists only its own processes. The harness
  runs as the invoking user with
  `no_new_privs` set, so `sudo` inside the arm stays unprivileged. The run
  directory must sit outside the repository and the harness install
  directories. `--sandbox off` runs without isolation. Under the default
  `--sandbox auto`, where `sudo` cannot make the namespaces, the run goes on without isolation and says so in its first
  line and in `options.json`.
- Each run writes to a fresh directory: `--out` must be missing or empty, one
  run claims it exclusively, and the default is a timestamped directory under
  `<tmp>/ab-eval/runs/` that `runs/latest` links to. The command exits nonzero when any arm fails,
  when a probe got no answer, or when an arm with Eidnara stored no memory; its last lines say which, and
  the other arms' results stay in the directory. An arm writes
  `results/<arm>/done.json` once its teardown succeeds; the report reads the
  requested arms from `options.json` and refuses an arm without the marker,
  one whose recorded turns differ from the world's count, and a record that
  does not parse.
- A turn that reaches its timeout is aborted, and the next turn starts once
  the harness has stopped it. The gateway retries throttled Bedrock calls
  until the turn's deadline.
- `--stall-at <session:turn,...>` stops the daemon for `--stall-ms` before
  those prompts, once the daemon is observed stopped, to exercise a pass that
  misses its deadline. A key the world
  has no turn for, or a selection without an Eidnara arm, fails the run before
  it starts.
- The gateway answers a request whose estimated input exceeds the arms'
  200k window with `prompt is too long`, as a model with that window does;
  `--enforce-window off` forwards it to Bedrock.

```sh
PATH=<dir with opencode 1.19.6>:$PATH bun run eval:ab --tier m --seed 21 \
  --arms pi-off,pi-on,oc-off,oc-on --out "${TMPDIR:-/tmp}/ab-eval/runs/m1" --pace-ms 2000
bun run eval:ab:report "${TMPDIR:-/tmp}/ab-eval/runs/m1"
```

Tiers: `xs` (2 x 24 turns), `c` (1 x 170), `s` (3 x 110), `m` (12 x 260),
`l` (40 x 600). The count is the turns of every work session, its own probes
included, for every seed; a later session opens with the cross-session probes
that are due, and one final session holds only probes. `--plan` prints the sessions, the turns an arm and the probes of a tier
and seed and starts nothing. Run reports stay outside the repository.

## A comparison of record

`bun run eval:compare` makes one run of the comparison of memory means: for each harness file and each age of a workflow's
project it lives the harness alone, with a keyed lookup and with Eidnara, and leaves one directory. The directory holds
`records/` with the manifest and a record for each means of a cell, `isolation/` with the records of the isolation test set
on a real build,
`fault-cases.tsv`, the scores, and `report/` with the report and, for a run of record, the gate's report object. The means
are `none`, `keyed`, `eidnara` and `eidnara_off`, Eidnara installed with its memory turned off. `--means` can also name
`eidnara_light` for OpenCode and `eidnara_no_notes` for Pi, Eidnara with one default changed. `docs/evaluator.md` defines
each score and says how a miss is counted by its stage under "Comparison of memory means".

Among files, the isolation set looks for a deleted or erased text under the daemon's data root alone. It reads no file of a
harness or a plugin and does not see a text in base64, in a compressed log or among the terms of a search index.

The command takes harness files, a workflow file, a file of the four fixed inputs, a labels file and optionally a thresholds file,
which it hands to the scoring step by path and does not open, and an output directory that is missing or empty.
The path of `--out` stands in each arm's working directory, so give it a name that tells nothing of the run.
The form of
the file of inputs is `GivenInputs` in `src/ab-eval/compare.ts`. `--help` says what it needs, and `--plan` prints the cells, the sessions, the
turns and the probes and starts nothing; where the run would refuse a harness for a means, or the inputs for their tools, the
plan ends with the same line and prints no cell. No command writes a workflow file or its labels file: `splitPair`
(`src/ab-eval/workflow.ts`) makes both from a pair of projects, and `buildPair` (`src/ab-eval/world.ts`) generates such a
pair.

With `--kind` the run is a run of record. The command then refuses to start without the sandbox, without a payload manifest
for the production search route, on a checkout that is not clean, with a harness file that the checkout does not track, with
a harness file of another release than the pinned one, and with labels, thresholds or a workflow that an arm could read, or
an `--out` that is not below `/tmp` or the home directory; it launches each arm in the sandbox and on the production search
route. Without `--kind` it runs the same cells as a trial and writes no gate object.
A run with Eidnara, its memory on or off, needs `opencode` 1.19.6, the pinned `node` and `npm` on PATH, also where the one
harness is Pi. Every run, a trial too, needs the release `direct_host_fixture`:
`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release`. Ahead of a run of
record, build it at the commit that the manifest will name. Ahead of
`bun run payload:release`, which makes the payload and its manifest, build the program that it packs:
`cargo build -p daemon --bin eidnara-host --locked --release`.
A harness that can only call tools is given `none`, `keyed` and `eidnara`, the last by the tool mode of the
`eidnara-host` that the payload of `--payload-manifest` holds; without that flag such a run is refused. Nothing is captured
in such a harness, so the script of the history writes down each typed message with `memory_write`, and the report says what
the arm then shows. `harnesses/claude-code.json` is the file of one: put `claude` of its release on PATH. What a harness's
file does not hold is printed as `not offered`.

`pace_ms` in the inputs is the period from the start of one turn to the start of the next, in every arm alike. A turn whose work,
the product's with it, has not ended by then is waited for and counted as late, and the record and the report say how long an
arm was waited for. Fix the period ahead of a run so that few turns are late.

For a result that stands, make two runs, the second with `--order turned` and a `--cause` that says so, and lay them beside each
other with `bun run eval:compare:spread`: a bound is met or not met there only where both runs say so.

The command keeps a journal beside the workflow's file (`<workflow>.starts.jsonl`), a line at each start ahead of the first
arm and one at its end. The manifest lists every start of that workflow with its cause and its end, so a run that was thrown
away and made again is named in the one that is kept. An end is in the command's own words: what a harness printed stands on
the console and in the run that it broke. The report is made ahead of its own run's end and says so. A run of record of a workflow that was started before is refused
without `--cause`, which says why it is started again. Keep the journal with the workflow: a copy of the file alone begins a
list of its own.

Each arm is held to the same inputs. Ahead of each task every arm pauses for the same ten seconds where the run has the
production search route, with its session open, and the report says of each arm how long its sessions stood open and how
much of that were the driver's pauses. The budgets of a task (`budget` in the inputs) are over the calls of the harness and
those of the product together: a task ends at the call that would pass one, or behind a call that only its usage shows to have
passed it, is not correct, and its row and the report say which budget it was and whose call. From there on the gateways
refuse the harness's calls for the task. The product's own go out and stand in its row, since the product would ask again
in a later task. A call counts by an estimate from its bytes until its usage
arrives, and the estimate lies above the provider's count as a rule. In the two runs published ahead of 2 January 2027 the
arms with memory alone paused, behind each turn, and no budget but the deadline ended a task, so lay their figures beside
those of a later run only with that word.

A run of record also needs a second system user, named in `PORTABLE_ISOLATION_OTHER_USER`, that this user reaches by `sudo -n -u`
and that can read the checkout, for probe 5.17 of the isolation set. Without one the command refuses the run ahead of its start, as it does without the
sandbox; `docs/evaluator.md` has the two commands that the host has to answer.

The command ends nonzero, and names the state, where a task got no answer or an arm with Eidnara stored no memory, where no
arm answered a task whose value stands in its own request, and then no bound is met, where the
isolation target or the older-store test failed, where the checkout or a binary changed under a run of record, or where a
run of record has no gate object; the report is written all the same. It writes no gate object where an input is absent,
where the isolation target failed, where the checkout or a binary changed during the run, where the isolation records are of
another daemon, where a case is short, as where one probe did not run on the build, or where two records of a cell differ in a
fixed input; the scoring step
refuses such records, and the command ends there with that step's line and status. But for the name of the directory in
which a run of record sets their records aside, the report does not name a failed target or test: a case that left no record
reads there as one that was never started, and the command's last lines name the failure.

Where an arm ends the run, the command starts nothing more but the two steps over the records that stand: `broken-arm.txt`
holds what ended the run, and such a run has no gate object. Its report prints the checkout's list of fault cases and says
that it found no result of them. The command does not look for a changed checkout or binary there, and neither does a report
that is made by hand over such a run. What the arms ahead of it lack stands in the report alone.
Where the run's own files cannot be written there either, as on a full disk, the command prints two lines, starts neither
step and ends with 1; the two steps over a copy of `records/` serve then too.
Ahead of the first arm the scoring step runs once over the manifest alone. Where it refuses the labels or the thresholds, the
command ends with its line and status, and the same `--out` serves again; labels with a task more or less than the workflow's
are told behind the arms. A run that was stopped from outside, or that ended in one line behind its manifest, has no report.
Copy its `records/` into a new directory, and run
`eval_runner compare-score --run <new>/records --labels <file> [--thresholds <file>] --out <new>/scores.json` and
`eval_runner compare-report --run <new> --scores <new>/scores.json --out <new>/report` with the run's own labels and
thresholds. Such a report has no gate object and says that the fault cases are not stated; without the thresholds of a run
that had them it says that no bound was given.

Keep a run's report outside the repository.

Given an earlier release's fixture and Pi plugin, the command also runs the older-store test and leaves its result in the
run's directory.
