# Seat h621 (outside, explore, fields): the seams between two named people of one workspace

This directory stands on the seat's own branch `eid-outside/eid-1/outside-h621-fields` alone. It holds the scripts
that print the rows of the seat's result table. No ticket lands it.

Each script starts a daemon of its own under a scratch directory, as the repository's tests start a debug build with
a development payload (`crates/daemon/tests/support/held_calls.rs`), drives `eidnara-host gateway` processes with
request lines, and stops the daemon. No script calls a model: the model of a leased work is the function
`extraction` in `lib.ts`, which quotes each part whole.

```bash
cargo build --locked -p daemon --bin eidnara-host
scratch=$(mktemp -d "$TMPDIR/h621.XXXXXX")
PATH=/opt/node/line-24/bin:$PATH H621_SCRATCH="$scratch" bun outside/h621/seam_shift.ts
```

`H621_HOST` names another `eidnara-host`; the scratch directory's path stays short, since a data root has at most 84
bytes. A script refuses a scene that stands already: take a new scratch directory for each run.

| script | seam |
| --- | --- |
| `seam_queue.ts` | the shared corridor: the bound on waiting parts, by person |
| `seam_shift.ts` | the night shift: work leased to whoever asks, a lease answered by the other, an output that names the other's record |
| `seam_twice.ts` | the form filled twice: the same and a near sentence from both, and what a work is shown |
| `seam_write.ts` | the `write` road: one `write_id` from both, a `correct` and a `retire` of the other's record, the references |
| `seam_diff.ts` | the neighbour that should make no difference: one person's 22 answers alone and beside the other's acts |
| `seam_log.ts` | a name in the log: the daemon's log and a gateway's log behind eight failed captures |
| `seam_leave_import.ts` | the day one leaves: the hand-over to a second data root that names the one who stays |
| `seam_leave_erase.ts` | the day one leaves: the operator's erase under no name, the other's name and his |
| `seam_leave_day.ts` | the day one leaves, whole: what stands under his name behind each act |
| `seam_leave_day_proto.ts` | the same day with the prototype `workspace drop-waiting --principal` |
| `seam_lease.ts` | a correction of his in a lease of hers: his correction, his retirement and the operator's erase while she holds a lease |
| `seam_reassign.ts` | the one who stays is handed what was kept for the one who left: `workspace import --principal <old>=<new>` |
| `seam_lease_end.ts` | a lease that was given ahead of a revocation: its late result through a new binding of the same names |
| `seam_lease_end_proto.ts` | the same behind the prototype's drop |
| `seam_house.ts` | the corridor and the desks are the whole house's: sixteen leases and 8,192 places over all workspaces |
| `seam_house_count.ts` | the count that a person of another workspace reads from her own answers |
| `seam_numbers.ts` | the page numbers: revisions, keys and listed ids alone and beside seven commits of the other's |
| `seam_bound.ts` | the scan bound of a Find beside 0 and 40 records that are kept for the other |

The probes of a plugin's routes and the prototype's test stand in
`crates/daemon/tests/portable_isolation/leaving.rs`:
`cargo test --locked -p daemon --all-features --test portable_isolation leaving:: -- --nocapture`.
