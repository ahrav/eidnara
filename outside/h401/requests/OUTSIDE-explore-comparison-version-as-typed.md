OUTSIDE explore: a comparison's contract version and host revision are what the caller typed; a run whose every Bind bound version 2 is reported as version 1 and as version 7, and by default as neither

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h401 (explore, system; statement O4.4), host x86_64, default branch at `62b482c810`, the same trial runs as in `OUTSIDE-explore-comparison-build-not-run` (`outside/h401/k2-trial.ts` on `eid-outside/eid-1/outside-h401-system`: `eval:compare`'s own `main`, the tests' scripted model and invented harness, the real isolation target). Records: `~/research/outside/records/tip/k2a` to `k2d`.

**What I ran and saw, word for word.** Four runs, each ended with `eval:compare ended with 0`:

| run | arguments beside the invented ones | `manifest.json` | `report.md` |
| --- | --- | --- | --- |
| k2a | none | no `host_revision`, no `contract_version` | `- host revision: not stated` / `- contract version: not stated` |
| k2b | `--host-revision h401-host --contract-version 1` | `"host_revision":"h401-host","contract_version":1` | `- host revision: h401-host` / `- contract version: 1` |
| k2c | `--host-revision h401-host --contract-version 7` | `"host_revision":"h401-host","contract_version":7` | `- host revision: h401-host` / `- contract version: 7` |
| k2d | `--fixture-bin <a script> --host-revision h401-host --contract-version 1` | as k2b | as k2b |

In each run the only calls of the portable contract are the isolation target's: its six case tests passed on the real build's daemon (`6 tests run: 6 passed`), and each Bind they make offers `versions: [1, 2]` and fails the test unless the answer's `version` is the highest offered (`crates/daemon/tests/portable_isolation/harness.rs:850-860`, `:932`; `case5.rs:51-56` offers `[2]` and asserts 2). So every binding of these runs was of version 2. No arm binds: the Pi and OpenCode arms speak the daemon's own wire, and the driver refuses a harness with the tool mode (`compare.ts`, "is given no tool mode of eidnara-host").

Counts: 4 runs; 0 of them state the version that their bindings bound (2); 2 state 1, 1 states 7 (no contract version 7 exists: `portable_contract` knows 1 and 2), 1 states none. The four manifests also state `harnesses: [{"name":"outside","version":"0.0.1"}]`, so three of the runs carry two names of the host (`0.0.1`, which the harness's own `version` call confirmed, and `h401-host`) that nothing holds to each other.

**The statement.** O4.4: each joint test result names the host revision, the Eidnara build and the contract version. Cases not met: (1) the command as its usage gives it (both flags optional, "not stated") writes a result with neither name, and the scoring and report steps pass it; a run of record is not refused for it (`checkRecord`, `eval-compare.ts:137-160`, asks for the sandbox, the payload manifest, a clean checkout, tracked and pinned harness files and a hidden `--out`, and for neither name); (2) where the names are given, the version is a claim that no step holds to a binding.

**Sentences of the documents that the runs contradict.**
- `docs/evaluator.md:4706`: "`contract_version` | Optional: the version of the portable contract under which the run's bindings were bound, a whole number; left out where they named two." Runs k2b, k2c and k2d state 1, 7 and 1 where the bindings bound 2. (`crates/eval-core/src/compare.rs:59` carries the same sentence; ticket #2239 worded it "the version of the portable contract that the build serves", which 7 contradicts as well.)

**Where it stands in the code.** `packages/e2e-tests/scripts/eval-compare.ts:78-84` (the two flags go together; the version is any whole number of up to 15 digits) and `:99-101` (`bound: version ? { host_revision, contract_version: Number(version) } : {}`); `packages/e2e-tests/src/ab-eval/usage.ts:109-110`; `crates/eval-core/src/compare_report.rs:176-180` (the one check: a host revision with no contract version is refused) and `:436-437` (the two lines of the report).

**What I would change.** The version is measured where the run binds: the isolation record states the versions that its case's Bind answers bound, and the report step refuses a manifest whose `contract_version` is none of them and prints the measured ones where the manifest states none. For the host revision the harness files already carry a name and a version that the driver checks against the program; one of the two names is enough, or the report says how they relate. The prototype on my branch does the first; its runs follow in a finding of its own.
