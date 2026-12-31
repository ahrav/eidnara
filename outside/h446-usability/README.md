# Seat h446 (outside, use, usability): a person's list of models for Eidnara's own work

Campaign eid-1, 31 December 2026, for the source's statement O5.4 (optional model work runs through the host's
accounting, deadlines and cancellation). The programs and the records of the seat's bet. The findings and the table
are requests to the campaign's lead (`OUTSIDE-use-chain-*`); no file here belongs in a tree that a ticket lands.

The bet: a person writes a list of models for Eidnara's own work as the schema lets them
(`history_summarizer.model` with `fallback_models`, the same pair under `context_researcher`), and the list's first
model answers, refuses, hangs or has a name no harness lists. Which model each request names, when, what the person
is told, and what the harness's cancel does.

The runs were made in a tree of the default branch at `0c8b9e4804` with a release `direct_host_fixture` daemon
(`cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked`), the
TypeScript packages and the shared-memory addon built in that tree, the pinned harness closures (Pi 1.10.0 under Node
24.24.0, OpenCode 1.19.6), Bun 1.3.14, on x86_64. Every text is made up and no request left the host.

## The programs

The stage, the supplier, the door and the helpers are seat h403's (`outside/h403-ergonomics` on
`eid-outside/eid-1/outside-h403-ergonomics`, themselves after the seats h280 and h244), with these changes.

- `meter.mjs` (Node 24): the supplier. Added: `byModel` in the control file, a rule keyed by the model id of a
  request's path (`fail` with a status, `fail.times`, `holdMs`, `purposes`), and `rulesRead`, the numbers of the typed
  rules that a request of the product's own carries.
- `stage.ts` (Bun): the second model is Sonnet 4.6 of Bedrock, which both pinned harnesses list.
- `up.sh`, `down.sh`, `lib.sh`, `rpc-door.ts`: names and the scratch's place alone.
- `pi-chain.sh <kind> <state> <base-port> [suffix]`, `oc-chain.sh` the same: one cell. Kinds: `X` two typed rules;
  `L` eight typed rules six seconds apart; `N` one rule, then a second process (Pi) or a new session (OpenCode) with
  nothing typed; `S` typed rules until the sorting; `F` a fold; `A` `/eidnara-aug`; `AC` `/eidnara-aug` and the
  harness's cancel while the researcher's request stands (`ABORT=person|own` for OpenCode); `FD` (OpenCode alone) a
  fold and the session's deletion while the fold's request stands; `FOLDS=2` of `F` folds twice. States of the list's
  first model: `ok`, `noaccess` (403), `throttle` (429), `fault` (500), `stall` (no answer), `garble` (a whole answer of
  no use), `unknown` (a name no harness lists). `CONFIG` and `CONTROL` replace the list and the supplier's rule; the files `config-*.json` and
  `control-*.json` hold those of the named cells. `WAIT`, `FOLDWAIT`, `TURNS`, `PAUSE`, `OPENWAIT`, `AFTER` are waits.
