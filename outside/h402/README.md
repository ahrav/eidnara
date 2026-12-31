# Outside seat h402 (explore, system): the records

For the source's statement O3.3, its second and third parts: a memory or note write that the model makes in the first
answer to a listed tool's result. The seat's findings are the requests under `requests/`; the result note is
`requests/OUTSIDE-explore-result.md`, and its tables are `OUTSIDE-explore-result-table.md` and `-table-2.md`.

What stands on the branch beside these records:

- `crates/daemon/src/outside_h402_tests.rs`: every history of three requests, held against a reference of the documents,
  and the words of the two writes under the data root. Its first form (`fd9befce0d`) fails on the default branch.
- The prototype (`90e8043ec1`): `request_shown` on `kernel.commit` and on the note's facade call, `shown_end` in the
  session's state, `packages/opencode-plugin/src/shared/request-shown.ts` and its three call sites.
- `packages/e2e-tests/tests/transient-write-pi.test.ts` and `transient-write-opencode.test.ts`: the cases in a real Pi
  session and a real OpenCode.

What stands here:

- `reference.ts`: the reference of the enumeration a second time, without a daemon. `bun reference.ts 3` prints the
  counts of `runs/reference-3.txt`.
- `time-names.ts`: the time of the plugin's one new read; `runs/time-names.txt`.
- `probes/`: the end-to-end files as they ran on the default branch at `97144c3e11`, without the lines that read the
  prototype's record. Copy one into `packages/e2e-tests/tests/` on that commit and run it with `bun test`.
- `runs/`: the records that the requests name. The `.nextest.txt` files are the whole logs without the daemon's own
  lines; the whole logs stand on the seat's host under `~/research/outside/runs/`.

To run the seat's tests: `cargo nextest run --profile ci -p daemon --lib --locked outside_h402`, and in
`packages/e2e-tests`, after `bun run build`, `bun run --cwd packages/shm-native build:native` and the fixture daemon,
`bun test tests/transient-write-pi.test.ts tests/transient-write-opencode.test.ts`.
