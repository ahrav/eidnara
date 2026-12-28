# Outside seat h181 (explore, fields): a memory moved through the portable contract

A prototype branch of an outside seat of the campaign eid-1. Nothing here is for landing.

- `tools/walk.ts`, `tools/gw.ts`: the walk of one binding's memory through Find and Read alone.
- `tools/move.ts`: the prototype: walk a first data root, write what was read into a second one through the
  `write` of seat h175's prototype (the three commits below this one).
- `tools/dump.ts`, `tools/compare.ts`, `tools/moved.ts`, `tools/readout.ts`, `tools/reread.ts`: the store's own
  fields beside the answers, for the seat's tables.
- `tools/fillgen.ts`, `scale/run-scale.sh`, `scale/run-scale-list.sh`, `tools/listbusy.ts`: the runs at 60, 600 and 6,000 records.
- `crates/portable-gateway/src/list.rs`: the prototype of a `list` operation, which the tools use where `walk.list` is set.
- `lab/`, `steps/`: the fill through Pi and OpenCode sessions with the e2e package's scripted peers.
- `proxy/h181-proxy.ts`, `env.sh`: the proxy that stood in the way of every call that leaves the host.
- `packages/e2e-tests/src/bedrock-peer/answers.ts`: the scripted extractor can name a memory that a typed
  correction replaces, and a lifetime. The seat's fill alone uses it.

The paths inside the files are those of the seat's host. The findings are requests to the campaign's lead.
