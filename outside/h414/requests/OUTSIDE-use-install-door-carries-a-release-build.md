OUTSIDE use: three of the README's Install commands carry a second repository to a release build of the default branch, and the joint result on it names the build by the build's own line; the README does not say so

## What I need

Nothing. This is an outside seat's finding for the lead. It replaces one sentence of `OUTSIDE-use-no-door-to-a-build-of-the-default-branch`, filed about 07:07 UTC: "I did not walk that door." I have walked it since, and it carries.

## What I have

Seat h414 (use, usability; O4.4), host x86_64, default branch at `48b3349841`, branch `eid-outside/eid-1/outside-h414-usability`.

**What I did.** From the root of the checkout, three of the commands of the README's section Install, the last with `--out`, so that nothing stands in the checkout that was not there:

```
$ cargo build --release -p daemon --bin eidnara-host --locked     # 1 min 51 s
$ cargo build --release -p shm-native --locked                    # 8.7 s (the cargo half of `build:native`)
$ bun run inputs:fetch                                            # "verified every locked host input in …/target/host-inputs", 602 MB, under 20 s here
$ bun scripts/build-host-payload.ts --release --out <package>     # 3.2 s
built production payload at <package> (payload-manifest digest 1d9d7427…0fd8, launcher sha256 3ec0c99c…c0c1)
```

I ran no `bun install`, no `bun run build`, no tarball and no `npm install`: the suite needs the payload directory and nothing of the plugins. Then the digest as the README's first block takes it (`head -c -1 <package>/payload-manifest.json | sha256sum`: `1d9d7427…0fd8`, the digest that the script printed), and in the second repository:

```rust
let launch = Launch {
    launcher: "<package>/payload/bin/eidnara-host".into(),
    start_args: vec!["--payload-dir".into(), "<package>".into(), "--payload-manifest-digest".into(), "1d9d7427…0fd8".into()],
    env: Vec::new(),
};
let mut provider = BuildProvider::new(launch, &data).unwrap();
```

No test switch, no feature, no development payload, no test seeder: the release build's own `gateway --seed` and operator commands serve the provider.

**What I saw.** Twelve cells, two runs each, the same counts in both (`outside/h414/records/package-run-1`, `package-run-2`, made by `outside/h414/second/package.sh`; passed, failed, not served, seconds of run 1):

| directory | interface | client | client, varied | no client | in a gateway's place, the client serves on | the client ends with its gateway |
| --- | --- | --- | --- | --- | --- | --- |
| release (51) | 42, 0, 9 (18.1) | 42, 0, 9 (19.7) | 42, 0, 9 (20.3) | 42, 0, 9 (15.7) | 42, 0, 9 (39.8) | 42, 0, 9 (18.5) |
| version 2 (83) | 41, 0, 42 (37.0) | 41, 0, 42 (40.5) | 41, 0, 42 (40.7) | 41, 0, 42 (34.2) | 37, 4, 42 (72.5) | 41, 0, 42 (38.4) |

These are the counts of the debug build with the test switches, cell for cell, the four failures in a gateway's place among them (the same four files, steps and reasons). The eleven shared-case files read as on that build: eight pass, and `shared-case-2-delayed-search`, `shared-case-3-fresh-run-behind-a-hide` and `shared-case-2-second-harness-write` are not served.

The report names the build by the line that the build prints of itself:

```
release.package.interface   passed=true cases=51 pass=42 fail=0 not_served=9 … build=3ec0c99ca88fc9321fad420522dedf054ac5544097ac725ec5ef03451e89c0c1
$ <package>/payload/bin/eidnara-host --version
eidnara-host 0.1.0 (eidnara-host/0.1.0)
sha256: 3ec0c99ca88fc9321fad420522dedf054ac5544097ac725ec5ef03451e89c0c1
```

**For the statement O4.4.** This is the joint result that the statement asks for, made from outside the repository's own tests: version 2's shared cases on a real build (release profile, production payload), through a host's client written from the published documents, with a `build` that a reader can hold against the build itself. Of the three names, `build` then names the Eidnara build; `host_revision` is the caller's string; `contract_version` reads 1 beside `bound_versions` `[1, 2]`.

**Where the documents stop.** Each piece stands in the README, in three places that do not name each other: the Install commands (lines 520 to 540), "The `start_args` of that `Launch` are what follows `start` in this section's first block" (lines 1355 to 1357), and "for a launcher of your own its SHA-256" beside "a build of this checkout's source prints a second [line] with the SHA-256 of its program file". For version 2's cases the README names one road to a build of the default branch, "a test of the daemon's crate runs them", and that test starts its build by switches that no document names (`OUTSIDE-use-no-door-to-a-build-of-the-default-branch`). A second repository's reader is not told that four commands and one `Launch` give the same on a release build.

**What I would change.** Under the README's block for a second repository, five lines: the three commands, the digest's line, and the `Launch` above, with the sentence that its report's `build` is the `sha256:` line of that build's `--version`. And, for the lead to weigh: the daemon crate's lane could run this build beside its own, which would make the tree's joint result one on a release build.

**Limits.** One host; two runs a cell. The package was made in the checkout that also held a debug build, with `target/` shared. `through` stands in these reports' JSON, since `second` was built on the first prototype (`dd71b333a8`) by then; the counts do not depend on it (`records/prototype-run-1` against `run-1`). I did not install the tarballs, so the installed package's path (`node_modules/@eidnara/host-linux-x64-gnu`) was not the launcher.