- `tui-chain.sh <pi|oc> <state> <base-port> [suffix]`: one cell at a terminal (a tmux pane of 150 by 45, after seat
  h280's stage): one typed rule, `IDLE` seconds with nothing typed, a second rule; the pane's text at four moments as
  `screen-<moment>.txt`. With `KIND=aug` it types `/eidnara-aug` behind the first rule and presses Escape while the
  researcher's request stands.
- `pack.sh`: the small records copied into `runs/`. `table.sh`: `table.md`, one row a cell.
- `sentences-draft.md`: the sentences a ticket could add to the README and the schema, each with its cells.
- `doctor-list-of-four.txt`, `doctor-project-file.txt`: what `eidnara doctor --harness opencode` printed for a user
  file with a list of four, and in a project whose own file names a list, each in a home, a configuration directory
  and a data root of its own.

To run a cell from the tree's root: `S=<scratch> RUNS=<dir> outside/h446-usability/pi-chain.sh X noaccess 21040`.
Take base ports below 32768, twenty apart.

## The records (`runs/<cell>/`)

`timeline.txt` (what the driver did and read, with the time), `own.tsv` (the product's own requests at the supplier:
seq, purpose, model as A, B, C, D or U, caller, outcome, status, start, ms, the caller's leaving, the typed rules a
request carries), `meter.jsonl` and `meter.tsv` (the supplier's whole ledger), `rpc.jsonl` (Pi's RPC stream),
`notices.txt` (what Pi was asked to show), `toasts.txt` and `session-errors.txt` (from OpenCode's `/global/event`),
`status-*.txt` (`/eidnara-status` as the program got it), `stats-*.json` and `books-*` (the harness's own account),
`ledger-end.json` (the daemon's own readings through the stage), `host-end.log`.

Two cells are void and kept: `void-oc-X-throttle-b-not-listed` (the stage's second model was Sonnet 4.5, which
OpenCode 1.19.6 does not list) and `void-pi-F-stall-cell-ended-at-38s` (the script's wait for the fold was 30 s).

## Which build a cell ran on

- Cells that began before 15:52 UTC: the plugins built from `0c8b9e4804`. The Pi cells that began before 15:31 have
  Sonnet 4.5 as the list's second model, every other cell Sonnet 4.6.
- OpenCode cells that began between 15:52 and 16:13 UTC: OpenCode's plugin built with the first prototype (below).
  It changes what `/eidnara-aug` does behind OpenCode's cancel of the researcher's session, which one of them makes
  happen: `oc-AC-stall-own-proto`. The others are `oc-N-noaccess`, `oc-F-fault`, `oc-A-throttle`, `oc-A-fault` and
  `oc-A-noaccess-list4`. Pi's cells of that time ran on the tip's build.
- Cells named `-again` (from 16:15 UTC): both plugins built with both prototypes.
- Cells named `-r2` (from 16:25 UTC): a second run of fourteen cells on the plugins built from the tip's source
  again (`git checkout 0c8b9e4804 -- packages/opencode-plugin/src packages/pi-plugin/src`, built, and the branch's
  source put back behind them). Each has the first run's requests, model by model.
- Cells named `-twofolds` (from 16:31 UTC, `FOLDS=2`): two folds of one session, on the plugins built with both
  prototypes. The fold is the daemon's and no prototype touches it; the readings of these cells have the second
  prototype's second pass.
- Cells named `-projectlist`, `-projectmodel` and `-string` (from 16:34 UTC): the same build. `PROJECT_FILE` of the
  cell scripts writes the project's own `.eidnara/eidnara.jsonc` before the harness starts (`project-file-*.json`);
  `config-fallback-as-string.json` writes the list as one string.
- `oc-FD-stall` (16:40 UTC): the same build, with `control-fold-held.json`.
- `pi-T-noaccess` and `oc-T-noaccess` (16:46 UTC): the plugins built from the tip's source once more;
  `pi-T-noaccess-again` and `oc-T-noaccess-again` (16:51 UTC): the plugins with both prototypes.
- `pi-T-stall-aug-escape` and `oc-T-stall-aug-escape` (17:03 UTC): the plugins built from the tip's source once
  more, with `control-researcher-held.json`.
- Cells of the state `garble` (16:55 UTC): the plugins with both prototypes, neither of which acts where every call
  is answered.

## The product commits on this branch

- `f85b98b23b`: one case in `packages/opencode-plugin/src/features/context/context-researcher/agent.test.ts` that
  fails at the tip (one prompt wanted, two made). `58062f5f83`: a prototype in `agent.ts` under which it passes:
  OpenCode's own cancel of the researcher's session ends the walk of `fallback_models`. Finding
  `OUTSIDE-use-chain-host-cancel-starts-the-next-model`; cells `oc-AC-stall-own` and `oc-AC-stall-own-proto`.
- `a6d504a262`: a prototype in `packages/opencode-plugin/src/shared/memory-capture.ts`, with one line of wiring in
  each plugin and three cases in `memory-capture-native.test.ts`: a drain behind a model that gave no answer runs its
  pass once more, 2.5 s later, where the list has a further model. Finding
  `OUTSIDE-use-chain-prototype-next-model-in-the-same-turn`; the cells named `-again`.

## What the cells showed, in one table

| Work | The first model refuses | The first model does not answer | A fourth model of the list |
|---|---|---|---|
| History fold | the next model in the same run: at once for a 403; for a 429 or 500 after 12 requests in 15 to 16 s (Pi) or 6 in 67 to 70 s (OpenCode) | not asked: three requests to the first model, 660 s | asked |
| Reading of messages for memory | the next model when the person types again or opens the harness; each new message starts at the first model | the same, 90 s behind the turn | never asked |
| Sorting of statements | the first model alone | the first model alone | never asked |
| `/eidnara-aug` | 403: the next model at once; 429 or 500: Pi after three requests, OpenCode never within its 30 s | not asked: the 30 s are the whole list's | asked |
