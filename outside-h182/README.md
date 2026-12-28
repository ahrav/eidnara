# The evidence of the outside seat h182 (explore, system)

This directory is no part of the product and lands nowhere. It keeps what the seat measured with, on its own
branch `eid-outside/eid-1/outside-h182-system`, because a seat's host is ended with its files.

The bet: two people on one project and one data root, and what each is given of the other's, on the default
branch's tip (`b875ff971`) and on the head of `eid/eid-1/1858-plugins-name-principal` (`005b45514`), in Pi and in
OpenCode. The findings and the table stand in the campaign's requests (`OUTSIDE-explore-*.md`).

## What is here

- `h182-two-people.test.ts`: the driver. It runs inside `packages/e2e-tests` of a tree, on that tree's own
  end-to-end stack (real Pi and OpenCode, the tree's `direct_host_fixture`, the loopback Bedrock peer), and writes
  every surface's raw text to `records.jsonl`.
- `h182-rules.ts`: the twenty-one made-up rules and the scripted extractor.
- `patch-peer.ts`: adds one hook to the tree's test peer (`src/bedrock-peer/server.ts`), so that a test can see the
  raw request and answer with a tool call. The patched file is not committed.
- `h182-table.ts`, `h182-matrix.ts`, `h182-proto-check.ts`: the counts read off a run.
- `refuse-proxy.ts`, `env.sh`: the refusing proxy that stood in the environment of every process, and that
  environment. `run.sh`: one run.
- `ledgers/`: the table of surface by person for both builds, the chronological ledger of each run, the check of
  the prototype's list, and the proxy's log. The runs themselves (the peers' requests, megabytes each) stayed on
  the seat's host under `~/research/outside/runs/`.

## To repeat a run

In a checkout of the tree, with Bun 1.3.14, Node.js 24.24.0 first on `PATH`, OpenCode 1.19.6 and the tree built
(`bun install --frozen-lockfile`, `bun run --cwd packages/shm-native build:native`, `bun run build`,
`cargo build --release -p daemon --bin eidnara-host --locked`):

```bash
bun outside-h182/patch-peer.ts packages/e2e-tests/src/bedrock-peer/server.ts
cp outside-h182/h182-rules.ts outside-h182/h182-two-people.test.ts packages/e2e-tests/tests/
cd packages/e2e-tests
H182_BUILD=pb H182_HARNESS=opencode H182_OUT=/path/to/out H182_ROOT=/short/path/root \
  bun test tests/h182-two-people.test.ts --timeout 3000000
bun ../../outside-h182/h182-table.ts /path/to/out
```

`H182_BUILD` is `pb` where the tree's plugins read `principal` and `tip` where they do not; `H182_HARNESS` is `pi`
or `opencode`. A run takes about one minute in OpenCode and three in Pi on a 96-core x86_64 host.
