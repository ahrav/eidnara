# Seat h621 (outside, explore, fields): the seams between two named people of one workspace

This directory stands on the seat's own branch `eid-outside/eid-1/outside-h621-fields` alone. It holds the scripts
that print the rows of the seat's result table. No ticket lands it.

Each script starts a daemon of its own under a scratch directory, as the repository's tests start a debug build with
a development payload (`crates/daemon/tests/support/held_calls.rs`), drives `eidnara-host gateway` processes with
request lines, and stops the daemon. No script calls a model: the model of a leased work is the function
`extraction` in `lib.ts`, which quotes each part whole.

## How to start each

From the checkout's root, with Bun 1.3.14 and the Node of line 24 first on the path. One script:

```bash
cargo build --locked -p daemon --bin eidnara-host
scratch=$(mktemp -d "$TMPDIR/h621.XXXXXX")
PATH=/opt/node/line-24/bin:$PATH H621_SCRATCH="$scratch" bun outside/h621/seam_shift.ts
```

All of them, each under a scratch directory of its own and with its output beside it:

```bash
cargo build --locked -p daemon --bin eidnara-host
scratch=$(mktemp -d "$TMPDIR/h621.XXXXXX")
for script in outside/h621/seam_*.ts; do
  name=$(basename "$script" .ts); mkdir "$scratch/$name"
  PATH=/opt/node/line-24/bin:$PATH H621_SCRATCH="$scratch/$name" bun "$script" > "$scratch/$name.out" 2>&1
  echo "$name: exit $?"
done
```

`H621_HOST` names another `eidnara-host` than `target/debug/eidnara-host`. The scratch directory's path stays short,
since a data root has at most 84 bytes. A script refuses a scene that stands already: take a new scratch directory
for each run. A script prints one JSON value; a run that ended early prints its error in its place. `seam_house.ts`
waits out a lease's 180 seconds, and `seam_leave_day.ts` 40 seconds; each of the others ends within a minute, and
`seam_house_count.ts` within two. The three scripts whose names begin with `seam_session_upgrade` need `H621_TIP` and end
at once without it. The scripts whose names end in `_proto`, and `seam_drop_writes_nothing.ts`, call `eidnara-host workspace
drop-waiting`, the prototype of this branch: on a tree that names the act otherwise, change the word in their `op`
call.

The probes of a plugin's routes and the prototypes' tests stand in `crates/daemon/tests/portable_isolation/leaving.rs`,
`equal_names.rs` and `doors.rs`; they run on the fixture daemon, and with the variable on a real build's daemon:

```bash
PORTABLE_ISOLATION_DAEMON=build cargo test --locked -p daemon --all-features --test portable_isolation -- leaving:: equal_names:: doors:: --nocapture
```

## What each prints

| script | seam |
| --- | --- |
| `seam_queue.ts` | the shared corridor: the bound on waiting parts, by person |
| `seam_shift.ts` | the night shift: work leased to whoever asks, a lease answered by the other, an output that names the other's record |
| `seam_twice.ts` | the form filled twice: the same and a near sentence from both, and what a work is shown |
| `seam_write.ts` | the `write` road: one `write_id` from both, a `correct` and a `retire` of the other's record, the references |
| `seam_diff.ts` | the neighbour that should make no difference: one person's 22 answers alone and beside the other's acts |
| `seam_numbers.ts` | the page numbers: revisions, keys and listed ids alone and beside seven commits of the other's |
| `seam_bound.ts` | the scan bound of a Find beside 0 and 40 records that are kept for the other |
| `seam_log.ts` | a name in the log: the daemon's log and a gateway's log behind eight failed captures |
| `seam_lease.ts` | a correction of his in a lease of hers: his correction, his retirement and the operator's erase while she holds a lease |
| `seam_reassign.ts` | the one who stays is handed what was kept for the one who left: `workspace import --principal <old>=<new>` |
| `seam_leave_import.ts` | the day one leaves: the hand-over to a second data root that names the one who stays |
| `seam_import_twice.ts` | the hand-over read twice: a second import that names another person for the one who left |
| `seam_leave_erase.ts` | the day one leaves: the operator's erase under no name, the other's name and his |
| `seam_leave_day.ts` | the day one leaves, whole: what stands under his name behind each act |
| `seam_leave_day_proto.ts` | the same day with the prototype `workspace drop-waiting --principal` |
| `seam_lease_end.ts` | a lease that was given ahead of a revocation: its late result through a new binding of the same names |
| `seam_lease_end_proto.ts` | the same behind the prototype's drop |
| `seam_drop_writes_nothing.ts` | the prototype's drop where nothing waits: the rows of every table of the two stores before and behind it |
| `seam_house.ts` | the corridor and the desks are the whole house's: sixteen leases and 8,192 places over all workspaces |
| `seam_house_count.ts` | the count that a person of another workspace reads from her own answers |
| `seam_twin_names.ts` | identical names across organizations: one workspace id, principal and host session at two projects |
| `seam_twin_lockout.ts` | the same, with the first's hand-ins before and behind the second's, a `write` of each and the logs |
| `seam_twin_refs.ts` | identical names at two projects, on the references |
| `seam_twin_unlock.ts` | identical names at two projects under the session of the three names: which act of an operator at the first project lets the second hand in (`H621_HOST` names a build with that session; on this branch's build both hand in from the start) |
| `seam_statement_added.ts` | one host that binds its workspace with no statement and then with one, under the same names, and the reverse |
| `seam_project_moved.ts` | one host whose project's directory is renamed between two Binds of the same names |
| `seam_session_upgrade.ts` | across an update to this branch's session of a mapped workspace: a `write` sent again and a part that waits (`H621_TIP` names an `eidnara-host` of the default branch's tip) |
| `seam_session_upgrade_done.ts` | the same for a part that is done and handed in again |
| `seam_session_upgrade_drop.ts` | the part that waits under the earlier session behind that update, and the operator's `drop-waiting` of it (`H621_TIP` as above) |
| `seam_same_id.ts` | the form filled twice by one hand: one part id with two texts |
| `seam_connections.ts` | the house's doors: how many gateways one person binds, and what another person's Bind is answered then |
| `seam_doors.ts` | the house's doors: the operator's commands and the daemon's stop behind one person's sixteen idle gateways |

On the default branch at `efa303331b` the second project of `seam_twin_names.ts` is answered `unavailable`; on this
branch, whose gateway names its session by the project too, it is answered `accepted`.
