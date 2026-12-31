OUTSIDE explore: the daemon's huge pages, second part: the commit, the test that pins today's answer, and the checks

## What I need

Nothing. This is an outside seat's finding for the lead, the second part of `OUTSIDE-explore-daemon-huge-pages`.

## What I have

**The commit.** 1ea70cda2dde9fae5a2d0edf48beacf6c19bde96 on `eid-outside/eid-1/outside-h385-system`, "Set the huge-page flag ahead of main for a daemon's own process too", cut from the default branch at f33db02f65. `crates/daemon/src/bin/eidnara-host.rs` +66 -12 (35 of the added lines are the unit test `the_flag_reads_a_daemons_own_line`), `crates/daemon/tests/lifecycle_cli.rs` +10 -7, `crates/daemon/tests/portable_gateway/process.rs` +2 -2 (a comment).

**A test of the tree pins today's answer, and ticket #1672 wrote it down as an outcome.** I found this behind the first part. Issue #1672 says under Outcome "The daemon's heap keeps the advice" and under Scope "`serve` and the other commands keep the allocator as it is"; it gives no figure for the daemon. Its commit 2b52989c41 ("Hold the daemon's huge-page setting to the launcher's own in a test") made `full_dev_mode_lifecycle_roundtrip` (`crates/daemon/tests/lifecycle_cli.rs`) read the started daemon's `THP_enabled` row behind `start` and behind each `restart` and hold it equal to the test's own, with the message "the launcher hands the daemon the huge-page setting it was started with". The purpose it states is that the gateway's lever must not reach a daemon by inheritance. So the prototype turns a pinned assertion, and a ticket that takes it has to say that the daemon's answer changes on purpose: in the prototype the round trip holds that a started daemon's row reads `THP_enabled:\t0` at the same three places.

The changed assertion against the tip's source (the binary's file put back to f33db02f65, the tests as the prototype has them), word for word:

```
cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test lifecycle_cli -E 'test(full_dev_mode_lifecycle_roundtrip)'
        FAIL [   0.535s] (1/1) daemon::lifecycle_cli full_dev_mode_lifecycle_roundtrip
    thread 'full_dev_mode_lifecycle_roundtrip' (937238) panicked at crates/daemon/tests/lifecycle_cli.rs:1065:9:
    assertion `left == right` failed: a started daemon runs without the kernel's flag
      left: "THP_enabled:\t1"
     right: "THP_enabled:\t0"
     Summary [   0.536s] 1 test run: 0 passed, 1 failed, 79 skipped
```

**The local checks at the prototype's tree** (both prototype commits in it; logs under `outside/h385/checks/` on the branch):

| check | result |
| --- | --- |
| `cargo +1.98 fmt --all -- --check` | status 0 |
| `cargo +1.98 clippy -p daemon -p host-runtime --all-targets --all-features --locked -- -D warnings` | status 0 |
| `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --bin eidnara-host` | 111 tests run: 111 passed, 2 skipped |
| `... -p daemon ... --test lifecycle_cli` | 71 tests run: 71 passed (2 slow), 9 skipped; `full_dev_mode_lifecycle_roundtrip` PASS |
| `... -p daemon ... --test portable_gateway -E 'test(/huge_page\|starts_the_program_once/)'` | 5 tests run: 5 passed (the gateway's four of #1672 and `a_tool_server_has_a_serving_gateways_huge_page_flag`) |
| `... -p host-runtime --all-features --locked` | 1390 tests run: 1390 passed, 23 skipped |
| `... -p daemon ... --test portable_isolation --success-output final` | 34 tests run: 34 passed; `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0` |
| the same with `PORTABLE_ISOLATION_DAEMON=build` (the debug build's daemon, which now sets the flag) | 34 tests run: 34 passed; the same counts line |
| `scripts/forbid-comment-markers.sh`, `scripts/forbid-tool-literals.sh` | status 0 |

Not run: the whole workspace's clippy and tests, the TypeScript checks, and GitHub's checks (the branch opens no pull request).

**With the installed product's payload** (685.8 MB, built by `bun run inputs:fetch` and `scripts/build-host-payload.ts --release`, started as above; one daemon each, 2 s behind its second start, no request sent): the tip's daemon `179844 kB` Rss, `177512 kB` Pss, `148740 kB` anonymous, `143360 kB` huge pages; the build of both prototype commits `89200 kB` Rss, `86877 kB` Pss, `58384 kB` anonymous, `0 kB` huge pages.
