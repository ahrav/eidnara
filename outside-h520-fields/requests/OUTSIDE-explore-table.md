OUTSIDE explore: the result table of seat h520 (O2.2: where the daemon's key stands, and a key that can be narrowed), part 1 of 2

## What I need

Nothing. This is an outside seat's result table for the lead. Part 2 is `OUTSIDE-explore-table-2`.

## What I have

Seat h520 (explore, fields; the source's statement O2.2), 07:06 to 11:06 UTC on 1 January 2027. Every figure below comes from a run on this host: x86_64 (`uname -m`), 96 cores, kernel 6.12.120-145.220.amzn2023, one user (uid 1001), `kernel.yama.ptrace_scope` 0, `RLIMIT_CORE` 1 byte in the seat's shell, Landlock in the kernel's list of security modules, no nested user namespace (`unshare -Ur -m true`: `unshare failed: No space left on device`).

**Builds.** Tip: the default branch at `e6ab7712a22bd1471de255ce474ede21fdfefe1c`. Prototype: `121ac44b3f` on the branch `eid-outside/eid-1/outside-h520-fields`, cut from that tip, and `7785d6ea4e` on it (a caveat can pin the module), on which `census.sh` and `keyless.sh` were run again at 08:24 UTC with the same words in every cell. The branch's last commit, `73240e48fd`, takes the closed image out of the daemon and leaves it to a gateway's own choice (part 2, table 4); every cell of a closed image below is of the two commits before it. Each as a debug build (first hour) and as a release build (`cargo build --release --locked -p daemon --bin eidnara-host`, then `bun scripts/build-host-payload.ts --release --out <dir> --addon <the release's shm_native.node>`), in the one build tree of the checkout. Each daemon is a real `eidnara-host serve`, started by `eidnara-host start --payload-dir <dir> --payload-manifest-digest <digest>` under a data root, a home and a configuration directory of its own in the seat's scratch, and ended by the script that started it. Bun 1.3.14, Node v24.24.0 of `/opt/node/line-24/bin`. No Python.

**The inputs came by the release's road, not by `bun run inputs:fetch`:** `gh release download eidnara-2026.12.29 --repo ahrav/eidnara` with the two patterns (tarball 377,311,794 bytes), `sha256sum -c --ignore-missing SHA256SUMS`: `eidnara-host-linux-x64-gnu-0.1.0.tgz: OK`; its `payload/` copied to `target/host-inputs/<sha256>` by the lock's sums; `sha256sum -c`: 8 of 8 `OK`. A person who follows the README takes them by `inputs:fetch`. The payload's addon is the release's own `shm_native.node`, which no run of mine loaded.

**The probe** is `crates/host-runtime/examples/scope_probe.rs` (341 lines) on the branch: `names` (routes under every name of a list), `mint` (a narrowed publication, offline), `memscan` (copies of a publication's key in a process's image, as 32 bytes and as the text of the `key` member), `connects` (times of the handshake and of a connect). It prints no byte of a key. The scripts are `census.sh`, `keyless.sh`, `keepout.rs` and `run-tests.sh`; they and the logs stand on the branch under `outside-h520-fields/` and under `~/research/outside/` on the seat's host.

### Table 1. Where the key stands: road by reader (release builds; one run a cell)

Reader outside a domain: a process of the daemon's user that is neither the daemon nor a gateway. Reader inside a domain: the same, started by `keepout` (Landlock; the rights to read and to write a file kept for the system directories, a view and the build alone).

| Road | Tip, reader outside a domain | Prototype, reader outside a domain | Reader inside a domain |
| --- | --- | --- | --- |
| 1. The publication `eidnara/run/connection.json` (`600` in three `700` directories) | read; `routes: 27 of 27 opened` with it | read; `routes: 27 of 27 opened` | `cat: ... Permission denied`; `connect: refused (discovery_failed)` |
| 2. The daemon's image, `/proc/<pid>/mem` | `raw=16 text=2 over 1113763840 bytes read` (debug build: `raw=20 text=2`) | `maps refused (Permission denied (os error 13))` | tip's daemon: `maps refused`; prototype's: `maps refused` |
| 3. A bound gateway's image | `raw=0 text=2 over 1281769472 bytes read` (debug: `raw=0 text=1`) | image left open for the count: `raw=0 text=0`; as built: `maps refused` | tip's gateway: `maps refused (Permission denied (os error 13))` |
| 4. A bound gateway's ring, `/proc/<pid>/fd/{10,13}` (`/memfd:shm-transport`) | both `95825920 bytes, opened for reading and writing` | `ls: cannot open directory '/proc/55472/fd': Permission denied` | tip's gateway: `ls: cannot read symbolic link '/proc/657609/fd/0': Permission denied` |
| 5. An attach, `strace -p` | daemon: `Process 54716 attached`; gateway: `Process 54766 attached` | `ptrace(PTRACE_SEIZE, 55346): Operation not permitted`; gateway the same | tip's daemon: `ptrace(PTRACE_SEIZE, 56145): Operation not permitted`; tip's gateway: `ptrace(PTRACE_SEIZE, 657609): Operation not permitted` |
| The daemon's `/proc/<pid>/environ` | readable (no key in it) | `Permission denied` | not run |
| A gateway's arguments and environment | `eidnara-host gateway`; names `HOME XDG_CONFIG_HOME XDG_DATA_HOME PATH`; no key | the same | the same |
| A core file | not run: `Max core file size 1 1 bytes`, inherited from the seat's shell | not run | not run |
| Another user | not run: the host has one user | not run | not run |

Counts: at the tip the key, or the connection that it opened, stood open to the reader by 5 of the 5 roads that were run; in the prototype by 1 of 5 (the publication) for a reader outside a domain, and by 0 of 5 for a reader inside one, against the tip's unchanged daemon and gateway as against the prototype's: a domain closes the roads 2 to 5 by itself.

### Table 2. Who selects authority by naming (release builds; one run a cell)

| What was sent | With the daemon's own key, tip | With the daemon's own key, prototype | With a key narrowed to one project, `cli`, `alice` (prototype) |
| --- | --- | --- | --- |
| `route.open` under 27 names (3 project roots x `cli`,`opencode`,`pi` x no principal,`alice`,`bob`) | `routes: 27 of 27 opened` | `routes: 27 of 27 opened` | `routes: 1 of 27 opened`; 26 times `refused (host.scope_denied)`. At the tip: `connect: refused (authentication_failed)` |
| `host.shutdown` | `host.shutdown: accepted`; `ps` empty; status `{"state":"stopped","reason":"not_running"}` | `accepted`; `pid 55346 gone` | `host.shutdown: refused (host.scope_denied)`; status `{"state":"running","reason":"healthy"}` |
| `host.status` | `answered` | `answered` | `answered` |
| The narrowed publication with its caveat's root rewritten to another project | (no such key) | (no such key) | `connect: refused (authentication_failed)` |
| A gateway's Bind for `ws-a`, `alice`, then a Find | `bound`; `memory` `complete` | `bound`; `complete` | `EIDNARA_GATEWAY_SCOPE=bind`: `bound`; `complete` |
| The same gateway, then `reach` naming the workspace `ws-b` | `{"request_id":"h1","outcome":"reached"}`; `team` `complete` | `reached` | `{"request_id":"h1","refusal":"daemon_unreachable"}`, log `"cause":"route_not_opened"`; `team` `denied`, `memory` `complete` |
| Five Binds: another project, another user, `ws-a` unmapped, another workspace, its own | 5 of 5 `bound` | 5 of 5 `bound` | in a domain, on a view's narrowed publication: 1 of 5 `bound`, 4 times `daemon_unreachable` (`route_not_opened`) |
| Three launches of the tool mode, `gateway --tools '<bind>'`: its own, another project, another user | not run | not run | in a domain: status 0 with `"outcome":"bound"`; status 3; status 3 |
| `eidnara-host workspace show --workspace ws-z` | not run | not run | in a domain: `show refused with daemon_unreachable; nothing was written` |
| One memory with the word `zanzibar` in the project `a` and one in `b`, then Find `zanzibar`, Read, a `write` of the form `put`, Find (`records.log`) | not run | each gateway finds the one of its own project: 1 result | in a domain, narrowed to `a`: 1 result (`a`'s), `"outcome":"content"` with `a`'s summary, `"outcome":"written"`, then 2 results; a Bind for `b`: `daemon_unreachable` |
| The three targets of the wire's section 7.2 under one name (`scope_probe targets`) | `targets: 2 of 3 opened` (`model_execution`: `refused (host.invalid_identity)`, the component's own refusal of the probe's identity) | `2 of 3 opened` | no module in the caveat (`121ac44b3f`): `2 of 3 opened`, `local_embeddings` among them; `"module":"context"` (`7785d6ea4e`): `1 of 3 opened`, twice `refused (host.scope_denied)` |

Mixed builds: the tip's gateway on the prototype's daemon: `bound`, `complete`. The prototype's gateway on the tip's daemon: `bound`, `complete`. The prototype's gateway with `EIDNARA_GATEWAY_SCOPE=bind` on the tip's daemon: `{"refusal":"daemon_unreachable"}`, log `"cause":"authentication_failed"`. A narrowed publication minted before a restart of its daemon: `handshake: refused (invalid server auth proof)`.

### Table 3. The cost (release build of the prototype; 200 handshakes and 200 connects an arm and a round; microseconds)

| Arm | Handshake medians, rounds 1 to 3 | p10 and p90, round 1 | Connect medians, rounds 1 to 3 | p10 and p90, round 1 |
| --- | --- | --- | --- | --- |
| The daemon's own key | 113, 114, 110 | 103, 124 | 1073, 1091, 1072 | 998, 1153 |
| A key with one caveat | 121, 117, 111 | 111, 136 | 1058, 1066, 1059 | 987, 1130 |
| A key with eight caveats | 127, 123, 123 | 115, 141 | 1104, 1085, 1064 | 1013, 1180 |

The same arm against itself: 4 microseconds between rounds in the handshake, 19 in the connect. Debug builds, 150 each, two rounds: tip with its own key 304 and 306 (handshake), 2286 and 2242 (connect); prototype with its own key 306 and 307, 2212 and 2236; one caveat 354 and 357, 2362 and 2125; eight caveats 396 and 371, 2244 and 2295. What this leaves unestablished: one daemon, one host, an idle machine, no other client connected; nothing was measured of a request behind the connect, which the prototype does not touch.
