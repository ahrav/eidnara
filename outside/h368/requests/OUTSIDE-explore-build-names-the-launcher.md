OUTSIDE explore: the report's `build` names the launcher: one build under four names, two builds under one, and a prototype that names what serves

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h368 (explore, fields; O4.4), host x86_64 (`uname -m`), default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. The idea is from supply-chain attestation and content addressing (in-toto's and SLSA's subject, a Nix store path): a result names its subject by a digest of the thing itself, never of the road that led to it.

**What the report's `build` is today.** `BuildProvider::build_identity` (`crates/portable-conformance/src/build_provider.rs`) answers the SHA-256 of the release's build file for `from_release` and `from_build_file`, and the SHA-256 of the launcher file for `BuildProvider::new`. The README says so ("`build` is the name that the provider gave its build, for `from_release` the manifest's `build.sha256` and for a launcher of your own its SHA-256") under the sentence "three of its members name what ran".

**The run.** The release's 49 case files, each run once; two builds: the pinned build of release 1, and the tip's `target/debug/eidnara-host` (`e39478d2b`, development payload). Six ways to start them. The last column is the SHA-256 of `/proc/<pid>/exe` of the `eidnara-host serve` process of the run, read while it ran (`outside/h368/serving-exe.sh`).

| way to start | what served | report's `build` (tip) | pass / not served / calls | answers' SHA-256 | executable that served |
|---|---|---|---|---|---|
| `from_release` | release 1 | `560a3d1a…5b13` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over the build's own `payload/bin/eidnara-host` | release 1 | `18d4e5c6…82e0` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over a two-line wrapper A (`exec <that file> "$@"`) | release 1 | `94c64f2c…4b20` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over wrapper B (`exec "$H368_HOST_FILE" "$@"`), the variable in `Launch::env` | release 1 | `481444df…5dfc` | 37 / 12 / 381 | `ddc8c9d8…b793` | `18d4e5c6…82e0` |
| `new` over the same wrapper B, the variable naming the tip's binary | tip | `481444df…5dfc` | 40 / 9 / 399 | `8632591d…7320` | `19704798…ee1d` |
| the lane of `crates/daemon/tests/portable_build.rs` (its seeding launcher) | tip | `e9a74f31…bc81` | 40 / 9 / 399 | `8632591d…7320` | `19704798…ee1d` |

So: one build, the pinned one, stands under four names with byte-equal answers; two builds stand under one name (`481444df…5dfc`), in two reports that both read `"contract_version": 1, "bound_versions": [1], "build": "481444df…", "host_revision": "outside-h368", … "passed": true` and differ in 3 cases and 18 calls. Wrapper B is made up, and its shape is the README's own: "The same program stands in a gateway's place behind a launcher of your own". A host that follows that sentence names its own launcher in every joint result, and no Eidnara build.

**The repository's own kept report.** `every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve` writes `target/tmp/portable-build-report.json`. Its `build` is the SHA-256 of a launcher script that the test deletes with its scratch directory; the script's text holds the binary's SHA-256 and two absolute paths (`crates/daemon/tests/support/gateway_process.rs`, `seeding_launcher`). I rebuilt the text by hand from the binary's digest `19704798…ee1d` and the two paths under `/data/tsw/checkout/target/debug/`: `sha256sum` gives `e9a74f316f433cedeba987576db7d98dacdab29b0202ab96831b3c12a68bbc81`, the report's value. With `/home/ci/eidnara` in the place of `/data/tsw/checkout` the same binary is named `bd2cd68c0fd9064f727511cad56634deeb0cdf5998fcc9bdad29a02907cde781`. So that report's name moves with the checkout's path, covers the test seeder by its path and not by its bytes, and can be checked by no reader once the run has ended. Its `host_revision` is `daemon-crate-conformance-test`; the eight constants that the repository's tests pass as the host revision are labels (`through-program`, `through-client`, `release-check`, `client-faults`, `gateway-library-conformance-test`, `daemon-crate-conformance-test`, and twice a made-up 40-digit value), which is right for a test and means that the repository itself keeps no joint result that names a revision of a host.

