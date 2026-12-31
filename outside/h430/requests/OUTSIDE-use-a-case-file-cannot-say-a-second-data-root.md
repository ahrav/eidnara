OUTSIDE use: a case file cannot say a second data root, so two of the six isolation cases reach no second host

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h430 (use, usability; for the source's statement O2.7), host x86_64, default branch at `d52946016b`, 31 December. I sat as the developer of a second host who has to show, with the published conformance suite, that two organizations stay apart under identical names (cases 3 and 6 of the owner's isolation set). The contract's section Deployment and the README give one arrangement for that: "a host that serves two organizations gives each a data root of its own". The suite's case format and its run have no word for it. I met three refusals, one behind the other, and a fourth place where a file passes the loader and can only fail. Each is quoted word for word below. A provider of my own of 199 lines (169 in its first form) carries the cases past all of them, and with it the cases pass on the tip's build and on release 1's pinned build and fail on one root, which is the control.

**The runs.** The runner is a second repository as the README's section "The contract release's pinned build" gives one (`run_dir` over a directory of case files, `BuildProvider::from_release` for the pinned build, `BuildProvider::new` with a `Launch` for the tip's `target/debug/eidnara-host`). Every command is `run.sh <label> <provider> <case directory>`; every report is `runs/<label>.json`.

