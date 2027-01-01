OUTSIDE explore: a connection key that its holder can narrow and never widen, with the key's text overwritten and the image closed (prototype, 27 of 27 names against 1 of 27)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h520 (explore, fields; statement O2.2). The idea, the prototype, and the measured comparison against the tip. Branch `eid-outside/eid-1/outside-h520-fields`, commits `121ac44b3f`, `7785d6ea4e`, `73240e48fd` and `fe9b400043` (the first is the body of this finding; the second and the third are its last two paragraphs; the fourth is one test) on the default branch's `e6ab7712a2`, no pull request. The measurement of the tip that this answers is the finding `OUTSIDE-explore-key-roads`.

**The problem as the product states it.** The connection key "is a bearer capability. Possession grants every direct-profile operation, including host-global `host.shutdown`, and permits any `BindIdentity`" (`docs/host-wire-protocol.md`, section 2). So every process that must speak to the daemon holds the authority of the daemon's operator, a gateway that serves one workspace for one principal among them, and O2.2 rests on nothing but the key's place.

**How three other fields hold a root secret.**

- A cloud's request signing. AWS Signature Version 4 never signs with the secret: it derives `kDate = HMAC(secret, date)`, then a key for the region, then for the service, and signs with the last. The holder of a derived key cannot sign for another region by naming it, since the name is inside the key.
- A capability system. A macaroon is a bearer credential with a chain of caveats, each folded into the key by a keyed digest. Any holder adds a caveat without asking the issuer, and nobody takes one off.
- A kernel. `ssh-agent` sets `PR_SET_DUMPABLE` to 0, so the same user's other processes neither read its memory image nor attach to it nor get a core file of it.

**The prototype, three pieces** (the first commit: 870 lines added and 16 removed in 19 files, of which 341 are the probe and 140 an integration test, and `scope.rs` has 128 production lines; the four commits together: 1,022 added and 16 removed in the same 19 files, 405 of them the probe and 218 in two test files):

