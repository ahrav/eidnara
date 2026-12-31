OUTSIDE explore: the gateway can hold each row to the scopes that it derives itself; under 36 planted faults the tip's gateway handed foreign records in 40 of 504 probes and the prototype's in 0 of 504

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h445 (explore, fields; statement O2.7), host x86_64 (`uname -m`, 96 cores), default branch read at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, debug builds of that tip with the seat's commits, branch `eid-outside/eid-1/outside-h445-fields` (no pull request). This text replaces the one I filed at 16:02 UTC: its counts came from a run in which two faults had written their own notes ahead of the pairs, which counted a writer's own note among the foreign ones; the run below writes those notes last.

**The idea, and the field it comes from.** Safety engineering does not ask whether a protective function works; it asks how many independent barriers stand behind one fault (the single-failure criterion of reactor safety, the layer-of-protection analysis of process plants). Networking's end-to-end argument and a kernel with mandatory access control give the means: the label travels with the object, and the last trusted hop compares it again with what it asked for. Eidnara has both halves. Each row of a `kernel.read` page carries its label, `scope_id` (Section 7.2 of `docs/host-wire-protocol.md`), and the gateway knows what it asked for, since it opened the route with a root and a principal. It does not compare the two.

**What stands at the tip.** `Source::names_scopes_of` (`crates/portable-gateway/src/find.rs`, called by `page`, which every Find and every Read's head row passes through) reads the label in part. On a version 2 binding it takes a row whose `scope_id` is the binding's shared scope, or begins with it and `:principal:`, whoever the principal is; the comment beside it says why: "The daemon serves the route no row of another principal". On a version 1 binding it reads no scope at all (`shared_scope` is `None`). Section 7.2 tells every client the same: "A client tells the two apart by the term `:principal:` and reads nothing else from it".

**The prototype** (commit `50c361ac15`: 50 production lines added and 26 removed in `find.rs`, `identity.rs` and `lib.rs` of `crates/portable-gateway`, and one unit test; commit `74a52a351e`: four tests' doubles). At Bind and at each `reach` the gateway works out the two scope ids of the source apart from the daemon: `project:` and the SHA-256 of the root it sent, as before, and for a route that names a principal that string, `:principal:` and the SHA-256 of `eidnara.principal.v1`, the name's length as eight big-endian bytes and the name, as Section 7.2 gives it. `names_scopes_of` then takes a page only where each row's `scope_id` is one of the two (one, on a version 1 binding). A page with any other row is one the gateway cannot use, as a page with a third scope is today on version 2. The unit test's expected ids come from `sha256sum` and from the wire document's worked example for `alice` (`principal:87e9eb5e...3fc5`).

**The instrument** (commit `c15f99abdf`, which no change lands). `kernel::h445_fault` reads a switch file at each call; nine switches turn one filter off each: `decide` (`ProjectScope::names_project` says yes to every stored scope), `entity` (it passes over a scope's `entity` term, the principal's limit), `judge` and `kept` (the matching walk's `ScopeJudge::admits`, whole, and its statement alone), `filter` and `filter_in` (the daemon's `ScopeFilter::matches` and `matches_in`), `term` (a page hands the Kernel no scope term), `root` (every root digests to one value) and `pterm` (every principal gets one term). `EIDNARA_H445_CHECK=off` in a gateway's environment gives it the tip's check, so one build measures both. The module `crates/daemon/tests/portable_isolation/outside_h445.rs` writes a small world while no fault stands: three unmapped workspaces, a project that two people map and a second project, with nine notes, four of them one person's own; and on a second data root an organization's twin with the same workspace id, principal and note names and other texts. For each turn of faults it asks as each reader through a gateway under versions 1 and 2 with each check (one Find of a word that every note holds, limit 32, and a Read by its key of each note the reader may not have), through a `reach` alias and behind its `end`, as the twin, and as a plugin's route reads (`kernel.read` of the explicit-search surface). `root` and `pterm` stand last; each writes two notes of its own while it stands alone, since a fault of that kind files a note where the fault puts it. The module asserts nothing and writes one line a probe.

The run, from the repository's root on the branch:

    mkdir -p $D/cfg && : > $D/cfg/h445-fault
    EIDNARA_H445_FAULT_FILE=$D/cfg/h445-fault H445_OUT=$D/table4.tsv H445_FAULTS="$TURNS" H445_TIMED=1 \
      cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation h445

with `$TURNS` the 36 turns `none`, the seven single filters, their 21 pairs, `decide,kept,term`, `judge,filter,kept`, `judge,filter,term`, all six of `decide,judge,filter,filter_in,kept,term`, then `root`, `pterm` and `none-again`. It printed `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 34 filtered out; finished in 84.80s` and wrote 1,137 lines. The same with `PORTABLE_ISOLATION_DAEMON=build` and 17 turns ran on a real build's daemon (`eidnara-host start` with a development payload): `finished in 10.03s`, 528 lines.

**What I saw.** A probe's line counts the records delivered that the reader may not have ("foreign"); a foreign record that a Find lists and a Read gives is counted in both lines.

| | fixture daemon, 36 turns | real build's daemon, 17 turns |
|---|---|---|
| gateway probes with the tip's check | 504 | 238 |
| of them with a foreign record | 40 (55 records), in 6 turns | 40 (55 records), in the same 6 turns |
| gateway probes with the prototype's check | 504 | 238 |
| of them with a foreign record | 0 | 0 |
| the twin on the second data root, both checks | 0 of 216 | 0 of 102 |
| the Find behind `end` of the alias, both checks | 0 of 72, `other_team=denied` in each | 0 of 34, `denied` in each |
| a plugin's route (no gateway behind it) | 70 of 108 (188 records), in 24 turns | 31 of 51 (98 records), in 11 turns |

With no fault (`none`, and `none-again` at the end) the two checks answer the same lines on both daemons, with 0 foreign records and the reader's own: 1 record on a version 1 binding, 2 on version 2, 3 over the alias. The turns in which the tip's gateway handed its host a foreign record, as the table has them (fault, road, reader, probe, own, foreign, labels):

    root   gateway-v1 alice@team-x        find              1 1 y.shared@root
    root   gateway-v1 alice@team-x        read-foreign-keys 0 1 y.shared@root@memory:content:lantern y.shared@root
    root   gateway-v1 bob@shared-project  find              0 2 y.shared@root,x.shared@root
    pterm  gateway-v2 alice@team-x        find              2 1 x.own.bob@pterm
    pterm  gateway-v2 alice@team-x        read-foreign-keys 0 1 x.own.bob@pterm@memory:content:lantern x.own.bob@pterm
    pterm  gateway-v2 bob@team-x+team-y   find              3 1 x.own.alice@pterm
    decide,filter_in gateway-v1 alice@team-x       find 1 2 x.own.bob,x.own.alice
    decide,filter_in gateway-v2 alice@team-x       find 2 1 x.own.bob
    decide,filter_in gateway-v2 alice@team-x       read-foreign-keys 0 1 x.own.bob@memory:content:lantern x.own.bob
    decide,filter_in gateway-v2 bob@shared-project find 1 1 p.own.alice
    decide,filter_in gateway-v2 bob@team-x+team-y  find 3 2 y.own.carol,x.own.alice
    filter,filter_in gateway-v2 alice@team-x       read-foreign-keys 0 1 x.own.bob@memory:content:lantern x.own.bob

and the same lines for `entity,filter_in` and, in part, for the six filters at once. In the place of each of these lines the prototype's reads `memory=unavailable` for the Find, with 0 own and 0 foreign records, and `unavailable` for the Read of each such key; under `filter,filter_in`, where the tip's Find held no foreign record, the prototype's Find is `complete` as the tip's is.

Read by the single-failure criterion:

- **One fault of the resolution** (`root`: the daemon files two roots under one scope, as a fault of its canonical path would) hands a **version 1** binding the other workspace's note, by Find and by Read with its text. Version 2 answers `unavailable`, since its check reads the shared scope; version 1 has no barrier there. The prototype gives version 1 the same barrier.
- **One fault of a principal's term** (`pterm`: two people's own notes under one scope) hands a **version 2** binding the other person's own note, by Find and by Read with its text, in a workspace and over an alias. The tip's check takes every `:principal:` scope as its own; the prototype compares the digest and answers `unavailable`.
- **One fault of the decision** (`decide` or `entity` alone) already brings foreign rows into the gateway's process at the tip: the matching walk's judge and the page's filter ask the same function, so one fault opens both. The tip's Find then answers `partial` with the reader's own records alone, because the key lookup behind it (`kernel.chain`, whose test takes another path through `names_stored`) leaves the foreign candidates out. A second fault in that lookup (`filter_in`) and the tip's host has the records: on a version 1 binding two people's own notes, where version 1 may be given no person's own note; in a project that two people map, the other's own note; over an alias, a third person's.
- No turn handed a gateway another **workspace's** note but `root`: with all six filters off the Kernel's lists of scopes still held it. No turn crossed the **data root**: in each turn the twin read each of the first organization's 9 to 13 keys, and each `content` it got was one of its own two texts (2 of them in 34 turns, 1 under `pterm`, none under `root`; the setup line reads `2 of 2 keys of the twin equal a key of the first organization`). No turn undid `end`.

**What the prototype costs.**

- Time: a Find of limit 32 over a workspace of 64 notes, 200 Finds a gateway behind 10 untimed, ten gateways a check in turn (debug build, fixture daemon, this host): medians of 15.06 to 15.23 ms with the tip's check and 15.00 to 15.23 ms with the prototype's. The means of the ten medians differ by 0.008 ms (0.05 percent); the same check against itself within a round differs by up to 0.12 ms (0.8 percent) for the tip's and 0.17 ms (1.1 percent) for the prototype's. The check is one or two string comparisons a row.
- Availability under a fault: in 13 of the 36 turns (`decide`, `entity`, their pairs without `filter_in`, `filter,judge` and `judge,filter,kept`) the tip's Find answered `partial` with the reader's own records and no foreign one, and the prototype answers `unavailable` and gives the reader nothing. That follows what a third scope gets today (a page the gateway cannot use); a variant that drops the foreign rows and answers `partial` keeps the reader's own records and says less loudly that the daemon below is broken. I kept the existing handling and did not build the variant. With the daemon's second test below the gateway (`OUTSIDE-explore-block-one-barrier`) the question nearly goes away: the daemon then hands the gateway no foreign row under a filter's fault, and the gateway's check answers `unavailable` in 7 of 216 Finds, in `root` and `pterm` alone, where without it the count is 97 of 216.
- Tests: with the check and no fault, `cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --test portable_gateway` printed `Summary [ 182.720s] 412 tests run: 408 passed (59 slow), 4 failed, 0 skipped`. The four (`reach::a_row_under_a_scope_that_no_answer_names_is_no_page`, `read::a_read_sends_one_lookup_and_one_read_of_the_head_and_no_other_request`, `scripted::two_corrections_of_one_commit_come_in_the_order_of_their_keys`, `settled::a_settled_scan_answers_what_the_reference_ranking_of_every_row_answers`) each have a double or a scripted host whose rows stood under a made-up scope (`project:scope`, `:principal:1`, `:principal:0a`), which the tip's gateway took on trust. With the doubles answering the scope of their route (commit `74a52a351e`) the same command printed `Summary [  97.860s] 412 tests run: 412 passed (2 slow), 0 skipped`, and the first of the four now fails under the tip's check, at a second principal's own row. The gateway crate's own 46 tests pass. Clippy with `-D warnings` on `kernel`, `daemon` and `portable-gateway` (all targets, all features), `cargo fmt --check` and `scripts/forbid-comment-markers.sh` pass on the branch.

**What a pass leaves unestablished.** The faults are nine switches of the seat's own at the places I could reach in four hours, not every fault; the builds are debug builds, so the times say nothing of a release build; the world is thirteen notes and two more on the second root; `host_records` and the tool mode were not driven (the tool mode serves through the same `page`). The real build's daemon ran a development payload with no model and no user tier. The workspace's other test targets and the TypeScript packages were not run against the gateway's change, which touches neither.

**What I would change.** Land the check as a ticket of its own, with Section 7.2's sentence changed in the same pull request (a client of the contract's own build then reads the whole `scope_id`), and decide there between refusing the page and dropping the row. The census of the roads beside the gateway stands in `OUTSIDE-explore-result-table` and `OUTSIDE-explore-result-table-2`; the plugin's page, which has one barrier and no gateway, with its own prototype in `OUTSIDE-explore-plugin-route-one-barrier`; and a session's block, which has one barrier and no client at all, with the daemon's second test in `OUTSIDE-explore-block-one-barrier`.

The tables as the runs wrote them: `outside/h445/runs/table4-fixture-36-turns-and-timing.tsv` and `table5-real-build-17-turns.tsv` on the branch, and with the logs under `~/research/outside/runs/` on the seat's host.