**Two smaller cases of the same kind.** The scripted provider answers `scripted-provider-0.1.0` in each of its modes: `ScriptedProvider::new()` and `::both_versions()` on the release's directory give byte-equal reports (SHA-256 `c8896fce…` of `report.json`, 10 runs each) and different answers (`cee77305…` against `248fab0d…`). And the build cannot name itself: `eidnara-host start` of the pinned build and of the tip both answer `"versions":{"release":"0.1.0", … "daemon":"eidnara-host/0.1.0"`.

**The product already holds the right name.** Under every data root that a production payload was started in, `eidnara/lifecycle/current-profile.json` reads `{"schema":1,"current":"7992121e31b0d808aea751a446cd08762a2595784f54b7d7552dd0e506b033c6"}`, and `generations/7992121e…/manifest.json`, whose SHA-256 is that name, lists `source_payload_manifest_sha256` (`d7be7d4a…f26e`, what `--payload-manifest-digest` was given) and every served file with its SHA-256 (`payload/bin/eidnara-host`, `18d4e5c6…82e0`). The daemon checks it at each start (`artifact.current_generation`).

**And a build of the tip says its own name.** `target/debug/eidnara-host --version` prints `eidnara-host 0.1.0 (eidnara-host/0.1.0)` and `sha256: 1970479830a9f98c36082fd21054b68205324631d4039ecf1ad900a31679ee1d`, the value of the last column above; the pinned build prints the first line alone. The README has the gap in its own words: "neither says which build the running daemon is".

**Prototype** (`crates/portable-conformance/src/build_provider.rs`, +45 −1 over two commits, `a6717a4d3` and `940afe0ad` on the branch; this paragraph and the table are of 21:45 UTC, behind the filing, with the prototype's second half). `build_identity` answers, in this order: `generation:<current>` where the data root's current generation was staged from a payload with a manifest and the generation's manifest has that SHA-256; `program:<digest>` where the launcher's `--version` prints a line `sha256: <digest>`; and the launcher's or the build file's digest as before where neither holds. Measured, the same six ways:

| way to start | `build`, tip | `build`, prototype |
|---|---|---|
| `from_release` | `560a3d1a…` | `generation:7992121e…33c6` |
| the build's own launcher | `18d4e5c6…` | `generation:7992121e…33c6` |
| wrapper A | `94c64f2c…` | `generation:7992121e…33c6` |
| wrapper B over release 1 | `481444df…` | `generation:7992121e…33c6` |
| wrapper B over the tip | `481444df…` | `program:19704798…ee1d` |
| the lane's seeding launcher | `e9a74f31…` | `program:19704798…ee1d` |

Tip: five names for two builds, one of them shared by both. Prototype: two names for two builds, each the same behind every way to start it. Verdicts and answers are unchanged in all six (the same two digests as above).

**What the prototype leaves.** The name is read at the report, so a run whose last start failed falls back to the program's or the launcher's digest. A release package of the tip would be named by its generation and not by its program: one build can so have a name of each kind, by its payload. Four tests turn, of the 591 of the conformance and contract crates and the 56 of the real-build lane (`crates/daemon/tests/portable_build.rs`): three hold `build` to the old rule (`release.rs` against the manifest's `build.sha256`; the lane's `every_case_file_passes_on_a_real_build_but_the_cases_it_does_not_serve` against its seeding launcher's SHA-256; and `the_release_cases_give_the_same_results_through_a_client_that_is_a_program_in_a_gateway_s_place`, `left: "program:19704798…ee1d"`, `right: "cb8fa365…4650"`, where the tip's rule names the launcher that runs the host's program and the prototype names the Eidnara build behind it), and one counts the calls on a planted launcher, where the prototype's `--version` is one more. The release's manifest would state the generation beside the build file's sum.

**What I would change.** Name the build by what serves: the generation where there is one, else the program file the build states. And let the running daemon say it: a `generation` (or the program's digest) in the answer of `start` and `status` beside `versions`, so that a host that never links the conformance crate can write the same name into its joint result, and so that the README's "neither says which build the running daemon is" ends. Then say in the README which of the kinds a `build` is.

**Commands.** `outside/h368/one.sh <out> <label> pinned|launcher|real v1` with `H368_LAUNCHER`, `H368_START_ARGS` and `H368_LAUNCH_ENV` as `crates/portable-conformance/tests/outside_h368.rs` says; the records are `names/` (tip's rule), `names2/` (the prototype's first half) and `names3/` (both halves) under `outside/h368/records/` on the branch.
