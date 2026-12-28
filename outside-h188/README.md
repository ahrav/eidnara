# The evidence of the outside seat h188 (explore, fields)

This directory is no part of the product and lands nowhere. It keeps what the seat measured with, on its own branch
`eid-outside/eid-1/outside-h188-fields`, because a seat's host is ended with its files. The findings and the table
stand in the campaign's requests (`OUTSIDE-explore-*.md`).

The bet: the owner's isolation test set at the default branch's tip (`33c196b29`), each case through each road that
stands (a gateway bound under version 1, under version 2, the gateway's tool mode, a plugin's route with the harness
`pi` and `opencode`), and the identical pair three ways (the data root, the principal or the daemon differs).

## What is here

- `../crates/daemon/tests/outside_h188_roads.rs`: the probes. One test a case, on the site of `portable_isolation`
  (which gains the accessor `data_root`). Each probe prints one row, `H188`, the case, the probe, the road, the cell
  and its detail, with a tab between, and appends it to the file that `H188_OUT` names. A probe asserts nothing of
  the answer it records. `h188_what_a_second_projects_route_reaches` prints, call by call, which rows of a first
  project's session a second project's route under the same session id changes.
- `../crates/daemon/src/lib.rs`, the test `h188_a_pass_of_another_conversation_at_a_second_root`: the same question
  in the daemon's unit harness, where a session holds history segments.
- The prototype (second commit and after), two steps behind switches in the daemon's environment, so that one build
  gives every row. `EIDNARA_H188_PASS_RULE`: `off` leaves the rule out (the tip's answers), unset is the rule
  (`MemoryStore::shows_a_message_of`, `HandlerCore::pass_joins_session`, and the guard at the dispatch of four
  management calls), `strict` refuses a pass at a new root also where the store holds no message of the session to
  tell by. `EIDNARA_H188_SESSION_NAMES=root`: a route that opens under a session id whose lineage stands on another
  root alone is bound under a name of its own root (`HandlerCore::named_for_its_root`), so the second project has a
  session of its own.
- `refuse-proxy.ts`, `env.sh`: the refusing proxy that stood in the environment of every process, and that
  environment (`$S` is the seat's scratch directory).
- `h188-second-root.test.ts`: the end-to-end driver, five tests on the tree's own stack (a route, two Pi sessions,
  two sessions of OpenCode's transform adapter).
- `runs/`: the rows of the tip on the fixture daemon and on a real build's daemon (68 rows each); the rows of the
  prototype's build with the rule off, on and strict and with the session names (118 rows each: the 68 cells, 42
  rows of the reach probe, 2 of the to-do probe, 2 under the plugins' own serializer profiles, 4 of whose route is
  handed a typed rule); the unit probe's lines with the rule off and on; the registry set's summary at the tip;
  the library suites of `daemon` and `memory-store` with the rule, the strict rule and the session names; the
  lines of the end-to-end driver in the four modes (`e2e-second-root-lines.txt`); three of the tree's own Pi
  end-to-end files run with the rule and with the session names; and the proxy's log.

## To repeat a run

```bash
cargo nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final
H188_OUT=rows.tsv cargo nextest run --profile ci -p daemon --all-features --locked \
  --test outside_h188_roads -E 'test(/^h188_/)' --success-output final
cargo nextest run --profile ci -p daemon --all-features --locked --lib \
  -E 'test(/h188_a_pass_of_another_conversation_at_a_second_root/)' --success-output final
```

`PORTABLE_ISOLATION_DAEMON=build` runs the first two on a real build's daemon; `EIDNARA_H188_PASS_RULE=off` gives
the tip's answers on the prototype's build. The temporary directory has to meet what `portable_isolation.rs` says
of it. A run of the nine case tests takes 3 to 40 seconds on a 96-core x86_64 host, by the host's load.

The end-to-end driver `h188-second-root.test.ts` runs on the tree's own stack (`packages/e2e-tests`), with the
plugins built (`bun run --cwd packages/shm-native build:native`, `build:js`, the two plugins' `build`) and Node.js
24 first on `PATH`:

```bash
cd packages/e2e-tests && cp ../../outside-h188/h188-second-root.test.ts tests/
EIDNARA_H188_PASS_RULE=off H188_E2E_OUT=/path/e2e.txt bun test tests/h188-second-root.test.ts --timeout 900000
rm tests/h188-second-root.test.ts
```