1. *A narrowed key* (`crates/host-runtime/src/scope.rs`, `auth.rs`, `connection.rs`, `connection_file.rs`). A caveat is a JSON object that pins any of `project_root`, `harness` and `principal` (`null`: the route names none). The holder of a key derives `HMAC-SHA256(key, "eidnara-scoped-key-v1\0" || caveat)`, offline, and may derive again from the result. A client names its caveats in its hello (`ClientHello.scope`, absent where there is none, so today's hello is unchanged byte for byte). The host derives the same key from its own, runs both proofs under it, and holds the connection's control requests to every caveat: a `route.open` whose identity a caveat does not admit, `host.shutdown` and `host.projects` answer `host.scope_denied` (no Rust client sends `host.projects`, so no run of the probe shows its refusal; a test of the control path on the branch's fourth commit, `fe9b400043`, holds it: `a_narrowed_connection_is_refused_the_hosts_stop_and_its_projects`, which fails with `left: Response right: Error` where `host.projects` is taken out of the hold). A publication file can carry a narrowed key and its caveats (`ConnectionInfo::narrowed`), and every client that reads such a file is a narrowed client with no further change.
2. *The key does not outlive its use* (`client.rs`, `connection_file.rs`, `instance.rs`). The client overwrites the key once the three messages are exchanged, and the text of the publication once it is parsed.
3. *A closed image* (`crates/daemon/src/bin/eidnara-host.rs`). `eidnara-host serve` and a serving gateway set `PR_SET_DUMPABLE` to 0 at their start.

With `EIDNARA_GATEWAY_SCOPE=bind` in its launch's environment a gateway narrows the key it read to Bind's own root, the harness `cli` and Bind's principal before it dials (`crates/portable-gateway/src/route.rs`).

**The comparison.** Both columns are release builds of this host, made by `cargo build --release --locked -p daemon --bin eidnara-host` and `bun scripts/build-host-payload.ts --release`, each a real `eidnara-host serve` under a data root of its own, driven by one script (`census.sh`, with the logs `census-tip-release.log` and `census-prototype-release.log`). The eight locked inputs came from the release `eidnara-2026.12.29` and not by `inputs:fetch` (8 of 8 sums OK). Reader: a process of the same user that is neither the daemon nor a gateway. One run of each cell on each build. The debug builds of the first hour gave the same words in each cell that was run on them, and other counts of copies at the tip (20 and 2 in the daemon, 0 and 1 in a gateway).

| Cell | Tip `e6ab7712a2` | Prototype `121ac44b3f` |
| --- | --- | --- |
| Copies of the key in the daemon's image (`/proc/<pid>/mem`) | `raw=16 text=2` | `maps refused (Permission denied (os error 13))` |
| `strace -p <daemon>` | `Process 54716 attached` | `ptrace(PTRACE_SEIZE, 55346): Operation not permitted` |
| Copies of the key in a bound gateway's image | `raw=0 text=2` | image left open for the count: `raw=0 text=0`; as shipped: `maps refused` |
| A bound gateway's two ring descriptors through `/proc/<pid>/fd` | both `95825920 bytes, opened for reading and writing` | `ls: cannot open directory '/proc/55472/fd': Permission denied` |
| `strace -p <gateway>` | `attached` | `Operation not permitted` |
| 27 names (3 roots x 3 harnesses x 3 principals) with the daemon's own key | `routes: 27 of 27 opened` | `routes: 27 of 27 opened` |
| The same 27 with a key narrowed to one root, `cli`, `alice` | `connect: refused (authentication_failed)` | `routes: 1 of 27 opened`, 26 times `refused (host.scope_denied)` |
| `host.shutdown` with the narrowed key | (no connection) | `host.shutdown: refused (host.scope_denied)`; the daemon answers `{"state":"running","reason":"healthy"}` after it |
| The narrowed key with its caveat's root rewritten to another project | `authentication_failed` | `connect: refused (authentication_failed)` |
| `host.shutdown` with the daemon's own key | `accepted`, daemon gone | `accepted`, daemon gone |
| A gateway bound to `ws-a`, then `reach` naming `ws-b` | `{"request_id":"h1","outcome":"reached"}` | plain: `reached`; with `EIDNARA_GATEWAY_SCOPE=bind`: `{"request_id":"h1","refusal":"daemon_unreachable"}`, log `"cause":"route_not_opened"`, and the Find reports `memory` `complete` and `team` `denied` |
| Bind and Find through a narrowed gateway | (none) | `bound`, `"outcome":"complete"` |

Mixed builds (`logs/compat.txt`): the tip's gateway on the prototype's daemon binds and finds; the prototype's gateway on the tip's daemon binds and finds; the prototype's gateway with `EIDNARA_GATEWAY_SCOPE=bind` on the tip's daemon answers `daemon_unreachable` with the cause `authentication_failed`, so a narrowed key fails closed at a daemon that does not know caveats. A narrowed key minted before a restart of the daemon is refused behind it (`handshake: refused (invalid server auth proof)`): it lives as long as the key it was derived from.

**The cost, with this host's spread.** `scope_probe connects <publication> 200` times the three messages alone and a whole connect of the managed client, on the prototype's release daemon, three rounds of each arm in turn (96 cores, nothing else running; median, with the 10th and 90th percentile of the first round):

| Arm | Handshake, median of each round (microseconds) | Whole connect, median of each round |
| --- | --- | --- |
| The daemon's own key | 113, 114, 110 (p10 103, p90 124) | 1073, 1091, 1072 |
| One caveat | 121, 117, 111 | 1058, 1066, 1059 |
| Eight caveats | 127, 123, 123 | 1104, 1085, 1064 |

The same arm against itself moves by 4 microseconds between rounds in the handshake and by 19 in the connect. One caveat adds 1 to 8 microseconds to the handshake, eight add 9 to 14, and neither shows in the whole connect. On debug builds the handshake took 305 microseconds with the own key (tip 304 and 306, prototype 306 and 307), 354 and 357 with one caveat and 371 and 396 with eight. My bet expected the cost "inside this host's same-build spread": that holds for the connect and not for the handshake alone, where one caveat is at the edge of the spread and eight are outside it. Nothing is added to a request behind the connect.

**Tests on the branch.** `cargo test --locked -p host-runtime --test scoped_key`: 2 passed (a narrowed key opens the route of its caveat and no other and stops no host; a narrowed key proves no other caveat than its own, and a second caveat narrows the first). With the hold on control requests taken out (`if false && refused`) both fail. `scope::tests`: 3 passed; the two digests of the derivation's test come from `openssl dgst -sha256 -mac HMAC`. `cargo clippy --locked -p host-runtime -p portable-gateway --all-targets --all-features -- -D warnings` and `-p daemon --bin eidnara-host`: clean; `cargo fmt --all -- --check`, `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh`: clean. The workspace's whole test set was not run.

**What these runs leave unestablished, and what the prototype does not do.**

- The publication stays readable to the daemon's user. Whoever reads it holds the whole key, in the prototype as at the tip. The narrowed key helps in two places: a gateway that narrows itself at Bind is held to its binding by the daemon for the rest of its life, whatever its image, its ring or a later line gives away; and a launcher can hand a gateway that cannot read the publication a narrowed one (the finding `OUTSIDE-explore-keyless-gateway`).
- The caveats hold control requests alone. Inside an admitted route the wire gives a project's operator methods every principal's records ("An `erase_project` includes such a record, and `kernel.project.show` counts it ... even on a route of the project that names another principal or none", section 7.2), so a caveat on `principal` keeps a holder from another principal's routes and not from those methods. A caveat that lists methods is the next member.
- A narrowed gateway cannot `reach`: its caveat names Bind's one root. A host that reaches needs a caveat that lists roots; not built.
- `host.status` and `catalog.list` are answered to a narrowed key as to any.
- A hello holds 4,096 bytes, so a caveat whose root is longer than about 3,700 bytes does not fit.
- The closed image was run through start, stop, status, Bind, Find and `reach`. Not run under it: the daemon's model children, the AWS helper's start of `/proc/self/exe`, a harness with a plugin, macOS. The two plugins run inside the harness's process and keep the key as they do today.
- `docs/host-wire-protocol.md`, the TypeScript clients and the tests' raw client are unchanged; a ticket changes them with the Rust, as the wire's one-contract rule asks.

**What I would change.** Land the three pieces as three tickets in this order: the overwrite of the key and its text (no wire change, about 15 lines), the closed image (13 lines, behind a run of the harness children under it), and the narrowed key with its document. Each stands alone.

**Added at 08:26 UTC: a second commit.** A caveat can pin the module (`7785d6ea4e`, on `121ac44b3f`). A key narrowed for one project's memory still opened a route of another component under the same name, since a caveat held the route's identity and not its target. `scope_probe targets <publication> <root> cli alice` asks for each of the three targets of the wire's section 7.2. With the daemon's own key, tip and prototype alike: `target tool_provider/context: opened`, `target management_surface/local_embeddings: opened`, `target management_surface/model_execution: refused (host.invalid_identity)` (the component's own refusal of the probe's identity), `targets: 2 of 3 opened`. With the narrowed key of `121ac44b3f`: the same `2 of 3`, the embedding component's management route among them. With `"module":"context"` in the caveat on `7785d6ea4e`: `targets: 1 of 3 opened`, and both others `refused (host.scope_denied)`. A gateway that narrows at Bind now names the module. `census.sh` and `keyless.sh` were run again on a release build of `7785d6ea4e` (`census-prototype-release-2.log`, `keyless-2.log`): every cell of the table above reads the same, word for word but for process ids. In the first paragraph on the prototype, read "pins any of `module`, `project_root`, `harness` and `principal`".

**Added at 08:52 UTC: my advice on the third piece has changed.** The tree's own tests on the branch, and what the closed image costs them and the README, are the finding `OUTSIDE-explore-closed-image`: the narrowed key and the overwrite fail none of the 2,099 tests that I ran, and the closed image fails 19 and refuses a step that the README gives an operator. So of "What I would change" above, the first two pieces stand, and the third does not stand as the prototype has it.
The branch's third commit, `73240e48fd`, does that: the daemon's image is as at the tip, and a serving gateway closes its own where its launch's environment holds `EIDNARA_CLOSE_IMAGE=1`. On it all 2,099 tests pass (`tests-branch-3.log`), and the cells of the narrowed key read as above (`final-gateway-cells.txt`).

**Added at 09:28 UTC: a test in the tree's own form for the gateway's side.** `process::a_gateway_that_narrows_its_key_reaches_no_workspace_beyond_its_bind` in `crates/daemon/tests/portable_gateway/process.rs` (commit `d38cbd8659`; the campaign's clock committed and pushed it for me at 09:23 UTC under its own message, "Keep the work of the outside seat h520 as it stood at its end"). Over the fixture daemon, with one seeded record: a gateway with the daemon's own key answers a `reach` that names another workspace `reached`, one started with `EIDNARA_GATEWAY_SCOPE=bind` answers `{"request_id":"h-1","refusal":"daemon_unreachable"}`, and both find their own workspace's record. `1 test run: 1 passed`; with the narrowing taken out of `Wire::new` it fails (`left: {"outcome":"reached", ...} right: {"refusal":"daemon_unreachable", ...}`); `cargo clippy --locked -p daemon --all-features --test portable_gateway -- -D warnings`: clean. The whole `portable_gateway` set behind it: `477 tests run: 477 passed (2 slow), 0 skipped` (`tests-branch-5-portable-gateway.log`).
