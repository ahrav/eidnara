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
- The prototype (second commit): `MemoryStore::shows_a_message_of`, `Handler::pass_joins_session` and the guard at
  the dispatch of four management calls. `EIDNARA_H188_PASS_RULE=off` in the daemon's environment leaves the rule
  out, so one build gives the row before and the row after.
- `refuse-proxy.ts`, `env.sh`: the refusing proxy that stood in the environment of every process, and that
  environment (`$S` is the seat's scratch directory).
- `runs/`: the rows of the tip on the fixture daemon and on a real build's daemon (68 rows each), the rows of the
  prototype's build with the rule off and on (112 rows each: the 68 cells, 42 rows of the reach probe and 2 of the to-do probe), the unit
  probe's lines with the rule off and on, the registry set's summary at the tip, the unit tests run with the rule,
  and the proxy's log.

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
