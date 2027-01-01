# Outside seat h572 (explore, fields): the text a host still holds

Research of an outside seat of campaign eid-1, for the source's statement O4.3 ("a read whose expected revision is no
longer current reports the change, so a delayed search result is refreshed and never used as current"). It stands on
the seat's own branch `eid-outside/eid-1/outside-h572-fields` and lands in no ticket's tree.

**The question.** The contract reports a change at a Read of that very pair: `changed` or `missing`. Of a text that a
client holds from a Read it says one thing, in the client rules: it "may stand, for that binding's life alone, beside
a later Find's result that names the same source, key and revision", and "it says what the pair names and not that
the pair is still current". The contract crate's client keeps to that (`crates/portable-contract/src/held.rs`): it
hands a held text out only beside such a result. No later answer of the binding says that a pair it was answered
`content` for has moved. So a host that uses a Read's text later in any other way, and a model that holds it in its
context through the tool mode, use it as current for as many requests as they send, and the contract's cure is a Read
of every held pair before every use, each of which sends the whole text again. Other fields do not leave this to
polling. A processor's cache is told by an invalidation when another core
writes the line (MESI). AFS breaks a callback and NFS version 4 recalls a delegation. A database has
`LISTEN`/`NOTIFY`. Web caching has piggyback server invalidation (Krishnamurthy and Wills, 1998): the server adds to
its next reply the list of what changed among the things this client was given. The last one fits a contract whose
answers are open and whose provider writes one line for each line it is sent. The seat measures the gap on the
default branch's tip and prototypes the member in the gateway.

**The builds.** x86_64 Linux (`uname -m`), 96 cores. Two kinds, each of the tip `e3c773141c` and of this branch's code
at `ed9d64a539`. (1) `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release -p daemon --bin eidnara-host
--locked`: the release profile with debug assertions on, which takes a development payload (the one
`crates/daemon/tests/portable_build.rs` starts); binaries `a5b8fdde30f3...` (tip) and `4440687071d4...`; evidence
`*-tip*` and `*-proto*`. (2) The plain release build on a production payload (`bun scripts/build-host-payload.ts
--release --out <dir> --launcher <binary> --addon <addon> --inputs-dir target/host-inputs`), started with
`--payload-dir` and the manifest's digest; binaries `e5992e8d8dc8...` (tip) and `640067f3aef5...`; evidence
`*-prod-tip*` and `*-prod-proto*`. The eight locked inputs of (2) came from the repository's release
`eidnara-2026.12.29` (`gh release download`, the file `eidnara-host-linux-x64-gnu-0.1.0.tgz`, checked against its
`SHA256SUMS`; its `payload/` files copied to `target/host-inputs/<sha256>` and checked against the lock, 8 of 8), and
not by `inputs:fetch`; the addon is that release's. One daemon a data root; every gateway is the process
`eidnara-host gateway`. No model and no harness take part.

**The prototype** (`crates/portable-gateway`, 453 lines added and 11 removed in 5 source files, comments among them;
its tests are the 172 lines of `crates/daemon/tests/portable_gateway/moved.rs` and 2 lines that name the file).

- A Bind that lists the word `watch` in `operations` asks for it. The word is the seat's own choice. A binding that
  does not list it is served as on the tip: the gateway remembers nothing and asks the daemon nothing more.
- The gateway remembers each pair that such a binding was answered `content` for, with the label of that answer, at
  most 256 of them, in the place of an earlier pair of the same key.
- Each later answer to a Find or a Read of the binding carries, behind its other members, the member `moved` where it
  has an entry to give. An entry holds the pair, a word and no text:
  - `changed`, with the pair that a Read would name (`current`), and `missing`: what a Read of the pair would answer
    now. The pair is then forgotten; the host reads the pair under `current` and is remembered for that one.
  - `content`, with `label` where one stands: a Read would answer the content under another label than the binding
    was answered, as after a person's mark. The pair stays remembered under the new label.
  - `unwatched`: the bound has pushed the pair out, so no later answer tells of it.
  An answer with no entry keeps the tip's bytes.
- What has become of a pair is decided as a Read decides it: one chain lookup of the keys and one read of the heads
  for each 64 pairs, then the Read's own comparison (`at_revision`, `compare`), and the Read's own calls (`judged`)
  for a pair that the two shared calls do not settle.
- The daemon is asked only where the state that the request's own last page named differs from the state at which
  the pairs were last seen to stand: a commit has landed, or the route is served otherwise, as under an archive. The
  page of `kernel.read` names the store's newest commit (`tip`), which the tip's gateway does not read. A request
  whose own work read no page, as a Find with no term, is followed by one read of no row.
- The gateway's own calls mark nothing: a daemon that they find lost is found again by the host's next request, so
  each answer and the gateway's end stand as without them.
