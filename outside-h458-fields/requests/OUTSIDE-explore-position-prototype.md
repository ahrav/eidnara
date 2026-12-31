OUTSIDE explore: the prototype in the product: the gateway's bound line and `workspace show` name the store's id, position and chain, a kept position is answered `continues`, `behind`, `diverged` or `other_store`, and a Bind pays 0.1 to 0.3 ms for it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h458 (explore, fields; statement O2.1). The finding `OUTSIDE-explore-position-needs-history` shows why a host needs the store's history; this request is the idea built into the product on my branch `eid-outside/eid-1/outside-h458-fields`, and its figures before and after. It opens no pull request.

**What is built** (on `d515c65a30`; 167 added and 8 removed lines in 7 tracked files, and two new files):
- `crates/kernel/src/position.rs` (new, 209 lines): `Preview::store_position()` gives `StorePosition { store, seq, chain }`, and `Preview::kept_position(&kept)` gives `Continues`, `Behind`, `Diverged` or `OtherStore`. The chain is the one of the first finding. Nothing is added to the schema. The module keeps in memory one value every 1,024 commits and the farthest one, for each history (the store's id with the open's nonce and the restore generation), so the tip's position reads only new commits and a kept position at most 1,023.
- `crates/daemon/src/kernel_routes/show.rs`: `kernel.project.show` answers `position` beside its numbers, takes an optional `kept` and answers its word, and with `only_position` counts nothing.
- `crates/portable-gateway/src/route.rs`, `lib.rs`, `serve.rs`: the gateway asks once behind the route's open at Bind (a default method of the `Daemon` seam, so the fixture daemons answer none), and its line of a bound Bind names `store`, `position` and `chain` beside `data_root`.
- `crates/portable-gateway/src/show.rs`, `crates/daemon/src/bin/eidnara-host.rs`: `eidnara-host workspace show --workspace <id> [--directory <dir>] [--kept <store>:<position>:<chain>]` prints the three and, with `--kept`, the word.
- `crates/kernel/tests/kernel_store_position.rs` (new, 250 lines): six tests, their expected values from the store's file read by the test's own connection; one of them runs the Kernel's own restore under an open store.

**The bound line, before and after** (debug build of the branch, program sha256 `38941181…122ef9`, data root `$S/k`; the whole lines in `outside-h458-fields/runs.log`, headings P2, PH and PD, and P1 with the build before the bound line was added, sha256 `f73a1959…8d6625`):

```
tip:       {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":N,"wait_us":N,"data_root":"/data/tsw/tmp/h458.eGXHmV/k"}
prototype: {"event":"answered","request_id":"b-1","outcome":"bound","duration_us":N,"wait_us":N,"data_root":"/data/tsw/tmp/h458.eGXHmV/k","store":"fdaac6ec79c5a4ee38f7b0d15ac660da","position":16,"chain":"443dfd2fc85a9aa47e0ca3819baf643201eefd98d23e30ccd33bf38d3ea4e9d1"}
```

**The host's flow (PH).** At state B the host keeps its seven pairs and `fdaac6ec…:16:443dfd2f…` from the bound line. Then copy A is put back and written again as in R3, and two more memories are written. The host binds again and has its kept position held against the store:

```
{"event":"answered",…,"outcome":"bound",…,"store":"fdaac6ec79c5a4ee38f7b0d15ac660da","position":16,"chain":"2354ed03023e3b706f64f002d4647e00044ad96c073b6e0ccff27c3865b6870d"}
  pairs: 4 as kept, 0 told (changed or missing), 3 answered content with another text
$ host workspace show --workspace ws-h --kept fdaac6ec79c5a4ee38f7b0d15ac660da:16:443dfd2fc85a9aa47e0ca3819baf643201eefd98d23e30ccd33bf38d3ea4e9d1
{"memories":9,"kept_for_one_person":0,"state":"open","store":"fdaac6ec79c5a4ee38f7b0d15ac660da","position":16,"chain":"2354ed03023e3b706f64f002d4647e00044ad96c073b6e0ccff27c3865b6870d","kept":"diverged"}
```

The store's id and position are the kept ones, the chain is another, and the word is `diverged`. Read right behind the three writes, at position 13 and 14, the word was `behind`. With copy B put back in its place (the same history, restarted) the bound line names `position 16, chain 443dfd2f…` again, 7 of 7 pairs are as kept, and the word is `continues`. The four words on one store (P1): a position kept at state B `continues`; the position kept in M before its copy was put back `diverged`; a position of R1's store `other_store`; a position past the tip `behind`; `--kept nonsense` is refused with `--kept requires <store>:<position>:<chain>`.

**What a Bind pays** (release builds, `cargo build --release --locked -p daemon --bin eidnara-host`: the tip's, sha256 `82586aac…c809a2`, and the branch's, sha256 `e211787f…998009`; one data root at a time, the two builds started on it turn by turn; thirty gateways with one unmapped Bind each a set; `duration_us` of the bound line; a store of 1,000 and of 100,000 commits made by rows written into `commit_log` of a stopped store with `sqlite3`):

| Commits in the store | Tip, median of each set of 30 (ms) | Prototype, median of each set (ms) | Prototype, first Bind behind a start (ms) |
| --- | --- | --- | --- |
| 5 to 11 | 2.60, 2.53, 2.49; 2.57, 2.58, 2.54 | 2.66, 2.63, 2.61; 2.74, 2.77, 2.72 | 3.50; 3.34 |
| 1,005 | 2.54, 2.46, 2.46 | 2.78, 2.77, 2.71 | 3.62 |
| 100,005 to 100,011 | 2.61, 2.61, 2.55; 2.57, 2.59, 2.54 | 2.75, 2.76, 2.74; 2.73, 2.69, 2.74 | 36.7; 34.5 |

