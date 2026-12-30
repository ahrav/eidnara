# Twins at the same instant (outside seat h320, campaign eid-1)

Two users, and two organizations, whose every name is equal byte for byte, driven at once with the order of their
steps controlled, and asked afterwards what each holds of the other. This directory holds the rig and the records of
that run on a release build of the default branch at `b21f05bf558642a77bf1a5bd2bcac7c3a56ed14a` (x86_64 Linux,
30 December 2026, 05:07 to about 08:30 UTC), and of the same meetings on the branch's three prototype commits.

Nothing here is part of the product and no gate runs it. It stands on this branch as the evidence of the seat's bet.
The scripted Pi session (`piday.ts`), the gateway's and the tool mode's clients (`gw.ts`, `tools.ts`), the raw request
over a plugin's route (`wire.ts`), the staging of a payload (`stage-payload.ts`) and the project fixture (`mkws.sh`,
`fixture/EVIDENCE.md`) descend from seat h310's `outside/h310-born-again/` (and h287's and h265's before it). The
schedule runner, the census and the meetings are new here.

## The idea

A database tests isolation by stepping two sessions through a written schedule and comparing what each saw. `duo.sh`
does that for two tenants of this product: a twin is a scripted Pi session with the product's own extension in
process; its steps are cut into segments; a schedule file lets one twin pass a gate, lets its model's answer go, stops,
continues or kills its process, restarts the daemon or sends a command, line by line. A kernel lists its global tables
and asks of each what its key is; `shared.sh` lists by measurement the places that both twins' process trees named
under `strace -f`, and `results/keys-by-reading.md` holds the keys of the daemon's tables as a reading of the sources.

## What is here

