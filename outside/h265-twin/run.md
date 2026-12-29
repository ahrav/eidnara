# The run, in order

Every command was run on 29 December 2026 on an x86_64 host against a release build of the default branch at
`dd127a156a0635b4c972fb51051c6f705da26207`. `T` is this directory, `R` the checkout, `S` the scratch directory.

```bash
export H265_SCR=<a scratch directory of your own, at most 60 bytes>; S=$H265_SCR
R=<the checkout>; T=$R/outside/h265-twin; export H265_REPO=$R
export PATH=/opt/node/line-24/bin:$PATH

# the build and what the scripted sessions need
(cd $R && cargo build --release -p daemon --bin eidnara-host --locked)
(cd $R && bun install --frozen-lockfile && bun run --cwd packages/shm-native build:native && bun run build)
(cd $R && bun $T/stage-payload.ts $R $R/target/release/eidnara-host $S/build)

# the daemon's own configuration, the fixture, the workspaces, the data roots
mkdir -p $S/home/.config/eidnara $S/fx && mkdir -m 700 $S/r1 $S/r2 $S/r3
echo '{ "source_capture": { "enabled": true } }' > $S/home/.config/eidnara/eidnara.jsonc
cp $T/fixture/* $S/fx/
$T/mkws.sh $S/w/acme/app; $T/mkws.sh $S/w/zeta/app
. $T/env.sh
for r in r1 r2 r3; do host $r start --payload-dir $S/build --payload-manifest-digest $DIGEST < /dev/null; done

# the day, the same for each workspace: A and B on root 1, B alone on root 2
$T/seed.sh r1 acme $S/w/acme/app tenant-acme;  $T/seed.sh r1 zeta $S/w/zeta/app tenant-zeta
$T/day.sh r1 acme $S/w/acme/app pi acme-day-1 $S/fx/pi-day-1.json
$T/day.sh r1 zeta $S/w/zeta/app pi zeta-day-1 $S/fx/pi-day-1.json
$T/day.sh r1 acme $S/w/acme/app oc day-1-oc $S/fx/oc-day-1.json
$T/day.sh r1 zeta $S/w/zeta/app oc day-1-oc $S/fx/oc-day-1.json
$T/day.sh r1 acme $S/w/acme/app pi acme-day-2 $S/fx/pi-day-2.json
$T/day.sh r1 zeta $S/w/zeta/app pi zeta-day-2 $S/fx/pi-day-2.json
$T/day.sh r1 acme $S/w/acme/app pi standup $S/fx/pi-standup.json
$T/day.sh r1 zeta $S/w/zeta/app pi standup $S/fx/pi-standup.json
# root 2: seed.sh and the four day.sh lines of zeta, with r2 in the place of r1

# the baseline twice, one restart apart, and the root that holds B alone
host r1 stop; $T/snap.sh r1 base1; host r1 start < /dev/null; sleep 20; host r1 stop; $T/snap.sh r1 base2
host r2 stop; $T/snap.sh r2 solo

# the names of each workspace: the directory, the unmapped id, its session ids, and the scan records' scope keys
# (seeds-A.txt and seeds-B.txt, one name a line; see tokens.ts), then
bun $T/tokens.ts $S/snap/base2 $S/fx/tok $S/fx/seeds-A.txt $S/fx/seeds-B.txt

# each act on A alone, then: host r1 stop; $T/snap.sh r1 <name>; host r1 start < /dev/null
host r1 workspace show --workspace acme --directory $S/w/acme/app          # and list, status, export, archive, transfer
host r1 workspace erase-record --workspace any --directory $S/w/acme/app --key <object id> --operator op-h265
host r1 workspace delete-memory --workspace any --directory $S/w/acme/app --operator op-h265
host r1 workspace delete-memory --workspace tenant-acme --operator op-h265
bun $T/wire.ts $S/r1/eidnara/run/connection.json $S/w/acme/app pi standup '{"method":"session.delete"}'
$T/seed.sh r1 acme $S/w/acme/app tenant-acme                                # the second life under the old names

# after each act
bun $T/compare.ts $S/snap/<before> $S/snap/<after> $S/fx/tok $S/snap/<after>/vs-<before>   # exit 1: the control changed
$T/asksnap.sh <after> zeta $S/w/zeta/app tenant-zeta
$T/anscmp.sh $S/snap/base2/answers-zeta $S/snap/<after>/answers-zeta
$T/table.sh $S/fx/tok base2 base1 base2 <the snapshots in order>
```

The second fixture, with a search projection, takes the payload of `bun run inputs:fetch` and
`bun scripts/build-host-payload.ts --release --out $S/fullpayload`, the admission pair of
`cargo build --locked -p daemon --example search_admission_records --features direct-host-fixture`
(`target/debug/examples/search_admission_records $S/fullpayload/payload/model/gte-modernbert-base-f32/manifest.json $S/admission`)
and `host s1 install-search-admission $S/admission/runtime-manifest.json $S/admission/campaign-evidence.json`.

The outputs of the seat's own run stand under `~/research/outside/` on its host.

The third fixture, with a model that reads what was typed: a second home whose `eidnara.jsonc` holds
`{ "source_capture": { "enabled": true }, "history_summarizer": { "model": "faux/faux-model" } }`, then
`export H265_HOME=$S/home2 H265_PIDAY=$T/piday-extract.ts` ahead of `day.sh` and `asksnap.sh`, and the steps
`fixture/pi-day-1w.json` and `pi-day-2w.json`, which end in a wait for the queue to be worked.