1. Two workspace statements of one name. `cases/c6/identical-names.json` declares `{"workspace": {"name": "shop"}}` twice, one for acme and one for globex, and binds each as `alice` under the session `s`.
   `run.sh own-c6-scripted-v2 scripted-v2 cases/c6` answers:
   `CASE FILES REFUSED: /data/tsw/tmp/h430.Bp4fws/cases/c6/identical-names.json: step 1: "shop" is declared twice`
   A case-local name is the workspace id on the wire (the crate's page: "A workspace the case's Binds name"), so two sides of one id cannot be written.

2. One workspace statement and two gateways, `acme` and `globex`, each expected to find its own note alone (`cases/c6r/identical-names-a-root-each.json`; workspace `shop`, principal `alice`, session `s`, lineage `plan`, on both sides). The loader takes it. On one root it fails, as the contract says it must ("Within one data root, two hosts that bind one workspace id with no statement ... reach one memory"):
   `run.sh own-c6r-dev-one-root dev cases/c6r` : `fail step=5 the answer holds 2 results, not 1`
   `run.sh own-c6b-scripted-v2 scripted-v2 cases/c6b` : `"step": 5, "reason": "the answer holds 2 results, not 1"`
   Count of the other organization's records in acme's answer: 1 of 1.

3. The same file on two data roots, through a provider of my own that sends the gateway `globex` and globex's put to a second `BuildProvider` (the README: "A provider of your own implements `Provider`"):
   `run.sh own-c6r-two-dev two-dev cases/c6r` : `fail step=2 the provider stored the memory under another memory's key`
   and the runner's own line: `pairs of the first root: [("mem_e3be6c383d3e3875addd9e17491c1341", 1)]`, `pairs of the second root: [("mem_e3be6c383d3e3875addd9e17491c1341", 1)]`.
   Two roots give two different notes of equal names one key and one revision, which the contract allows ("Within one store, no two records of `memory` share a key") and probe 6.9 of the repository's own target records ("the two notes' keys and revisions are equal"). The run takes a key as one memory of the case, so it refuses the second put.

4. A case that says what probe 4.7 says (a data root each; globex maps the directory of acme's project and reads acme's rule by its key): the loader refuses the Read ahead of any run, on every provider:
   `CASE FILES REFUSED: /data/tsw/tmp/h430.Bp4fws/cases/refused/a-shared-directory-a-root-each-with-a-read.json: step 8: "acme-rule" is live and the binding reaches and sees it, so a Read of its key is not missing`
   The loader's model holds one store. It lets a Find with `count: 0` through (the same file without its last two steps loads) and refuses the Read.

**The prototype.** `outside/h430/second-host/src/two_roots.rs` on the branch `eid-outside/eid-1/outside-h430-usability`: a `Provider` over two providers. A gateway whose case-local name begins `globex`, and a put whose rationale holds `globex`, go to the second root; a workspace statement goes to both; and each key goes to the run with its root's mark ahead of it (`r1.`, `r2.`), which the page of `Provider` allows ("a provider whose sources keep keys of their own maps them to that key in its adapter"). The mark is taken off a key that a request carries. With it:

| case file | two roots, tip's debug build | two roots, release 1's pinned build | two scripted providers | one root (the control) |
| --- | --- | --- | --- | --- |
| `c6r/identical-names-a-root-each.json` (case 6; version 2) | pass | not run: its puts name an author | pass | fail, step 5: "the answer holds 2 results, not 1" |
| `c6r1/identical-names-a-root-each-version-1.json` (case 6) | pass | pass | - | fail on the pinned build, step 5: "the answer holds 2 results, not 1" |
| `c3r/two-organizations-a-root-each.json` (case 3; probes 3.4, 3.5) | pass | pass | pass | fail on the tip's build, step 10: "the answer holds 1 results, not 0" |
| `c4r/a-shared-directory-a-root-each.json` (case 4; probes 4.7, 6.10) | pass | pass | pass | fail on the tip's build, step 6: "the answer holds 1 results, not 0" |

Labels: `own-c6r-two-dev-marked`, `own-c6r1-two-pinned-marked`, `own-c6r1-two-dev-marked`, `own-c6r1-pinned`, `own-c3r-two-dev-marked`, `own-c3r-two-pinned-marked`, `own-c3r-two-scripted`, `own-c3r-dev`, `own-c4r-*` the same four. In each two-root run that passed, the count of the other organization's records that came back is 0, and both roots hold the same key (`mem_e3be6c383d3e3875addd9e17491c1341`, `mem_c5eecd53064e4d7eb4ed76181601228f` and `mem_6e24fd9001c14e86f40a0ca6b79fd5cc` at revision 1 in the three runs of case 6).

**The same by hand, with the documents alone.** The README's walk taken twice, a `contract` directory and a data root for each organization, the same seeding statement but for one word (`runs/walk-two-roots.txt`): both seeds print `{"object_id":"mem_d811162c9a5405c613b8bfdc92466aaf","revision":1}`; acme's reference client reads `"summary":"the harbor opens at six"` and globex's reads `"summary":"the harbor opens at nine"` under that one key. 0 of the other side's records, 2 of 2 clients exit 0.

**Where it stands in the code.** `crates/portable-conformance/src/case.rs`: `WorkspaceStatement` (the name is the id; "is declared twice"), `Case::check` (the refusal "is live and the binding reaches and sees it"); `crates/portable-conformance/src/suite.rs` (the refusal "the provider stored the memory under another memory's key"); `crates/portable-conformance/src/provider.rs`, `Provider::open` ("opens a fresh, empty store for one case": one store). The repository's own target holds the two-root answers as probes 3.4, 3.5, 4.7, 4.8, 6.9 and 6.10 of `crates/daemon/tests/portable_isolation/`, which run on its own harness alone.

**What it means for O2.7.** For the statement: with a root each, every answer of cases 3, 4 and 6 that a case file can ask is the one isolation requires, on the tip and on release 1, judged by the suite's own run and not by a driver of mine. Against it: no published case and no published provider carries these answers to a second host. A host's developer who follows the documents can show "two organizations" and "identical names" only by hand, or by writing the adapter above.

**What I would change.** One of two. (a) Publish the adapter: a provider in the conformance crate that gives a named side of a case a store of its own, with a member of the case file that names the side (a gateway's and a put's `root`, say), the key marks inside it, and the loader's model told that two roots are two stores; then four files like the four above join the published set. (b) Or say in the README's isolation paragraph and on the crate's page that the suite carries one store, that cases 3 and 6 with a root each are held by the daemon crate's target alone, and what a second host does in their place. I wrote no change to the crates.

**Limits.** One host, one run a cell. The tip's build is this checkout's debug `eidnara-host` with a development payload and the test switch `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC`, as the daemon crate's own tests start one; no document gives that start. Both roots ran as one user. The prototype carries a workspace, a put, a correction and a retirement, and no `write`, `capture`, erase or delete. A Read of the other root's key cannot be asked through it: the key is equal, so the Read answers the reader's own text, which the by-hand walk shows.

**Added at 11:44 UTC: the same on the build that the documents give.** Behind the first form of this request I made the tip's build as the README's Install block says (`bun install --frozen-lockfile`, `cargo build --release -p daemon --bin eidnara-host --locked`, `bun run --cwd packages/shm-native build:native`, `bun run build`, `bun run inputs:fetch`, `bun run payload:release`; 2 minutes 10 seconds on this host, `runs/install-build.log`) and handed it to `BuildProvider::new` as the README says: the launcher `packages/host-linux-x64-gnu/payload/bin/eidnara-host` and the start arguments `--payload-dir packages/host-linux-x64-gnu --payload-manifest-digest <the digest of its payload-manifest.json>` (the provider `tip` of my runner; build identity `3ee08a83e427972ceec0e5a37409bdc501a8b46dd8a4d32134baa0389c1b4b2f`). On it, word for word from `runs/tip-runs.txt`:

| case file | two roots (`two-tip-marked`) | one root (`tip`) |
| --- | --- | --- |
| `c6r/identical-names-a-root-each.json` | pass; both roots `mem_e3be6c383d3e3875addd9e17491c1341`, revision 1 | fail, step 5: "the answer holds 2 results, not 1" |
| `c6r1/identical-names-a-root-each-version-1.json` | pass; both roots `mem_6e24fd9001c14e86f40a0ca6b79fd5cc`, revision 1 | fail, step 5: "the answer holds 2 results, not 1" |
| `c3r/two-organizations-a-root-each.json` | pass | fail, step 10: "the answer holds 1 results, not 0" |
| `c4r/a-shared-directory-a-root-each.json` | pass | fail, step 6: "the answer holds 1 results, not 0" |

So the first limit below no longer holds for these four files: they ran on a production-mode build of the tip that the documents alone lead to, beside the debug build.

**Added at 12:15 UTC: the adapter leaves the published sets as they are.** The prototype in its second form (199 lines; it now hands on a `capture` and sends an erase, a caution and a hide to the root that holds the pair, and a delete to both) ran the two published sets on two roots of the README's build of the tip: version 1's 51 files, 42 pass and 9 not served (`pub-v1-two-tip-marked`); version 2's 83 files, 41 pass and 42 not served (`pub-v2-two-tip-marked`). These are the counts of one root (`pub-v1-tip`, `pub-v2-tip`), so a provider of this shape could carry the two-root files beside the published ones in one run. In its first form it failed 7 of version 2's files for what it did not hand on (5 for `capture`, 2 for an erase and a delete); that run's record is replaced by the second form's. The four two-root files pass on it as before. This replaces the last limit above but for the `write`, which no build lists.
