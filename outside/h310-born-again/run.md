# The run, in order

Every command was run on 30 December 2026 between 02:50 and 04:35 UTC on an x86_64 host (96 cores) against a release
build of the default branch at `2879a144648bdb7da350e20e5b337a0eb3131741` (`tip`) and against a release build of this
branch's prototype commit (`proto`). `T` is this directory, `R` the checkout, `S` a scratch directory of at most 60
bytes.

```bash
export PATH=/opt/node/line-24/bin:$PATH
export H310_SCR=<a scratch directory of your own, at most 60 bytes>; S=$H310_SCR
export H310_REPO=<the checkout>; R=$H310_REPO; T=$R/outside/h310-born-again

# the build and what the scripted Pi sessions need
(cd $R && cargo build --locked --release -p daemon --bin eidnara-host && cargo build --locked --release -p shm-native)
(cd $R && cp -f target/release/libshm_native.so packages/shm-native/shm_native.node && bun install --frozen-lockfile && bun run build)
(cd $R && bun $T/stage-payload.ts $R $R/target/release/eidnara-host $S/build)

# the daemon's own configuration, the fixture, the three repositories, the base data root
mkdir -p $S/home/.config/eidnara $S/fx && mkdir -m 700 $S/b0
echo '{ "source_capture": { "enabled": true }, "history_summarizer": { "model": "faux/faux-model" } }' > $S/home/.config/eidnara/eidnara.jsonc
cp $T/fixture/EVIDENCE.md $S/fx/
$T/mkws.sh $S/w/acme/app; $T/mkws.sh $S/w/zeta/app
# the second holder's repository, another first commit: a README alone, `git init`, one commit, at $S/w/acme/app.second
. $T/env.sh; hstart b0

# the first holder (acme, markers kesh) and the neighbour (zeta, markers zorn), then the base snapshot
$T/first.sh b0 acme $S/w/acme/app tenant-acme kesh ""
$T/first.sh b0 zeta $S/w/zeta/app tenant-zeta zorn z
hstop b0; mkdir -p $S/snap; cp -a $S/b0 $S/snap/base
# the keys of the first holder's thirty memories: $S/life/b0-acme/keys.tsv, one line a memory
#   <road> <nn> mapped|unmapped <object id> <revision>
# from first.log (roads a, b), main1.out.json (road c) and one Find with its Reads (road d)

# the neighbour's control: two copies of the base, asked and dumped with no act between (equal byte for byte)
cp -a $S/snap/base $S/nb0; hstart nb0; $T/neighbour.sh ask nb0 $S/ans/base; hstop nb0
$T/neighbour.sh rows $S/nb0 $S/ans/base/zeta-rows.txt; rm -rf $S/nb0        # and once more as nb1, base2

# the nine lives on the tip's build; each is `run.sh <tag> <ending> once|restart`
$T/all.sh            # e0 none, r1 retire, x1 erase, d1 delete, d2 delete restart, s1 sessiondelete,
                     # s2 sessiondelete restart, ds1 delete+sessiondelete, ds2 delete+sessiondelete restart
# the small questions on a copy of the base
cp -a $S/snap/base $S/pb; hstart pb; $T/probes.sh pb $S/ans/probes; hstop pb; rm -rf $S/pb

# the prototype: this branch's commit built, staged beside the tip's, and the nine lives again
(cd $R && cargo build --locked --release -p daemon --bin eidnara-host && bun $T/stage-payload.ts $R target/release/eidnara-host $S/build-proto)
H310_BUILD=$S/build-proto $T/all-proto.sh

# the first holder returns: each ending again on the tip's build, its own session files opened again, and a root made anew
$T/all-return.sh; $T/return-facts.sh $S/ans t-e0 t-x1 t-d1 t-d2 t-s1 t-s2 t-ds1 t-ds2 t-new
# a session id that the first project deleted, used by the neighbour's project (three lives)
$T/cross.sh $S/ans/cross
# the rules that waited, behind 0, 8, 29 and 31 days of a store that did not run (their rows' times set back in a copy)
$T/waited.sh $S/ans/waited 0 8 29 31
# the same id with no delete, once the first session's lineage row has run out (its times set back 31 days in a copy)
$T/aged.sh $S/ans/aged
# two more small questions, each on a copy of the base of its own
$T/probes2.sh $S/ans/probes
# the records as they stand under results/
$T/collect.sh $T/results

# a second run of the tip's lives and of the returns, and the scan by `strings -a` beside `grep -a`
$T/all-again.sh; $T/table.sh $S/ans e0 r1 x1 d1 d2 s1 s2 ds1 ds2 | diff - $T/results/facts-tip.tsv
$T/strings.sh $S/snap/base kesh

# the checks of the prototype
cargo test -p portable-gateway --lib --locked
cargo nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle
cargo clippy -p portable-gateway --all-targets --all-features --locked -- -D warnings
cargo fmt -p portable-gateway -- --check

# the failing test of the store alone (it fails on the default branch; the request on the deleted session id says why)
cargo test -p memory-store --locked --test session_id_used_again
```

`results/tip/<life>/` and `results/proto/<life>/` hold, for each life: `ending.log` (the commands that ended the first
holder and their output), the second holder's answers (`gw-*.out` ahead of its own writes, `gw2-*.out` behind them,
`tools.out`, `pi-*.out.json`, `pi-*.last-request.json`, `*.extract-requests.json`, `seed-*.out`), `counts.tsv`
(distinct markers by road in each answer file), `scan.tsv` (the files of the stopped data root that hold a marker of the
first holder), `rows.txt` and `neighbour.txt`. A first run of the nine lives, with another list of calls in the session
that uses the first holder's call ids, is kept on the seat's host under `~/research/outside/` and not here.
