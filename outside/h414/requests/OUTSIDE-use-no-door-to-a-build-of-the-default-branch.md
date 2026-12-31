OUTSIDE use: the one road that the README names to a build of the default branch for version 2's cases stands on switches that no document names (corrected 07:26 UTC: the README's Install is a second door and carries, see OUTSIDE-use-install-door-carries-a-release-build)

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841`, branch `eid-outside/eid-1/outside-h414-usability`.

**Where the path stops.** A host team that wants a joint result for version 2's cases on a real build has these sentences. The README, on version 2's cases: "a test of the daemon's crate runs them on a build of the default branch". The README, on a program in a gateway's place: a launcher of your own "which `BuildProvider::new` takes in a `Launch`", and "The `start_args` of that `Launch` are what follows `start` in this section's first block: `--payload-dir` and `--payload-manifest-digest`, each with its value". The first block is the pinned build of release 1, which binds version 1 alone (all five shared-case files of version 2 read `not served`, `{"version":2}`, on it). For a build of the default branch the documents name no payload directory and no digest but those of the README's Install: a release build, five tarballs and "about 600 MB" of inputs. I had not walked that door when I filed this at 07:07 UTC. I have since, and it carries: three of its commands and one `Launch` give the counts below on a release build with a production payload and no test switch (`OUTSIDE-use-install-door-carries-a-release-build`, 07:25 UTC).

**What I took in its place**, by reading `crates/daemon/tests/portable_build.rs` and `crates/daemon/tests/support/gateway_process.rs`, which is what the tree's own lane does: a build with the feature `test-support` (`cargo build --locked --workspace --all-features --bin eidnara-host`), a development payload of two files (`bin/tool`, `notices.txt`), and two variables in the `env` of the `Launch`. Without them:

```
$ env -i XDG_DATA_HOME=<root> target/debug/eidnara-host start --payload-dir <development payload> < /dev/null
eidnara-host: native_payload_invalid: the staged payload lists no launcher: <root>/eidnara/lifecycle
{"schema":"eidnara.daemon/v1","command":"start","ok":false,"state":"stopped","reason":"native_payload_invalid","remediation":"reinstall_eidnara",…
```

With `EIDNARA_HOST_TEST_PHASE_CAP_MS=30000` and `EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1` the same command answers `"ok":true,"state":"running","reason":"started"`. `grep -c -E 'EIDNARA_HOST_TEST_ALLOW_SELF_EXEC|EIDNARA_HOST_TEST_PHASE_CAP_MS|test-support|payload:dev' README.md docs/portable-contract.md` gives 0 and 0, and the page of `BuildProvider` names neither variable. Every real-build cell of my table on the tip (12 of 30, `OUTSIDE-use-table`) stands on these switches.

**One thing that goes better than the tree's lane.** The lane hands `gateway --seed` to an example of the daemon's crate, `test_seeder`, through a launcher script, so its report's `build` is that script's digest. A second repository needs neither: with the build's own program as the launcher (`Launch { launcher: target/debug/eidnara-host, … }`), both directories give the counts of the lane's launcher, and the report names the build by the line that the build prints of itself:

```
$ H414_NAME=version-2.tip-own.interface outside/h414/second/cell.sh version-2 tip-own interface <records>
passed=true cases=83 pass=41 fail=0 not_served=42 … bound_versions={1, 2} build=8b58f60725e1636d11562c647fc2079ea9fc30b289fbc5bdc626778af4e34ee3 …
$ target/debug/eidnara-host --version
eidnara-host 0.1.0 (eidnara-host/0.1.0)
sha256: 8b58f60725e1636d11562c647fc2079ea9fc30b289fbc5bdc626778af4e34ee3
```

(release: `pass=42 not_served=9`, the same `build`.) The README states both halves in two places ("for a launcher of your own its SHA-256"; "a build of this checkout's source prints a second [line] with the SHA-256 of its program file") and does not join them. With the lane's launcher the same build reads `5e213f1f…`, and with my program in the gateway's place it reads the digest of my launcher's text.

**For the statement O4.4.** "A scripted provider and the real build both run" the shared cases: for version 2 the one road that the documents name to a real build is the repository's own test (host revision `daemon-crate-conformance-test`, no client of the host's), which stands on test switches. The road that needs none is the README's Install, which the README does not name for this use.

**What I would change.** One paragraph in the README beside the block for a second repository: how a build of the default branch is started under `BuildProvider::new` (the launcher is the build's own `eidnara-host`, the `start_args` are those of the installed package's payload, or, for a build with `test-support`, a development payload and the two variables, named), and that the report's `build` is then the `sha256:` line of `eidnara-host --version`. Or a second pinned build, of version 2, once a release names it.

**Records.** `outside/h414/records/walk/release.tip-own.interface.json`, `version-2.tip-own.interface.json` with their logs and `.launcher.sha256`; the launcher's text of each other cell stands beside its report as `.launcher.txt`.
