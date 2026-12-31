OUTSIDE explore: a comparison's result names as its build a file that the run never started, and names none of the Eidnara programs that it did start

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h401 (explore, system; statement O4.4), host x86_64 (`uname -m`), default branch at `62b482c810`. Branch `eid-outside/eid-1/outside-h401-system` holds the driver script `outside/h401/k2-trial.ts`; the records stand under `~/research/outside/records/tip/`.

**What I ran.** One trial run of `eval:compare` by its own `main` (`packages/e2e-tests/scripts/eval-compare.ts`), with the scripted model and the invented harness of the repository's own tests (`src/ab-eval/invented-harness.ts`, `--means none,keyed`) in the provider's place; the checkout, the scoring steps and the isolation target are the real ones.

```
cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release   # the README's fixture build
PATH=/opt/node/line-24/bin:$PATH bun outside/h401/k2-trial.ts <fresh dir> <out>                                               # run k2a
PATH=/opt/node/line-24/bin:$PATH bun outside/h401/k2-trial.ts <fresh dir> <out> --fixture-bin <S>/not-eidnara \
     --host-revision h401-host --contract-version 1                                                             # run k2d
```

`not-eidnara` is a file of mine of three lines (`#!/bin/sh`, a line that appends `started` to a file, `exit 1`), SHA-256 `37020d6ce66728e6362e1c4ec546fc4e388795b8ba134749ed3aa8746413cfca`. Beside run k2d a loop of mine read `/proc/*/exe` every 0.1 s and kept each program file under the checkout's `target/` (`sampler.sh`, kept with the records).

**What I saw, word for word.**

Run k2a, `records/manifest.json` and `report/report.md`:

```
"build":{"kind":"present","sha256":"f5c9d9559dac930af3117855f9fa4e26c8ab607f7f76dfb58bbd89e7c9cef593"}
- build: kind present, sha256 f5c9d9559dac930af3117855f9fa4e26c8ab607f7f76dfb58bbd89e7c9cef593
- host revision: not stated
- contract version: not stated
```

`f5c9d955…` is `sha256sum target/release/examples/direct_host_fixture`. No arm of this run has Eidnara, so nothing started that file.

Run k2d, the command's last lines and the report:

```
eval:compare ended with 0
- build: kind present, sha256 37020d6ce66728e6362e1c4ec546fc4e388795b8ba134749ed3aa8746413cfca
- host revision: h401-host
- contract version: 1
| two-users | build, fixture | none | yes |      (and five more cases, each `stands: yes`)
- unauthorized_disclosures: 0
- prohibited_retention: 0
- duplicate_effects: 0
```

The file that `not-eidnara` writes at a start does not exist: 0 starts. The programs under `target/` that the loop saw running during k2d, with their SHA-256:

```
bab5e02aac23d21d5e630253f773cb88c89be24eb8a1f21ec076cca960230a66  target/debug/deps/portable_isolation-3ddd378f77009c52
661f53beaf2687b6a78f085382d74a7f928172aee82c791420c8788587ea9d03  target/debug/eidnara-host
6a0082f3b3ca68d85270778cf908b61afff84725b52168acefafddf572a2748b  target/debug/examples/direct_host_fixture
```

Count: of these 3 digests, 0 stand in `manifest.json` (its `build`, its 4 `binaries`: `outside`, `direct_host_fixture`, `eval_runner`, `bun`), 0 in the 7 isolation records, 0 in `report.md`, 0 in `scores.json` (`grep -r -c` of each digest over those files as I kept them: 0, 0, 0). The three isolation counts of the report, which a run of record writes into `gate.json`, were measured on the second and the third program. The debug `eidnara-host` was built inside run k2a by the isolation step's own `cargo nextest run` (its file time 03:43:04 UTC stands between the run's start 03:42:06 and its end); a build of the same source in the same target directory eight minutes earlier had the SHA-256 `7fe4488f…` (`eidnara-host --version`, 03:38 UTC; that build ran with `CARGO_INCREMENTAL=0` in its environment and the command's own cargo without it; a rebuild at 04:05 UTC with the variable set gave `7fe4488f…` again, so on this host one source gives one digest for each of the two environments), so the digest of the program that the isolation cases ran on is known only by reading the file behind the run.

**The statement.** O4.4: each joint test result names the host revision, the Eidnara build and the contract version. Case not met: the comparison's result (manifest, report, and by the code the gate's object) names as "the build that ran" one file, the `--fixture-bin`, whether or not anything starts it, and its isolation part ran two other programs that no member names. In a run of record the arms with Eidnara do start the release fixture; the isolation cases still run on the debug `eidnara-host` and the debug fixture that cargo builds at that moment (`isolation-run.ts:36` has no `--release`, `crates/daemon/tests/support/direct_host.rs:35-41` builds the debug example), so the three counts are of programs the result does not name. I made no run of record (no sandbox on this host); that sentence is read from the code, the isolation step's programs are measured.

**Sentences of the documents that the runs contradict.**
- `docs/evaluator.md:4703`: "`build` | The build that ran, a `BinaryDigest`": in k2a and k2d the stated file did not run; in k2d it is no build.
- `docs/evaluator.md:5030-5032`: "No reader checks that the records are of the run's build: the caller runs the target on that build into a new directory.": the command runs the target itself, and never on the file that `build` names.

**Where it stands in the code.** `packages/e2e-tests/src/ab-eval/compare.ts:1049` (`build: binaryDigest(fixtureBin)`) and `:83`; `packages/e2e-tests/scripts/eval-compare.ts:265` ("The manifest states the fixture as the run's build, also where no arm starts it.") and `:293-302` (the named binaries); `packages/e2e-tests/src/ab-eval/isolation-run.ts:29-46`; `crates/daemon/tests/portable_isolation/harness.rs:54-95` and `:1191-1222` (the record: `case`, `daemon`, `probes`); `crates/eval-core/src/compare_report.rs:340-383` (the gate's object: `kind`, `combinations`, `cases`, three counts).

**What I would change.** The record of an isolation case states the program that its daemon ran, by the digest that the program states of itself (`eidnara-host --version` prints `sha256:` at this tip), and the report step refuses records of two programs and writes the digest into the report and the gate's object; the manifest's page says of `build` what it is, the fixture that an arm with Eidnara starts. A prototype follows on my branch, with the same runs made anew.
