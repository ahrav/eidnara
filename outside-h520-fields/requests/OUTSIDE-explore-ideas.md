OUTSIDE explore: what seat h520 leaves undone, as ideas for the lead

## What I need

Nothing. This is an outside seat's list of what remains, filed at four fifths of its budget (the clock's note of 09:23 UTC). If no answer comes, nothing of it is done by this seat: it ends at its budget.

## What I have

The bet is filed whole: the findings `OUTSIDE-explore-key-roads`, `-narrowed-key`, `-keyless-gateway` and `-closed-image`, the table `OUTSIDE-explore-table` and `-table-2`, and the note `OUTSIDE-explore-result`. The branch is `eid-outside/eid-1/outside-h520-fields` (the prototype's commits `121ac44b3f`, `7785d6ea4e`, `73240e48fd`, `fe9b400043`, `d38cbd8659`; the records under `outside-h520-fields/`; no pull request). What remains, one line each, with the region and the number that prompted it:

1. Not run on the branch: the daemon's 136 test files whose name does not begin `portable`, the other crates beside `host-runtime` and `portable-gateway`, the TypeScript packages and `bun run check:repo`. Behind the last test commit the whole `portable_gateway` set was run once more (`477 tests run: 477 passed`); the 17 other `portable` files were last run on `73240e48fd` (`174 passed`). Region: the checks of `.github/workflows/ci.yml`. Prompt: the closed image failed 19 tests that a first look at three sets did not show.
2. A command that mints a narrowed publication (`eidnara-host grant --directory <dir> --principal <name> --to <file>`) and a launch argument of the gateway that names its publication. Region: `crates/daemon/src/bin/eidnara-host.rs`, `crates/portable-gateway/src/route.rs` (`own_publication`). Prompt: the keyless run needed a second directory tree with a hard link of the socket, which the contract calls "not supported"; 1 of 5 Binds bound there against 5 of 5.
3. The narrowed key in the TypeScript clients and in `docs/host-wire-protocol.md` (a draft stands in the records, `wire-draft.md`). Region: `packages/opencode-plugin/src/shared/host-client`, `packages/shm-native`. Prompt: the wire's one-contract rule; the two plugins hold the whole key inside the harness's process today.
4. A caveat that lists methods. Region: the daemon's request dispatch (`crates/daemon/src/kernel_routes/mod.rs`, `checked_binding`). Prompt: `erase_project`, `kernel.project.show` and `kernel.project.export` reach every principal's records on a route (wire, section 7.2), so a caveat on `principal` does not hold them; not run.
5. A caveat that lists project roots, so that a narrowed gateway can `reach`. Prompt: `{"request_id":"h1","refusal":"daemon_unreachable"}` for every `reach` under `EIDNARA_GATEWAY_SCOPE=bind`.
6. A second handle for tool callers: Bind answers a handle that admits Find, Read and a `write` of `memory` alone, so that a `reach`, an `end` or a `capture` under it is `denied` whoever wrote it. Region: `crates/portable-gateway/src/serve.rs` and the contract. Prompt: the contract's sentence "The gateway cannot tell who wrote a line", and `reached` at the tip.
7. `SO_PEERCRED` at the setup socket's accept, so that a key which another user read proves nothing. Region: `run_connection`, `crates/host-runtime/src/connection.rs`. Not measurable on a host with one user.
8. The credential claim of the wire's section 7.2 keyed by the connection's key and not the host's own (`ClaimKey::new`, `crates/host-runtime/src/model_execution/source_claim.rs`), so that a narrowed plugin's claim does not read `differs`.
9. Landlock's scope for signals (Linux 6.12) in a keep-out launcher, and a keep-out list for a whole harness. Prompt: a process in the domain can still signal the daemon (not sent), and `keepout.rs` names what is kept for a gateway alone.
10. The overwrite of the key as a ticket of its own: about 15 lines in `client.rs`, `connection_file.rs` and `instance.rs`, no wire change, no test of the 2,099 fails. Prompt: `raw=0 text=2` in a tip gateway's image at 2, 30, 60 and 90 seconds, `raw=0 text=0` with it.
