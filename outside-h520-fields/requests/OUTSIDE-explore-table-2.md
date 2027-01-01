OUTSIDE explore: the result table of seat h520 (O2.2), part 2 of 2: the tree's tests, what failed, the documents' sentences, the cases against the statement

## What I need

Nothing. This is an outside seat's result table for the lead. Part 1 is `OUTSIDE-explore-table`.

## What I have

### Table 4. The tree's own tests and checks on the branch

Debug profile, `--all-features`, `cargo nextest run --locked --no-fail-fast`, behind `cargo build --workspace --all-features --locked --example direct_host_fixture`; one run of each set on each commit. The first two commits close the image of the daemon and of every serving gateway; the third, `73240e48fd`, leaves the daemon as at the tip and a gateway its own choice (`EIDNARA_CLOSE_IMAGE=1`). A fourth, `fe9b400043`, adds one test of the control path (a narrowed connection is refused `host.shutdown` and `host.projects` and answered `host.status`); on it `-p host-runtime` gives `1402 tests run: 1402 passed, 23 skipped`. A fifth, `d38cbd8659`, adds one test over the fixture daemon in `crates/daemon/tests/portable_gateway/process.rs` (a gateway that narrows its key answers a `reach` `daemon_unreachable` where one with the daemon's own key answers `reached`): `1 test run: 1 passed`, and it fails with the narrowing taken out; the whole set behind it gives `477 tests run: 477 passed (2 slow), 0 skipped`.

| Set | `121ac44b3f` | `7785d6ea4e` | `73240e48fd` |
| --- | --- | --- | --- |
| `-p host-runtime` | `1401 tests run: 1401 passed, 23 skipped` | `1401 tests run: 1401 passed, 23 skipped` | `1401 tests run: 1401 passed, 23 skipped` |
| `-p portable-gateway` | `48 tests run: 48 passed, 0 skipped` | `48 tests run: 48 passed, 0 skipped` | `48 tests run: 48 passed, 0 skipped` |
| `-p daemon --test portable_gateway` | `476 tests run: 474 passed (12 slow), 2 failed` | `476 tests run: 474 passed (2 slow), 2 failed` | `476 tests run: 476 passed (2 slow), 0 skipped` |
| `-p daemon -E 'binary(~portable) & !binary(=portable_gateway)'` (17 files) | not run | `174 tests run: 157 passed (3 slow), 17 failed, 11 skipped` | `174 tests run: 174 passed (3 slow), 11 skipped` |
| The 19 failed tests with the image left open (one condition of the prototype turned) | not run | `36 tests run: 36 passed` | the image is open as built |
| The branch's own: `-p host-runtime --test scoped_key`; `--lib scope::` | 2 passed; 3 passed | 2 passed; 3 passed | within the first row |
| `cargo clippy --locked -p host-runtime -p portable-gateway --all-targets --all-features -- -D warnings` | clean | clean | clean |
| `cargo clippy --locked -p daemon --bin eidnara-host --all-features -- -D warnings` | clean | clean | clean |
| `cargo fmt --all -- --check`, `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh` | clean | clean | clean |

The two failures are the same on both commits: `process::a_started_gateway_holds_no_huge_page` and `process::a_hosts_huge_page_option_stands_in_any_case_of_its_name`, both `panicked at crates/daemon/tests/portable_gateway/process.rs:990:70: the process's memory: Os { code: 13, kind: PermissionDenied, message: "Permission denied" }`. The line reads the gateway's `/proc/<pid>/smaps_rollup`. With the prototype's one condition turned the other way, so that the image stays open, both pass (`2 tests run: 2 passed, 474 skipped`); with `EIDNARA_KEEP_IMAGE_OPEN=1` in the test's own environment both still fail, since the tests start the gateway with an empty environment. So the closed image, and nothing else of the prototype, costs these two tests their look. The 17 of the other files stand in `portable_gateway_descriptor_shortage` (3), `portable_gateway_start_read_fault` (4), `portable_gateway_full_volume_log` (4), `portable_gateway_power_cut` (3), `portable_gateway_thread_shortage` (2) and `portable_release_root` (1): they read a real daemon's `/proc/<pid>/fd` (`the daemon holds /proc/572249/fd/255: Err(PermissionDenied)`) or run its start under `strace -f -P <file>` (`no daemon runs, or no read of eidnara/context/kernel/kernel.sqlite failed`), and all 19 pass with the image left open. Of the 2,099 tests run on `7785d6ea4e`, the narrowed key and the overwrite fail none and the closed image fails 19; the whole of it is the finding `OUTSIDE-explore-closed-image`. With the hold on control requests taken out of `connection.rs` (`if false && refused`), both tests of `scoped_key` fail. Not run: the daemon's other 136 test files, the other crates, the TypeScript packages, `bun run check:repo`.

### Table 5. What I tried that failed, or was wrong, and what was not run

| What | What I saw | What I did |
| --- | --- | --- |
| A user namespace for the keep-out run | `unshare -Ur -m sh -c ...`: `unshare: unshare failed: No space left on device` | Landlock in its place (`keepout.rs`, 74 lines) |
| The census's first start | `eidnara-host: native_payload_invalid: its SHA-256 without the last newline is not the named digest: .../payload-manifest.json` | my mistake, the digest of the whole file; `head -c -1 <file> \| sha256sum`, and the run was made again whole |
| A narrowed publication used behind a restart of its daemon | `handshake: refused (invalid server auth proof)` | minted again; stated as a property in the table |
| My own reader of a caveat | my unit test: `left: Ok(Some(([112, 23, ...], Scope { caveats: 1 }))) right: Err(Malformed)` for the caveat `[]`: the derived reader took a list for an object | a caveat must begin with `{`; fixed ahead of the first commit |
| A key narrowed for memory, at `121ac44b3f` | `target management_surface/local_embeddings: opened` | the caveat's member `module`, commit `7785d6ea4e` |
| The bet's word on the handshake's cost | one caveat: 111 to 121 against 110 to 114 microseconds; eight: 123 to 127 | stated as not met for the handshake alone, met for the connect |
| `EIDNARA_KEEP_IMAGE_OPEN=1` as the A/B of the two failing tests | both still `FAIL` | the condition turned in the source for one run, then put back (`git status` clean) |

Not run, each for its reason: a core file (`RLIMIT_CORE` 1 in the seat's shell); a second user (one on the host); the ring's protocol through a descriptor opened by road 4 (I wrote nothing into another process's ring); a signal to the daemon from inside a domain; the closed image under the daemon's model children, the AWS helper and a harness with a plugin; macOS; stores that hold records, memory turned off, more than one client at a time.

### The documents' sentences that the runs bear on

No run of mine contradicts a sentence of the documents at the tip. Seven sentences are confirmed, stepped outside of, or left without the means they name, and an eighth is contradicted by the prototype's third piece:

1. `docs/portable-contract.md`, Deployment: "every process that runs as the daemon's user can read the daemon's key and with it reach every workspace and every existing project under that root". Confirmed (27 of 27), and the runs add four roads that no document names (the two images, the ring, an attach).
2. `docs/host-wire-protocol.md`, section 2: "every key reader is stop-capable". Confirmed: `host.shutdown: accepted` from a process that read the file.
3. `docs/portable-contract.md`, Roles: the gateway "holds the daemon's key". It needs it for three messages and keeps its text: `raw=0 text=2` at 2, 30, 60 and 90 seconds behind the Bind, through 60 Finds.
4. `docs/portable-contract.md`, Roles: "a `reach` or an `end` that names it takes effect whoever wrote it". Confirmed for `reach` at the tip (`reached`); under a narrowed key the daemon refuses it whoever wrote it.
5. README, "No boundary": "kept from other workspaces by the deployment alone". The documents name no such deployment for one user, and at the tip none exists; the keyless run is one.
6. README, the tool mode: "a configuration file that a repository ships is no trusted host, since it could bind another project's or another workspace's memory". Confirmed at the tip (5 of 5 Binds); inside a domain such a launch ends with status 3.
7. `docs/portable-contract.md`, Deployment: "A data root that a gateway and its daemon reach under two different paths is not supported." The view is one, and the gateway bound and served through it.
8. README, the pinned build's section: the daemon's "standard output, `/proc/<process>/fd/1`, is `.eidnara-coordination/eidnara.log` under its data root". True at the tip (`readlink /proc/56145/fd/1` gives that file); on the prototype with its closed image: `ls: cannot access '/proc/210245/fd/1': Permission denied`.

### Each case in which the statement O2.2 was not met

At the tip, `e6ab7712a2`:

1. The key is read from its file by any process of the user; with it 27 of 27 names open and the daemon stops.
2. The key stands 16 times as bytes and twice as text in the daemon's image, which the same user reads.
3. The key's text stands twice in a bound gateway's image, through the 90 seconds and 60 Finds that I watched.
4. A bound gateway's two ring descriptors open for reading and writing to the same user.
5. The same user attaches to the daemon and to a gateway.
6. Whoever sends Bind selects a project, a user and a workspace by naming them: 5 of 5. The statement's second half holds for a tool caller alone, and there by the host's forwarding.
7. A `reach` that names a workspace takes effect whoever wrote it.

In the prototype: case 1 stays for a reader outside a domain and is closed for one inside (`Permission denied`). Case 3 is closed by the overwrite on all three commits (`raw=0 text=0`). Cases 2, 4 and 5 are closed for every reader on `121ac44b3f` and `7785d6ea4e`, whose closed image fails 19 tests of the tree; on `73240e48fd` they are closed for a reader inside a domain, as they are at the tip, and for a gateway that sets `EIDNARA_CLOSE_IMAGE=1`, and open otherwise. Cases 6 and 7 are closed for a gateway whose key is narrowed (1 of 5; `daemon_unreachable`) and stay for one that holds the daemon's own. Not closed and not run: inside an admitted route, a project's operator methods reach every principal's records, by the wire's own words (section 7.2).

### Avenues that I leave, one line each

1. A second handle for tool callers: Bind answers a handle that admits Find, Read and a `write` of `memory` alone, so that a `reach`, an `end` or a `capture` under it is `denied` whoever wrote it (`crates/portable-gateway/src/serve.rs` and the contract); prompted by the contract's sentence "The gateway cannot tell who wrote a line" and by the `reached` cell.
2. A caveat that lists methods, for the operator methods of case "not closed" above (the daemon's request dispatch).
3. A caveat that lists project roots, so that a narrowed gateway can `reach`.
4. `SO_PEERCRED` at the setup socket's accept (`run_connection`, `crates/host-runtime/src/connection.rs`): a key that another user read proves nothing; not measurable on a host with one user.
5. The credential claim of section 7.2 is keyed by the host's own key (`ClaimKey::new(connection_key)`, `crates/host-runtime/src/model_execution/source_claim.rs`), so a narrowed plugin's claim would read `differs`: key it by the connection's key where a plugin is narrowed.
6. `eidnara-host grant` and a launch argument of the gateway that names its publication, in place of the view.
7. Landlock's scope for signals (Linux 6.12) in a keep-out launcher, so that a process in a domain cannot signal the daemon.
