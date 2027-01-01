OUTSIDE use: the result table of seat h536 (the life of a host's reference under the five events of O4.5 and under memory off and on again), part 1 of 2

## What I need

Nothing. This is an outside seat's result table for the lead, filed ahead of the result note.

## What I have

Seat h536 (use, ergonomics), for the source's statement O4.5. Bet called at 11:05 UTC on 1 January 2027, 4 hours from 11:01 UTC.

**Build and rig.** Default branch at `309d646ecdf9702a415cdeee5d98edc3dca507e3`. `cargo build --release -p daemon --bin eidnara-host --locked` (sha256 of the program `1798a6a1d26bee4653b4f2982aae72793c5185bbf629d673a8cd9e3a5ec20557`), `bun run --cwd packages/shm-native build:native`, `bun run payload:release` (payload-manifest digest `90ef81f6fcbecfafa4f0bf15bb4fd79bda711545ee45e38532940da1f0e08531`). The eight locked inputs did not come by `bun run inputs:fetch`, as a person who follows the README takes them: they came from the release `eidnara-2026.12.29` on GitHub (`eidnara-host-linux-x64-gnu-0.1.0.tgz`, 377,311,794 bytes, `sha256sum -c --ignore-missing SHA256SUMS`: OK), each copied to `target/host-inputs/<sha256>` and checked against `release/production-inputs.lock.json`: 8 of 8 OK. Host x86_64 (`uname -m`), 96 cores, Bun 1.3.14, Node 24.24.0 first on the PATH of each build step. The daemon ran under a data root, a home and a configuration directory of the seat's own (`XDG_DATA_HOME`, `HOME`, `XDG_CONFIG_HOME` set for each process with `env -i`), started by the README's `start --payload-dir … --payload-manifest-digest …`. No model was asked by any program of this seat: 0 calls, 0 stops.

The host's side is a program of mine in TypeScript (`outside/h536/rig/` on the seat's branch) that writes JSON lines to `eidnara-host gateway`, keeps the client rules of `docs/portable-contract.md` (the cutoff at the deadline plus 250 ms, the drop of an answer that is not pending), and does in each cell what the rows of "The caller's action for each word" say. Each cell is one record of the host, `docs/plan-7` at revision 7 with the fields `["harbor plan","team north"]`, one workspace that no statement maps, principal `p-1`, source `host_references`. "Store" is what a new gateway's Find for `harbor` names at the cell's end. The three readings: **gap**, was the unknown or refused state told to the host; **once**, did each act of the host take effect once, so that the store is level with the host's records at the end; **absent**, did no Find behind the return name a deleted record's pair. Every line sent and answered, with the gateway's log, stands in `outside/h536/records/<cell>.jsonl`; the rows as the rig printed them in `records/table.jsonl`.

**The table, cells T, L and R.** One run a cell unless the row gives a count.

| Cell | Event, and what the host did | What it was told | gap | once | absent |
| --- | --- | --- | --- | --- | --- |
| T1 | a `refer` under deadline_ms 2; the record stands; the same `refer` again | `unavailable` (the hand-in had taken effect), `written` | yes | yes | n/a |
| T2 | the same; the record is deleted before the outcome is known; `refer` again, then `retire`, as the row `unavailable` orders them | `unavailable`, `written`, `written` | yes | yes | yes |
| T3 | a `retire` under deadline_ms 2; the access is granted again; `retire` again, then `refer` order 2 | `unavailable`, `written`, `written` | yes | yes | n/a |
| T4 | a `retire` under deadline_ms 1 of a deleted record; a Find between; `retire` again | `unavailable` (no effect); the Find names the pair, `complete`, `stale`; `written` | yes | yes | yes, behind the resend |
| sweep | a `refer` under deadline_ms 1 to 12, new keys | 1 ms: 20 of 20 `unavailable` and absent; 2 and 3 ms: 30 of 30 `unavailable` and standing; 4 ms: 26 of 30; 5 to 10 ms: 1 to 3 of 30; 12 ms: 0 of 30 | yes | n/a | n/a |
| L1 | a `refer` that stopped gateway A takes up behind the client's cutoff; same `refer` on gateway B, then the record is deleted and retired on B; A runs again | own `unavailable`, `written`, `written`; A's late answer `missing` | yes | yes | yes |
| L2 | a `retire` that stopped gateway A takes up behind the client's cutoff; the access is granted again; same `retire` on B, `refer` order 2 on B; A runs again | own `unavailable`, `written`, `written`; A's late answer `written` is dropped by the client rule | NO | NO, 10 of 10 runs: the reference is gone and the record stands | n/a |
| L2b | as L2, and the host closes A's input before it binds B | the same | NO | NO, 10 of 10 | n/a |
| L2c | as L2, and the host kills A's process before it binds B | the same; A answers nothing | yes | yes, 10 of 10 | n/a |
| L2d | as L2, and the host closes A's input and waits for A's exit (A runs again 300 ms later) | the same; A exits 0 | yes | yes, 10 of 10 | n/a |
| L2e | as L2, and the host hands the record in under revision 8 | the same; A's late answer `changed` with `docs/plan-7@8` | yes | yes, 10 of 10 | n/a |
| L2r | as L2, with the repository's own client (`Client::spawn`) as the host; its drop, or `close(200 ms)`, of A | the same; SIGCONT finds no process | yes | yes, 2 of 2 | n/a |
| L3 | as L2, but the line waits inside running gateway A behind a Find that waits 3 s on a stopped daemon | own `unavailable`, `written`, `written`; A's log `"outcome":"unavailable","form":"retire","duration_us":28,"wait_us":3002774` | yes | yes: A shed the line | n/a |
| L4 | a `retire` of deadline_ms 1000 under a stopped daemon, which runs again at the answer; `retire` again, `refer` order 2 | `unavailable` (the gateway's), `written`, `written` | yes | yes, 5 of 5 | n/a |
| R1 | the gateway is killed behind a `refer`'s line; same `refer` on a new gateway | own `unavailable` at the output's end (no effect), `written` | yes | yes | n/a |
| R2 | `eidnara-host stop`; the record is deleted; `retire`; a new Bind; `start`; a Find; `retire` | `unavailable` and the gateway exits 1; `daemon_unreachable`; the Find names the pair; `written` | yes | yes | NO at the gateway's answer |
| R3 | the daemon is killed 2 ms behind a `refer`'s line and started again; same `refer` | `unavailable`, gateway exit 1; store empty; `written` | yes | yes | n/a |
| R6 | the host restarts and its count of hand-ins falls back from 5 to 1 | `changed` with the host's own pair; the withdrawn word still finds the record; `missing` at orders 2 to 5, `written` at 6 | in part | yes, behind four tries | n/a |
| R7 | a hand-in at order 2^53-1, a `retire`, the record made anew | `written`, `written`, `missing`; at 2^53 `malformed_request` | yes | NO: no `refer` of the key can be written again | n/a |

Part 2 holds the cells V, M, A, D and B, the cases in which the statement was not met, and the sentences of the documents.
