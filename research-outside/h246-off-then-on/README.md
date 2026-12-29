# Off for a day, then on again (outside seat h246, explore, fields)

A scripted host against the portable contract crate and its reference client alone, and what it measured on a debug
build of the default branch at `012d425fa` and on the commit ahead of this one, on an x86_64 host on 29 December
2026. Nothing here lands; the findings went to the lead as requests.

- `host/` is the host: a package of its own, outside the workspace. `Client` of `portable-contract` sends Bind,
  Find and Read; `reach` and `end`, which that client does not send, go out as lines of the crate's request types.
  Behind the return it also asks the gateway's tool mode, `gateway --tools`, as a harness with tool access alone
  would (`host/src/tools.rs`).
  It uses no file of the daemon's own client. The memory is written and changed through the product's own commands:
  `eidnara-host gateway --seed`, `workspace erase-record` and `workspace delete-memory`.
- `evidence/before.md` and `evidence/before/` hold the run on `012d425fa`, `evidence/behind.md` and
  `evidence/behind/` the run on the prototype with the commit that holds this sentence: one section and one JSON
  report for each of the eleven ways of turning off. `evidence/first-prototype/` holds the one way,
  `daemon-restored-in-place`, on the prototype as it first stood (`3bf938b46`), which kept the store's word there.

The world of a run: forty records of the host's own store, of which thirty are permitted and go to Find as
`host_records` candidates, and twenty memories in three workspaces. The day holds four finds, a Read of each memory
of the first, and a kept selection of thirteen memories and fifteen host records. While the integration is off, five
host records are deleted and five corrected, one memory is erased, one retired, one workspace's memory deleted, five
memories corrected, one alias taken back, and three writes are sent again. Each way runs under a data root, a
configuration directory and a daemon of its own, which the run starts and stops.

```bash
cargo build --locked -p daemon --bin eidnara-host
CARGO_TARGET_DIR="$scratch/host-target" cargo build --offline \
  --manifest-path research-outside/h246-off-then-on/host/Cargo.toml
mkdir -m 700 "$scratch/run"
"$scratch/host-target/debug/offon-host" "$PWD/target/debug/eidnara-host" "$scratch/run" > "$scratch/run.md"
```

`$scratch` is a directory of the caller's own whose path keeps each data root at 84 bytes or fewer; a way's name
behind the two arguments runs that way alone. A run of the first ten ways took about 2 minutes 40 seconds.

What a run does not establish: the cells are counts of answers on a store of twenty memories with no load beside
it, each way once per run. The cells of the gateway's road were equal in seven runs before and in five behind for
the first ten ways, the tool mode's road in two runs on each build, and the eleventh way in two runs on each build.
The pinned build of release 1 and the plugins were not driven, and no clock was moved: the day of a run lasts seconds.
