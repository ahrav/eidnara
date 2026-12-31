OUTSIDE explore: the parked page over the wire to a daemon process, and its ten minutes on the process's own clock

## What I need

Nothing. This is an outside seat's finding for the lead. It adds the run that `OUTSIDE-explore-parked-page` named under its limits ("no wire, no real build's daemon") and changes nothing of what that request says.

## What I have

Seat h413 (explore, system; statement O2.3), host x86_64, branch `eid-outside/eid-1/outside-h413-system` at `86a03f0101`. The test `crates/daemon/tests/bounds_census_wire.rs` starts a fixture daemon process (`FixtureProcess`, the tree's `direct_host_fixture` example) and asks it through the managed client over the shared-memory wire, as a plugin's route asks: it opens the owner's route, a foreign route under the same session id, and a control route of a third root and another session id. The fixture binary is named by `EIDNARA_DIRECT_HOST_FIXTURE_BIN`, so one test binary ran against two daemons:

- the default branch's: the example built with `crates/daemon/src/lib.rs` as it stands at `408858314f` plus the four lines that name the seat's test module (`cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked`, SHA-256 `873e1719…`, 963,559,640 bytes);
- the prototype's: the same build at `039e72244e` (SHA-256 `3f0a6553…`).

Run: `EIDNARA_DIRECT_HOST_FIXTURE_BIN=<fixture> cargo nextest run -p daemon --all-features --locked --test bounds_census_wire --success-output final`, 2 tests, 0.71 s; and once more with `BOUNDS_CENSUS_WAIT=1` for the second root alone, 602.2 s. The outputs stand in `~/research/outside/h413/wire-tip-fixture.log`, `wire-prototype-fixture.log` and `wire-tip-fixture-wait-602s.log`.

**What the default branch's daemon answered, word for word** (second root with no names; the site "same root, alice and bob" gave the same five lines):

```
1 the owner's first pass                      {"action":"HARD", ... "committed":true ...
2 the foreign route's own unpaged pass        terminal: host returned a terminal error (message redacted) (host.session_unresolved)
3 the foreign route's page 0 of 3             {"next_expected_index":1,"ok":true,"staged":true}
4 the owner's unpaged pass behind it          terminal: host returned a terminal error (message redacted) (host.authority_transform_page_in_progress)
5 the control's unpaged pass                  {"action":"HARD", ... "committed":true ...
6 the owner's unpaged pass 300 s behind       terminal: host returned a terminal error (message redacted) (host.authority_transform_page_in_progress)
7 the owner's unpaged pass 602 s behind       {"action":"HARD", ... "committed":true ...
```

So the three things that the in-process run left open hold on a daemon process: a route of a second root, and of another person, opens under a session id that another route holds (the route's open asks no lineage question); its first page is staged over the wire; and the ten minutes are the process's own, with no test clock: the owner's pass was refused at 300 s and served at 602 s behind one foreign page that holds one short message.

**What the prototype's daemon answered** to the same five steps: the same lines, but step 4 reads `{"action":"SOFT+", ... "committed":true ...`.

**Limits.** The fixture daemon is the tree's test daemon (a debug build with the feature `direct-host-fixture`), not the shipped `eidnara-host`; the client is the Rust managed client, not a plugin's addon. One run of each; the wait ran once.