The means of the set medians: 2.55 against 2.69 ms (5% more), 2.49 against 2.75 ms (11% more), 2.58 against 2.73 ms (6% more). One build against itself: the tip's set medians on one root lie within 4.2% of each other, the prototype's within 6.1%. So the added round trip costs 0.1 to 0.3 ms a Bind and does not grow with the store; the first Bind behind a daemon's start walks the whole log, 35 ms at 100,000 commits, as the standalone figure of 39 ms foretold. A second measurement with the branch's final source (sha256 `421b4775…3aebd1`, which differs by one usage line) gave tip 2.56, 2.51, 2.49 and prototype 2.80, 2.76, 2.64 ms on the small store, and tip 2.61, 2.55, 2.59 and prototype 2.75, 2.81, 2.72 ms with a first Bind of 35.9 ms at 100,012 commits.

**Checks I ran.** At the commit of this request's figures: `cargo test --locked -p kernel --test kernel_store_position` 6 passed; `cargo test --locked -p portable-gateway --lib` 42 passed; `cargo clippy --locked -p kernel -p portable-gateway -p daemon --all-targets -- -D warnings` and `cargo fmt --all -- --check` clean. At the branch's last commit of the prototype, with both positions, the three test targets of the daemon that drive a gateway, each run whole once:

- `cargo test --locked -p daemon --test portable_isolation`: 34 passed, 0 failed.
- `cargo test --locked -p daemon --test workspace_lifecycle`: 186 passed, 14 failed, each of the 14 a test that holds the answer of `kernel.project.show` or the line of `workspace show` to its exact members (`show::the_routed_read_answers_two_numbers_and_takes_no_member` and 9 more of `show::`, `archive::an_archived_workspace_is_shown_and_deleted`, `roots::two_data_roots_with_one_workspace_id_are_told_apart_by_the_root_of_each_line`, and two of `isolation::`). The same 14 failed at the prototype's first commit.
- `cargo test --locked -p daemon --test portable_gateway`: 381 passed, 2 failed, both by the one request that the gateway now sends behind the route's open: `read::a_read_sends_one_lookup_and_one_read_of_the_head_and_no_other_request` finds `kernel.project.show` with `only_position` ahead of the two requests it expects, and `a_route_carries_the_cli_harness_and_the_requests_identity` counts 2 where it expects 1. A third, `process::help_exits_0_with_the_usage_in_lines`, failed on a usage line of mine over 110 characters and passes since I wrapped it.

I left the 16 failing on the branch: they are the list of what a ticket would have to rule on, and the two of `portable_gateway` say that the position belongs in the answer of the route's open, not in a request of its own. `kernel_store_position` has seven tests on that commit, all passing.

**Added since this was written.** The branch's later commit `83087123e5` puts the workspace's own position beside the store's: `own_count` and `own_chain` on the bound line, `--kept-own` at `workspace show`, a seventh test. It answers point 1 below for workspaces, and the commit `5e3df39033` behind it for the principals of one workspace; the request `OUTSIDE-explore-position-of-one-workspace` holds the runs and what a Bind pays with both positions (0.20 to 0.33 ms). The figures of this request are of the commit `3d19d96641`, with the store's position alone.

**What the prototype must not be taken for.**
1. **It tells one workspace of another (PD).** `workspace show --workspace ws-h` printed `"position":16` and, behind one memory written into the other workspace `alpha` with nothing done to `ws-h`, `"position":17` with another chain. The position is the store's, so it counts every workspace's commits. On the gateway's log and the operator's command it stands where the data root's path stands already; in an answer to a caller it would be a count across workspaces, which the isolation set forbids. A ticket that carries it further makes it opaque (a sealed value that only the provider reads back) or of one workspace.
2. **The wire document is not changed.** `docs/host-wire-protocol.md` section 7.19 states `kernel.project.show` without the three members; the repository's rule lands such a change with the document and every peer.
3. **The contract is not changed.** Bind's request "stays the same in every version", so a kept position cannot ride on Bind. The prototype takes it at the operator's read; a ticket chooses between that, a launch argument of the gateway, and an operation of version 2.
4. **The first read walks the log.** The values live in a process-wide table that the first read fills; a product would fill it at the store's open, off any caller's path.
5. **It covers the Kernel store alone**, and a commit's transaction id covers producer, operation key and request digest, not its time or writer epoch.
6. **It asks at every Bind.** The gateway's one request behind the route's open has a limit of 5 s, so a daemon that opens a route and then does not answer holds a Bind that long; and it is sent also for a binding whose memory is off, of which the contract says that the provider reads no record: in the run Q6, with the user's file turning memory off, a Find answered `complete` with no result and a Read `missing`, and the line of that Bind named `"own_count":9`, a count of the project's commits, to the host. A product would answer the position with the route's open and leave it out where memory is off.

**For O2.1.** With the three members on the bound line and the word at the operator's read, a trusted host can check, at each start, that the project it binds under its stable workspace, principal and session is the one whose memories it kept: 7 of 7 pairs as kept under `continues`; 3 of 7 with another text under `diverged`. Without them, both stores answer the same Bind with the same bytes.

**Side note, not followed.** A copy of a Kernel store's directory whose subdirectories came out with mode 0755 (a copy that does not keep modes, as my test's first copy helper made one) is refused at its open with "kernel store I/O failed"; `cp -a`, which the README names, keeps the modes and opens. I did not look for which directory is checked.
