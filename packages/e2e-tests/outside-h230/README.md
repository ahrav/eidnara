# outside-h230: one miss of memory, traced by hand

Research harness of the outside seat h230 (explore, system) of the campaign eid-1, 29 December 2026, cut from the
default branch at `491158677`. It stands on the seat's own branch `eid-outside/eid-1/outside-h230-system` and lands in
no ticket's tree. Nothing under `src/`, `tests/` or `scripts/` of this package reads it, and the package's `typecheck`,
`lint` and `test` do not see it.

What it does. It lays a project with forty stored rules in a real Pi or OpenCode session of the tree's end-to-end
harness (`src/bedrock-peer`, the release `direct_host_fixture`), builds nine misses on purpose, one a cause, asks the
question behind each, and then stays up so that each wrong answer can be followed back by hand through the records
the product leaves.

- `drive.ts`: one process with the scripted model, the daemon and one harness. It serves commands from a control
  directory: `open`, `say`, `many`, `cmd` (a slash command), `settle`, `waitfold`, `status`, `route` (a route of the
  daemon, by hand), `script` (what the model drops, ignores or leaves out of a summary, and `summaryChars`, the
  most characters a summary keeps of a message), `hostlog`, `captures`,
  `facts`, `close`, `stop`. The request behind each `say` goes to `<control>/requests/`.
- `start.sh <pi|opencode> <control>`: starts it in the background. `H230_SCRATCH` names a directory of your own under
  `$TMPDIR`; `H230_FIXTURE` a built `direct_host_fixture` (default: this checkout's release example); `H230_CONFIG`
  the plugin's user settings and `H230_DAEMON_CONFIG` the daemon's, as JSON.
- `send.sh <control> <label> '<json>'`: one command and its answer.
- `lay.ts <control>`: the forty rules and the nine misses, and `<control>/lay.json` with each answer.
- `evalrecord.ts <control> <out> [--retrieval-by-hand]`: the eight misses of the table as a record of the comparison
  of memory means, for `eval_runner compare-score`. It reads `rows.json` and `sessions.json` of the control
  directory: the stored rows by asking session (`route` with `kernel.read`) and the sessions' ids (`facts`).
- `results/raw.tar.xz`: the commands and answers of the seat's runs (`run2-*`: the tip; `run6-*`: both commits of the
  prototype; `run7-oc` and `trial-oc`: OpenCode with capture off at its start; `run8-pi`: a session's own rule behind
  a fold with short summaries, and capture turned off and on in the user's own file), the daemon's and the plugins' logs,
  the nine requests behind the questions, the records and scores of the comparison, and the times of the traces.
  The made-up token of the redaction miss is taken out of the typed message there.

To run it again, from `packages/e2e-tests`, with Bun 1.3.14, Node 24 first on the PATH, the pinned OpenCode on the
PATH, the `shm-native` addon built and the plugins built (`bun run build` at the root):

    cargo build --release --locked -p daemon --example direct_host_fixture --features direct-host-fixture
    export H230_SCRATCH="$(mktemp -d "$TMPDIR/h230-XXXXXX")"
    export H230_CONFIG='{"memory":{"injection_budget_tokens":1000}}' H230_DAEMON_CONFIG="$H230_CONFIG"
    outside-h230/start.sh pi "$H230_SCRATCH/run-pi"            # wait for run-pi/ready.json
    bun outside-h230/lay.ts "$H230_SCRATCH/run-pi"             # about 30 seconds
    outside-h230/send.sh "$H230_SCRATCH/run-pi" t '{"op":"cmd","s":"ask","text":"/eidnara-memory-mark list bramel"}'
    outside-h230/send.sh "$H230_SCRATCH/run-pi" stop '{"op":"stop"}'

The table, the findings and the prototype's before and after stand in the seat's requests to the lead
(`OUTSIDE-explore-*`). The two commits of product code on this branch are the prototype: lines of the daemon's and the
Pi plugin's log that say why a typed message left no rule for the block, and which rows a session's block left out.
