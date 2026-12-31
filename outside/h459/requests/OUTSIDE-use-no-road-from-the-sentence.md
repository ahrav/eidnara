OUTSIDE use: from the README's sentence on `live_question` to a first printed line: seven steps, four dead ends, and one step that no document names

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h459 (use, ergonomics, for the source's statement O3.4), x86_64, 16:59 to 17:03 UTC on 31 December, on the
default branch at `d515c65a30`. I sat in the place of an engineer who has walked the README's section "The contract
release's pinned build" as far as its reference client and reads the sentence that #2639 added there (line 1217):

> The example `live_question` asks one question over the memory and over the records that a service of the host's
> own gives for one person, and reads each result again before it prints it, and needs a gateway built from this
> checkout's source.

That sentence is all that a published document says of the one program that shows the source's statement O3.4 met:
`grep -c live_question` gives 1 for `README.md` and 0 for every file under `docs/`. The sentence held in every run
(each result was read again: two `record` requests and three Reads in c01; the pinned build's gateway is refused,
W4). What it leaves to the reader:

| step | what the documents give | what I did, and what answered |
| --- | --- | --- |
| 1. Build the example | no command; line 1272 has one for `reference_client` | by that line's form, `cargo build -p portable-conformance --example live_question`: 9.3 s |
| 2. Learn its arguments | nothing | no argument, and `--help`: `usage: live_question <service address> <person> <workspace> <query> <gateway program> [<gateway argument>...]`, status 2 |
| 3. Have a service to ask | nothing; the form of the service is in the head comment of `crates/portable-conformance/examples/live_question.rs` alone, and the one service in the repository is held inside a test's process (`serve` in `crates/daemon/tests/portable_gateway/live_question.rs`) | wrote one from the comment: 108 lines of TypeScript (`~/research/outside/svc.ts`) |
| 4. Have "a gateway built from this checkout's source" | the sentence; Install's first command builds the program | `cargo build --release -p daemon --bin eidnara-host --locked`: 1 min 51 s |
| 5. Have a daemon that this gateway binds to | "start the daemon of the gateway's own build with its `--payload-dir`" (the bullet "The gateway"); the one road to a payload directory is Install, with the addon, `bun run inputs:fetch` ("about 600 MB") and `bun run payload:release` | four dead ends, below; then a payload directory staged by a script of my own |
| 6. Put a memory in | the README's seeding statement | as given; it printed the `object_id` |
| 7. Ask | nothing | `live_question 127.0.0.1:47101 ada ws-1 harbor <the staged eidnara-host> gateway`: the first line, at 17:03:04 UTC |

**The four dead ends of step 5, each as it answered.**

- W4, the pinned build's gateway, which the walk has running at that sentence (the sentence says it will not do):
  `{"event":"answered","request_id":"c1","outcome":"unsupported_version",…}` and `live_question: the Bind was
  refused; see the gateway's log`, status 1. The service had been asked `access` and `records` by then.
- W5, the gateway built from this checkout's source, as the sentence asks, beside the walk's running daemon:
  `{"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"another_build",…}`,
  `{"event":"another_build","message":"the daemon under this data root is of another build: stop it and start this
  build's"}` and the same phrase, status 1. So the sentence's "a gateway" is a gateway and a daemon.
- W6, `eidnara-host start` of the source build under the walk's data root: `eidnara-host: native_payload_missing:
  another build staged the current payload: its release contract is not this build's: …/pin/data/eidnara/lifecycle`,
  remediation `install_native_payload`; and with `--payload-dir target/release`: `eidnara-host: native_payload_invalid:
  --payload-dir requires --payload-manifest-digest in a release build`, remediation `reinstall_eidnara`. A cargo build
  makes no payload directory and no manifest, and the README names no way to make one for it but Install.
- W7, Install's payload step by itself, `bun scripts/build-host-payload.ts --release`: `eidnara-host payload: no
  locally compiled release shm_native addon found; run `bun run --cwd packages/shm-native build:native` first`,
  status 1. Behind the addon stands `bun run inputs:fetch`, which takes five of its files from `huggingface.co`
  (`release/production-inputs.lock.json`, lines 182 to 265). I did not run it: the owner's rule of 31 December keeps
  that name off this host, and within days it has no DNS answer here. So on a host under that rule the documented
  road to a daemon of this checkout's source ends there.

**The step that no document names.** I staged a payload directory the way `scripts/build-contract-release.ts` stages
the pinned build's: the built `eidnara-host` as `payload/bin/eidnara-host` and a `payload-manifest.json` that names
that one file, made with the repository's own `loadReleaseContext`, `payloadManifest` and `canonicalJson`
(`~/research/outside/stage.ts`, 28 lines). The README's own block then starts it on a new data root: `host start
--payload-dir … --payload-manifest-digest …` answered `"state":"running","reason":"started"`. Every run of this seat
stands on that daemon. Seat h431 took the same turn this morning ("started from the checkout's payload directory …
and the five tarballs were not installed").

**The records.** `~/research/outside/walk/w1-build-example.txt` to `w9-first-line.*`, one file a step, each with the
command's output and status.

**What I would change.** Behind the sentence, three things that the reader lacks, in the README's own manner: the
build line for the example beside the one for `reference_client`; a pointer to where the service's form stands (the
head comment), or a small service to run it against as a second example, since the one in the test cannot be
started by a person; and one sentence on how a daemon and a gateway of this checkout's source come to stand under a
data root of their own without the 600 MB of Install, which is the lead's to rule on, since it makes the staging
that the release script does a thing the README promises.

**Added at 17:51 UTC: a prototype of the first two changes.** Commit `db1b5c665b` on the branch
`eid-outside/eid-1/outside-h459-ergonomics` (no pull request) changes the README's sentence alone (+5, -3): it
names the build line, points at the head comment for the arguments, the service's three requests and the lines on
standard error, and says "a gateway and a daemon built from this checkout's source". Checked on this host behind
it: `bun scripts/check-doc-anchors.ts HEAD^1` ("no citation fails"), `scripts/forbid-comment-markers.sh`, `bun test
./scripts` (307 passed), the eight Bun test files of the packages that read the README (239 passed), and the three
Rust tests that read it: `cargo test --locked -p daemon --test portable_gateway tools::` (29 passed), `--test
portable_build the_install_text_of_the_pinned_build_runs_from_its_seed_to_its_stop` (1 passed) and `-p
portable-conformance --test release` (5 passed). The third change, a documented way to a daemon of this checkout's
source, is not in it.

**Added at 18:19 UTC.** Ticket #2602 says of the README's sentence that "its words and the example's
documentation are the campaign's lead's". So `db1b5c665b` is a proposal of words for the lead and nothing more.