| File | What it does |
| --- | --- |
| `env.sh` | sourced by every script: `H320_SCR` a scratch directory (at most 60 bytes), `H320_REPO` the checkout, `H320_BUILD` a staged build |
| `duo.sh` | two twins in flight at once, stepped by a schedule; its head lists the schedule's words and the twins' variables |
| `meetings/` | the twins' segments (`<name>.a.json`, `<name>.b.json`) and the schedules (`<name>.sched`) |
| `meet1.sh`, `meet2.sh` | the first two meetings as they were run before `duo.sh` stood: open, capture, call, note, look; and the block |
| `ask2.sh` (`ask.sh` for `meet1.sh`) | every reader asked as each twin for both marks: gateway under versions 1 and 2, tool mode, a new Pi session |
| `requests.sh`, `count.sh`, `scan.sh`, `rows.sh` | the marks in each model request, in each answer file, in each file of a data root, in each row of the two stores |
| `org.sh`, `shared.sh` | two data roots with a daemon each under `strace -f`, and the places both named |
| `gwrace.sh` | two seeding puts under one name started by one file, round after round |
| `ocduo.ts` | two real OpenCode servers (the repository's end-to-end harness) with a counting mock provider each, on one daemon |
| `foldreal.sh` | a folded history (twenty segments seeded with the repository's `eval_runner scale-seed`, served by the release build) and a second user of its session id |
| `fold.sh`, `fold2.sh`, `fixture.ts`, `mksession.ts` | the same on the repository's direct-host fixture, and two folds that its scripted summarizer makes while both users are in flight |
| `repeat.sh`, `rootsrace.sh` | the three meetings behind the first findings, three times each; two roots under one session id in the same instant, twenty times |
| `collect.sh` | the small records of each run as they stand under `results/` |
| `results/` | one directory a run; `repeat/facts.txt`; the two readings of the sources |

A's texts carry `mirk<road><nn>`, B's `dovo<road><nn>`: `d` a typed rule, `c` the memory tool, `e` a note, `f` a to-do
entry, `a` and `b` seeding puts for the workspace and for one principal, `g` a bulk message.

## The run, in order

```bash
export PATH=/opt/node/line-24/bin:$PATH
export H320_SCR=<a scratch directory of your own, at most 60 bytes>; S=$H320_SCR
export H320_REPO=<the checkout>; R=$H320_REPO; T=$R/outside/h320-twins
(cd $R && cargo build --locked --release -p daemon --bin eidnara-host && cargo build --locked --release -p shm-native)
(cd $R && cp -f target/release/libshm_native.so packages/shm-native/shm_native.node && bun install --frozen-lockfile && bun run build)
(cd $R && bun $T/stage-payload.ts $R $R/target/release/eidnara-host $S/build)
mkdir -p $S/home/.config/eidnara $S/fx
echo '{ "source_capture": { "enabled": true }, "history_summarizer": { "model": "faux/faux-model" } }' > $S/home/.config/eidnara/eidnara.jsonc
cp $T/fixture/EVIDENCE.md $S/fx/; $T/mkws.sh $S/w/acme/app; $T/mkws.sh $S/w/zeta/app
cd $T
./meet1.sh m1 same; ./meet1.sh m1own own                       # open, capture, call, note and list, look
./meet2.sh m2 same ab; H320_RESTART=1 ./meet2.sh m2r same ab    # the block, and behind a restart of the daemon
m() { ./duo.sh "$1" meetings/$2.a.json meetings/${4:-$2}.b.json meetings/$3.sched; }
H320_HELD=a m del1 delete delete                                # a capture and a delete
H320_HELD=a H320_SA=main-a H320_SB=main-b m del1own delete delete-own
m todo1 todo todo; H320_HELD=a m kill1 kill kill
H320_ASK=0 m note note note; H320_ASK=0 m note-otherid note note note-otherid; H320_ASK=0 H320_SB=main-b m note-own note note
H320_PA=- H320_PB=- H320_DB=$S/w/zeta/app m rseq roots roots-seq   # two roots, one after the other
H320_ASK=0 H320_PA=- H320_PB=- H320_DB=$S/w/zeta/app m ronce1 roots roots-once   # and in the same instant (three times)
H320_SA=main-a H320_SB=main-b m stop-own stop stop; H320_SA=main-a H320_SB=main-b m wipe1 wipe wipe
H320_ASK=0 m big1 big big                                       # the twins' files are made as big.sched says
./org.sh org1                                                   # two data roots under strace
./gwrace.sh <a running root> 40 $S/ans/gwrace                   # two writes under one key, 40 rounds
(cd $R && HOME=$S/home bun $T/ocduo.ts $S/<root>/eidnara/run/connection.json $S/w/acme/app $S/ans/oc1)
./repeat.sh 3; ./rootsrace.sh 20
# the folded history: two examples of the daemon crate, built from the same commit, seed the store and are the fixture
(cd $R && cargo build --locked -p daemon --features direct-host-fixture,eval-runner --example direct_host_fixture --example eval_runner)
for s in "fr1 own ab twin-1" "fr1own own ab twin-2" "fr1copy copy ab twin-1" "fr1ba own ba twin-1"; do ./foldreal.sh $s; done   # the release build
H320_PA=- H320_PB=- ./foldreal.sh fr-noname own ab twin-1
for s in "f1 own ab twin-1" "f1own own ab twin-2" "f1copy copy ab twin-1" "f1ba own ba twin-1"; do ./fold.sh $s; done              # the fixture
./fold2.sh g1 fold-both twin-8; ./fold2.sh g2 fold-both; ./fold2.sh g3 fold-flight                                              # two folds
H320_PAD_B=480 ./fold2.sh g4own fold-flight twin-8; H320_PAD_B=480 ./fold2.sh g4 fold-flight
./collect.sh $T/results
# the prototype: this branch's commits built and staged beside the tip's, and the meetings again: p-* on the first two
# (the ledger's scope, the delete's question), q-* on all three (with the reader asked at the pass and at the notes)
(cd $R && cargo build --locked --release -p daemon --bin eidnara-host && bun $T/stage-payload.ts $R target/release/eidnara-host $S/build-proto)
export H320_BUILD=$S/build-proto   # then note, del1, del1own, delete-self, the same without a principal, meet1.sh, meet2.sh, foldreal.sh
# and, with the two examples built from the prototype's sources, fold2.sh as q-g4 and q-g2
```

`wipe.sched` and the readers name the seat's scratch directory where a command needs a path; the records under
`results/` write `<scratch>` in its place.

## What a pass leaves unestablished

One host. Each meeting ran once unless `results/repeat/facts.txt` or the request table says more. The model is
scripted: it answers capture's request in capture's own form and nothing else. On the release build no summarizer and
no review ran: its folded history is seeded. The two folds ran on the fixture, whose summarizer is scripted and writes
no text of the messages into the block. OpenCode ran with its own session ids alone,
and capture did not run on that road. A mark is searched as plain bytes. The census sees the places that these lives
touched.
