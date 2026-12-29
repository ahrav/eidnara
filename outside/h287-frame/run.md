# The run, in order

Every command was run on 29 December 2026 on an x86_64 host (96 cores) against two release builds: `tip`, the default
branch at `205b64e834caa1d9c08e52d30074ec28073fe817`, and `draft`, the head of `eid/eid-1/2269-archive-restore` at
`e0b02f8f97cbee526b4c529927aac841c178cc39` in a worktree of its own. `T` is this directory, `R` the checkout of the
build, `S` a scratch directory of at most 60 bytes; each build has a scratch of its own (`H287_SCR`).

```bash
export PATH=/opt/node/line-24/bin:$PATH
export H287_SCR=<scratch of this build>; S=$H287_SCR; export H287_REPO=<checkout of this build>; R=$H287_REPO
T=<the tip's checkout>/outside/h287-frame

# the build and what the scripted sessions need (the draft with CARGO_TARGET_DIR at the tip's target)
(cd $R && cargo build --release -p daemon --bin eidnara-host --locked && cargo build --release -p shm-native --locked)
(cd $R && cp -f <target>/release/libshm_native.so packages/shm-native/shm_native.node && bun install --frozen-lockfile && bun run build)
(cd $R && bun $T/stage-payload.ts $R <the built eidnara-host> $S/build)

# the daemon's own configuration, the fixture, the two folders of one name, the data root
mkdir -p $S/home/.config/eidnara $S/fx && mkdir -m 700 $S/r1
echo '{ "source_capture": { "enabled": true }, "history_summarizer": { "model": "faux/faux-model" } }' > $S/home/.config/eidnara/eidnara.jsonc
cp $T/fixture/* $S/fx/
$T/mkws.sh $S/w/acme/app; $T/mkws.sh $S/w/zeta/app
. $T/env.sh; host r1 start --payload-dir $S/build --payload-manifest-digest $DIGEST < /dev/null

# B first, alone; its session gone deleted; the baseline twice, one restart apart
$T/fill.sh r1 zeta $S/w/zeta/app tenant-zeta seed; $T/fill.sh r1 zeta $S/w/zeta/app tenant-zeta days
(cd $R && HOME=$S/home bun $T/wire.ts $S/r1/eidnara/run/connection.json $S/w/zeta/app pi gone '{"method":"session.delete"}')
host r1 stop; $T/snap.sh r1 b0; host r1 start < /dev/null; sleep 20; host r1 stop; $T/snap.sh r1 b1; host r1 start < /dev/null

# the walks of A; o2 and o4 on roots of their own, copied from a snapshot
$T/walk.sh r1 o1 create write bulk reach copy erase sessiondelete delete create                        # tip
$T/walk.sh r1 o1 create write bulk show archive restore reach copy erase sessiondelete delete create   # draft
cp -a $S/snap/o1-03-bulk.r/root $S/r2; host r2 start < /dev/null
$T/walk.sh r2 o2 idle delete erase create sessiondelete reach                                          # tip
$T/walk.sh r2 o2 idle archive erase delete restore create                                              # draft
host r2 stop; mv $S/r2 $S/r2m; host r2m start < /dev/null; sleep 20; host r2m stop; $T/snap.sh r2m o2-07-moveroot
cp -a $S/snap/b1/root $S/r4; host r4 start < /dev/null
$T/walk.sh r4 o4 idle create bulkbig delete create2                                                    # tip

# draft with ranked search: the payload with the model, the admission pair of the example, a root from the snapshot behind A's writes
(cd $R && bun scripts/build-host-payload.ts --release --out $S/../fpd --launcher <the built eidnara-host> --addon packages/shm-native/shm_native.node --inputs-dir <the tip's checkout>/target/host-inputs)
(cd $R && cargo build --locked -p daemon --example search_admission_records --features direct-host-fixture)
<target>/debug/examples/search_admission_records $S/../fpd/payload/model/gte-modernbert-base-f32/manifest.json $S/../adm
cp -a $S/snap/o1-02-write.r/root $S/r3
host r3 install-search-admission $S/../adm/runtime-manifest.json $S/../adm/campaign-evidence.json
host r3 start --payload-dir $S/../fpd --payload-manifest-digest <sha256 of its payload-manifest.json without the last byte> < /dev/null
$T/walk.sh r3 o3 idle archive rebuild restore rebuild erase rebuild delete rebuild

# the names of A and B (seeds: the two folders, unmapped:tenant-acme, unmapped:tenant-acme-next, literal:acme-day-1, literal:acme-day-2;
# the folder of B, unmapped:tenant-zeta, literal:zeta-day-1, literal:zeta-day-2), then the tables
$T/tables.sh tokens; $T/show.sh $S/table-o1.tsv; $T/mdtable.sh o1 b1

# B's fifty questions: the first snapshot three times (idle spread), every other once
$T/askall.sh b1 <the steps of o1 and o2>; $T/askall.sh o3-01-idle <the steps of o3>; $T/askall.sh o4-01-idle <the steps of o4>
H287_WAIT=10 $T/asksnap.sh o4-04-delete zeta $S/w/zeta/app tenant-zeta w1        # behind a large store's open
H287_OC=1 H287_WAIT=10 $T/asksnap.sh b1 zeta $S/w/zeta/app tenant-zeta c1        # with the OpenCode plugin's fifty searches
(cd $R && bun $T/times.ts $S/snap/<snapshot>/answers-zeta.<run>); $T/anscmp.sh <answers before> <answers after>
for s in o4-01-idle o4-02-create o4-03-bulkbig o4-04-delete o4-04-delete.r o4-05-create2.r; do $T/startprobe.sh $s 1; done
$T/objects.sh $S/snap/<snapshot>
```

The control pair of finding 1 (a deleted session's id): `results/f1-deleted-session-id.txt` gives its commands.

## The prototype of one operation (a version 2 Find of a principal with a record of its own)

The branch's commit "Prototype: a matching walk reads two admitted scopes by their own rows" changes
`crates/kernel/src/admission.rs`. Its build is staged beside the tip's and started on copies of the tip's snapshots:

```bash
(cd $R && cargo build --release -p daemon --bin eidnara-host --locked && bun $T/stage-payload.ts $R target/release/eidnara-host $S/../pp/build)
PD=<sha256 of $S/../pp/build/payload-manifest.json without the last byte>
export EHOST=$S/../pp/build/payload/bin/eidnara-host H287_START_ARGS="--payload-dir $S/../pp/build --payload-manifest-digest $PD" H287_WAIT=10
$T/asksnap.sh o4-03-bulkbig zeta $S/w/zeta/app tenant-zeta q1        # and o4-01-idle three times, o5-02-bulkbig, o4-04-delete, b1
# the differential: a root with pat's own records written in turn with shared ones (results/prototype-differential.txt)
$T/diffprobe.sh d0 $S/diff-tip; $T/diffprobe.sh d0 $S/diff-proto --payload-dir $S/../pp/build --payload-manifest-digest $PD
cargo test -p kernel --test kernel_matching --locked; cargo test -p kernel --lib --locked; cargo test -p daemon --test kernel_routes --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo fmt -p kernel -- --check
RUSTDOCFLAGS="-D warnings" cargo doc -p kernel --no-deps --all-features --locked
```
