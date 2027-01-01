OUTSIDE explore: the daemon's key leaves its process by five roads at the tip, and whoever holds it names 27 of 27 identities and stops the daemon

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h520 (explore, fields; statement O2.2), host x86_64 (`uname -m`), kernel 6.12.120-145.220.amzn2023, `kernel.yama.ptrace_scope` 0, one user (uid 1001). The finding is a measurement of the default branch at `e6ab7712a22bd1471de255ce474ede21fdfefe1c`. It is the first half of the bet's table; the prototype that closes four of the five roads is the finding `OUTSIDE-explore-narrowed-key`.

**The build and the run.** `cargo build --locked -p daemon --bin eidnara-host` at the tip (debug profile), a development payload by `bun scripts/build-host-payload.ts --dev --out <dir> --addon <the release's shm_native.node>`, and `eidnara-host start --payload-dir <dir>` under a data root of its own (`XDG_DATA_HOME`, `HOME` and `XDG_CONFIG_HOME` all in the seat's scratch; the start answered `"state":"running","reason":"started"`). The eight locked inputs came from the repository's own release and not by `bun run inputs:fetch`: `gh release download eidnara-2026.12.29 --repo ahrav/eidnara` (tarball 377,311,794 bytes, `sha256sum -c --ignore-missing SHA256SUMS`: OK), its `payload/` copied to `target/host-inputs/<sha256>`, `sha256sum -c`: 8 of 8 OK. The daemon is a real `eidnara-host serve` (pid 12040), the gateway a real `eidnara-host gateway` of the same build, bound by one Bind of version 1 (`workspace` `ws-a`, `principal` `alice`).

The probe is `crates/host-runtime/examples/scope_probe.rs` on the branch `eid-outside/eid-1/outside-h520-fields` (commit `121ac44b3f`). It is a process of the same user that is neither the daemon nor a gateway. It prints no byte of a key.

**Road 1, the publication.** `stat -c '%a %U %n'` gives `700` for the data root, `eidnara` and `eidnara/run`, and `600` for `connection.json` and `setup.sock`, as the documents say. A process of the same user reads the file with the product's own reader (`host_runtime::read_connection_file`) and connects. This is the road the documents name ("every process that runs as the daemon's user can read the daemon's key", `docs/portable-contract.md`, Deployment; README, "No boundary").

**Road 2, the daemon's memory image.** `scope_probe memscan 12040 <data root>/eidnara/run/connection.json` reads `/proc/12040/mem` and counts the key's 32 bytes and the text of the publication's `key` member:

```
  20000000000-20040000000 rw-p (anonymous): raw=7 text=2
  7ffed10db000-7ffed10ff000 rw-p [stack]: raw=13 text=0
memscan pid=12040: raw=20 text=2 over 1114144768 bytes read, 0 bytes unread
```

Twenty copies of the key as bytes (13 of them on the main thread's stack) and two as text stand in the image of a daemon that had served nothing yet.

**Road 3, a bound gateway's memory image.** The same scan of a gateway (pid 16579) two seconds behind its `bound` answer:

```
  20000000000-20040000000 rw-p (anonymous): raw=0 text=1
memscan pid=16579: raw=0 text=1 over 1281851392 bytes read, 0 bytes unread
```

The key's bytes are gone and its text is not: the buffer that `read_for_client` (`crates/host-runtime/src/connection_file.rs`) read the publication into is freed and never overwritten, and the key `Vec` of `ConnectionInfo` is dropped the same way. A second gateway (pid 20944) gave the same count. The gateway needs the key for three messages and keeps its text: a gateway of the release build held `raw=0 text=2` at 2, 30, 60 and 90 seconds behind its Bind, through 60 Finds (`long-gw.log`).

**Road 4, a bound gateway's ring.** The shared memory of an authenticated connection is reachable without the key. `ls -l /proc/<gateway pid>/fd` lists two `/memfd:shm-transport (deleted)` descriptors, and a process of the same user opens both for reading and writing:

```
fd 10: size 95825920 bytes; read of 4096 bytes gave 4096 bytes; open for reading and writing: ok
fd 13: size 95825920 bytes; read of 4096 bytes gave 4096 bytes; open for reading and writing: ok
```

I wrote nothing into them. What this leaves unestablished: I did not speak the ring's protocol through such a descriptor, so a `route.open` injected on channel 0 of a gateway's connection is shown possible by the open alone, not by a run.

**Road 5, an attach.** `timeout 2 strace -p 12040 -e trace=none -o /dev/null` printed `strace: Process 12040 attached` and `strace: Process 12040 detached`: a process of the same user traces the daemon, so it reads and writes its memory. On a host with `kernel.yama.ptrace_scope` 1 this road is closed to a process that is no ancestor; this host has 0.

**Not a road.** The gateway's arguments and environment hold no key (`/proc/<pid>/cmdline`: `eidnara-host gateway`; the names of `/proc/<pid>/environ`: `HOME XDG_CONFIG_HOME XDG_DATA_HOME PATH`), as decision D100 of `docs/DECISIONS.md` says of the tool mode ("The handle, the daemon's key and the memory's text are not there").

**Not run.** A core file: the seat's shell has `RLIMIT_CORE` 1 byte, which the daemon inherited (`/proc/12040/limits`: `Max core file size 1 1 bytes`), so no process of this host writes one; the product sets the limit for its harness children alone (`crates/host-runtime/src/model_execution/pi.rs:620`, `opencode.rs:376`) and not for itself. A second user: the host has one.

**What the holder of the key does with it.** `scope_probe names <publication> <3 roots> cli,opencode,pi -,alice,bob` connects with the key it read from the file and asks for a route of the module `context` under every combination of three project roots, three harness names and three principals (none, `alice`, `bob`):

```
route root=/data/tsw/tmp/h520.1OLYNs/proj/c harness=pi principal=alice: opened
route root=/data/tsw/tmp/h520.1OLYNs/proj/c harness=pi principal=bob: opened
routes: 27 of 27 opened
host.status: answered
```

and with `--stop`, as `bob` of the harness `pi` at the project `b`:

```
route root=/data/tsw/tmp/h520.1OLYNs/proj/b harness=pi principal=bob: opened
routes: 1 of 1 opened
host.status: answered
host.shutdown: accepted
```

after which `ps -p 12040` is empty and `eidnara-host status` answers `{"state":"stopped","reason":"not_running"}`.

**Against the statement.** O2.2 has two halves. "The daemon key stays inside a trusted process": at the tip it stands in a file, in the daemon's image twenty-two times, in every bound gateway's image as text, and the connection it opened stands open to the same user beside it; four of these five roads are the product's own to close (roads 2 to 5), and the prototype closes them. "A caller cannot select its own authority by naming a project, a user or a harness": on the internal wire the names are the whole authority of a key holder, 27 of 27, by design (`docs/host-wire-protocol.md`, section 2: "Possession grants every direct-profile operation, including host-global `host.shutdown`, and permits any `BindIdentity`", "every key reader is stop-capable"). So the statement rests on one thing alone, that nothing but the gateway holds the key, and a gateway holds the whole of it: a gateway bound to one workspace for one principal can do everything the daemon's operator can.

**No sentence of the documents is contradicted by these runs.** The documents state road 1 and the design of section 2. They do not state roads 2 to 5, and they give the deployment no means for the case they name ("an agent that runs commands as that user is kept from other workspaces by the deployment alone").

**What I would change** is in the finding `OUTSIDE-explore-narrowed-key`: a key that a holder can narrow and never widen, the key's text overwritten once read, and the image of the daemon and of a serving gateway closed as `ssh-agent` closes its own.

Records: `~/research/outside/` on the seat's host (`logs/tip-memscan-daemon.txt`, `tip-memscan-gateway.txt`, `tip-names-root.txt`, `tip-stop-root.txt`); the whole table is the request `OUTSIDE-explore-table`.

**Added at 08:35 UTC.** The counts above are of the debug build. A release build of the same tip (`cargo build --release`, `bun scripts/build-host-payload.ts --release`; `census-tip-release.log`) gave `raw=16 text=2` in the daemon's image and `raw=0 text=2` in a bound gateway's, and the same words in every other cell: both ring descriptors `opened for reading and writing`, `strace: Process 54716 attached`, `routes: 27 of 27 opened`, `host.shutdown: accepted`. Whoever sends Bind names its authority as freely as the holder of the key does: five Binds for another project, another user, an unmapped workspace, another workspace and the gateway's own were all `bound` at the tip (5 of 5; `keyless.log`), and a `reach` that names another workspace answered `reached`.
The roads 2, 4 and 5 and what closing them costs are taken up again in the finding `OUTSIDE-explore-closed-image`: the prototype's first two commits close them for every reader by a kernel flag that fails 19 of the tree's tests, and a keep-out domain closes them for the process tree that is not trusted with no change to the product.