- The tool mode adds one sentence to a tool result whose answer holds the member.

**What the runs show** (the seat's requests hold the tables; every figure below is in `evidence/`).

- On the tip, of 13 held pairs that a second gateway corrected (8), retired (4) or an operator erased (1), no answer
  of the holder's next 40 requests told of one; a Find whose query matched the corrected texts named 8 of them at
  their new revision, and nothing told of the 5 that were retired or erased. A Read of each pair reported it
  (`changed` 8, `missing` 5). With the prototype the first later answer named all 13.
- Over 300 generated histories (seed 572) the prototype's member named 2,166 moved pairs at 1,628 probes, each as the
  witness's Read answered it, named no unmoved pair and missed none; on the tip the same probes left 1,884 moved pairs
  untold.
- Behind an operator's erase, archive and delete of the workspace's memory the member named each held pair as the
  witness read it (1, 5 and 5); on the tip none was named.
- With a changer at work while the holder asks, every changed key was told once, none twice, none unmoved; no Read of
  the holder's answered `content` at an old pair after the changer had read `written`, on either build.
- On the fixture daemon (the tests): a record that a disposition hides (`explicit_reject`, `contradict`, `quarantine`)
  is named `missing`, as a Read answers it; a record that is marked stale or disputed is named `content` with the
  label `outdated` or `disputed`; the 257th pair that a binding is answered pushes the first out, which that answer
  names `unwatched`.
- Under an alias that a `reach` mapped, a held pair is named with the alias as its `source`, also in the answer to a
  Find of `memory` alone; behind an `end` of the alias its pairs are forgotten and named by no answer, and a Read of
  one answers `denied` (`alias-proto.json`).
- Past the bound (300 held pairs, 113 moved): 69 were named as moved, the 44 oldest had been named `unwatched` when
  they were pushed out, and none was left with nothing said.
- On the plain release builds with production payloads the counts are the same (13 of 13 against 0 of 13; 2,166 of
  2,166; 230 of 230 changed keys told by the member, a median 5.5 ms behind the changer's `written`, against 99 ms on
  the tip by the holder's own Reads), and the cost figures lie a little lower. A second seed of the histories (7)
  gave 2,146 of 2,146 on the prototype and 1,936 untold on the tip.
- Cost, small texts: reading n held pairs again takes 13 ms and 9,564 bytes at n = 32 and about 100 ms and 76,972
  bytes at n = 256. The prototype adds nothing to a request whose own work reads a page while nothing was committed,
  0.15 ms to one that reads none, and about 2 ms (n = 32) to about 11 ms (n = 256) once where the store's commit
  sequence moved. With texts of 100,000 bytes that last figure is about 11 ms (n = 32) and 75 to 94 ms (n = 256),
  since the read of the heads carries their text from the daemon.

**Files.**

- `rig.ts`: a daemon on a data root of its own, gateways as child processes, the bytes and the time of each line.
  Adapted from the rigs of the outside seats h478 and h499. `bound(root, workspace, principal, true)` lists `watch` in
  the Bind; `H572_NO_WATCH=1` leaves the word out of every Bind.
- `smoke.ts`: the first run of the rig.
- `told.ts`: n held pairs, a quarter corrected, an eighth retired and one erased behind the holder's back, then 40
  other requests of the holder: the first answer that names each moved pair, the first Find whose results name its key
  at another revision, the pairs named `unwatched`, and a Read of every pair at the end.
- `differential.ts`: generated histories (a seed), with a witness gateway that reads every held pair behind each probe.
- `operator.ts`: the operator's `erase-record`, `archive`, `restore` and `delete-memory` behind a holder.
- `race.ts`: a changer at work while the holder asks without a pause.
- `cost.ts`, `table.ts`: the milliseconds and bytes by text size and count of held pairs, and the table of several
  runs with the spread of each build's own runs.
- `tools.ts`: the tool mode, called by a script in a model's place: what a tool result holds behind the changes.
- `v1.ts`: the member on a binding of version 1. `bindanswer.ts`: Bind's answer to a Bind that lists the word.
- `alias.ts`: a pair held under an alias that a `reach` mapped, and behind an `end` of that alias.
- `evidence/`: `*-tip*` from the tip's build and `*-proto*` from the prototype's, `*-prod-*` from the plain release
  builds on production payloads (`cost-table-prod.md` is their table); `told-proto-unwatched-n32.json`
  and `cost-proto-unwatched-run1.json` are the prototype bound without the word; `told-proto-n300.json` is the run
  past the bound of 256; `cost-table.md` is `table.ts` over the six cost runs and the control; `checks.txt` holds the
  repository's checks on the branch's code and on the prototype's first form, and the two planted defects.

**To run it again.**

```
S=$(mktemp -d "$TMPDIR/h572.XXXXXX")
CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo build --release -p daemon --bin eidnara-host --locked
cd research-outside/h572-held-text
export PATH=/opt/node/line-24/bin:$PATH H572_SCRATCH=$S H572_HOST=$PWD/../../target/release/eidnara-host
bun told.ts evidence/told-proto-n32.json 32 40
bun differential.ts evidence/differential-proto-seed572.json 300 572
bun operator.ts evidence/operator-proto.json
bun race.ts evidence/race-proto-m256.json 256 6 7
bun cost.ts evidence/cost-proto-run1.json 15 small,large 1,8,32,128,256
bun tools.ts evidence/tools-proto.json
cargo test -p daemon --test portable_gateway --locked moved::
```

A build of the tip takes the same lines and answers each Bind that lists `watch` as one that does not. With
`H572_PAYLOAD_DIR` and `H572_PAYLOAD_DIGEST` the rig starts the production payload they name, which a plain release
build takes.

**The words the contract would take** (the seat's own choices are marked as such).

- Bind: a word of `operations` by which the host asks for the member (`watch` here, the seat's choice), and the same
  word among the `operations` of the capability of `memory`, so that a client sends it only to a build that lists it.
  The prototype leaves Bind's answer as it is.
- Find's and Read's answers: the member `moved`, a list of entries `source`, `key`, `revision`, `outcome` and, beside
  `changed`, `current` with `key` and `revision`, and beside `content`, `label` where one stands (the names are the
  seat's choice). `changed` and `missing` say what a Read of the pair would answer, at the state the provider judged
  it at; `content` says that a Read would answer under another label; `unwatched` says that the provider follows the
  pair no more. An entry is no confirmation of a pair that it does not name beyond that state.
- The caller's action: for `changed`, stop using the held text as current and read the pair under `current`; for
  `missing`, drop the key; for `content`, use the held text as the label asks; for `unwatched`, read the pair again
  before using its text. A pair named `changed` or `missing` is not named again until a Read has answered `content`
  for it anew.
- Client rules: the sentence "Content it holds from a Read of the binding may stand" gains its counterpart, that a
  held text named by `moved` no longer stands as it was read.
- What no answer reveals: an entry names only a pair that the binding was answered `content` for, and says of it what
  a Read of the binding would say, so a record that the binding may not see answers `missing` there as in a Read.
- Timing: a request of a binding that listed the word can take longer where anything was committed in the store since
  the binding's last answer, in any workspace, by the time of one lookup and one read of the held heads.
- The conformance crate: its strict reading fails a build whose answer holds a member that the contract crate's
  decoding does not keep (`evidence/checks.txt`, the first form), so the member lands in `FindAnswer` and `ReadAnswer`
  of `crates/portable-contract` with the document and the TypeScript peers, as the repository's rule for wire shapes
  says. The prototype adds the bytes at the gateway's serving layer, behind the Bind word, so every case of the
  repository, none of which lists the word, is answered as on the tip.

**Limits.**

- One host, one run of each correctness program on each final build but the cost runs (three a build) and the
  histories (two seeds); the cost figures are medians of 15 rounds, and the spread of one build's own runs reached 14
  percent for small texts (the tip) and 46 percent for large ones (the prototype's figure behind a move at n = 256)
  on the builds with debug assertions, and 19 and 17 percent on the plain release builds.
- Two binaries of nearly the same code differ by more than one binary's runs do: on the plain release builds the
  prototype's binary read large texts up to a fifth faster than the tip's, with the word in its Bind and without. So
  the figures say nothing of a gain in a Read or a poll; the comparison rests on the columns that differ by a factor.
- The changes run on a real build are a correction, two corrections, a retirement, a new record, a neighbour's new
  record, and the operator's erase, archive, restore and delete; on the fixture daemon, by the tests, a mark (stale,
  disputed) and a hide (rejected, contradicted, quarantined). A merge, a fold, an expiry and a record whose label is
  taken away were not run. Memory turned off under a binding was not run either; the contract reads the setting when
  the binding is made and at no later time.
- The member is told with an answer, so a host that sends nothing is told nothing; it bounds the wait to the host's
  next Find or Read and does not close the time between that answer and the use.
- The read of the heads carries their text from the daemon, so the cost where the store's sequence moved grows with
  the held texts' bytes; a read by id that answered no text would remove that part. Not built.
- The first test holds the member to one history of eight records and the second to the bound; the second takes
  about half a minute, since it writes 257 records. The differential run on a real build is the wider check, and it
  is a program of the seat's, not a test of the repository.
- A model's use of the tool mode's sentence was not measured: no model was called.
