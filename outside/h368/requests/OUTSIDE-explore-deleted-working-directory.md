OUTSIDE explore: one triple of names, two results: a joint run from a deleted working directory fails 49 of 49 cases, and the build says "reinstall"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h368 (explore, fields; O4.4), host x86_64 (`uname -m`), default branch at `e39478d2b`, branch `eid-outside/eid-1/outside-h368-fields`. Part of the bet's run 2 (one condition changed at a time around the same host revision, build and contract version).

**What I saw.** The release's 49 case files on the pinned build of release 1 (`BuildProvider::from_release`) and on a real build of the tip (the lane of `crates/daemon/tests/portable_build.rs`), each once from the checkout and once from a working directory that was removed before the run started. Nothing else differs. The report's first four members are equal in both runs; the result is not:

| run | `build` | `host_revision` | `contract_version` | `passed` | pass | fail | not served | calls sent |
|---|---|---|---|---|---|---|---|---|
| pinned, from the checkout (10 of 10 runs alike) | `560a3d1a…5b13` | `outside-h368` | 1 | true | 37 | 0 | 12 | 381 |
| pinned, working directory deleted | `560a3d1a…5b13` | `outside-h368` | 1 | false | 0 | 49 | 0 | 0 |
| tip `e39478d2b`, from the checkout (10 of 10 alike) | `e9a74f31…bc81` | `outside-h368` | 1 | true | 40 | 0 | 9 | 399 |
| tip, working directory deleted | `e9a74f31…bc81` | `outside-h368` | 1 | false | 0 | 49 | 0 | 0 |

Each of the 49 cases of both failed runs reads, word for word:

```
"result": "fail", "step": null,
"reason": "the provider failed: `start` ended with exit status: 1, \"stopped\", \"native_payload_invalid\""
```

So the joint result names the build and says that its payload is invalid, where the payload is the one that passed ten times a minute earlier. A host whose test harness changes into a temporary directory and removes it (a common shape of a Rust or a shell test) gets this result for every later joint run of the process.

**The build's own words, by hand.** The pinned build unpacked (`base32 -d release/contract-build-linux-x64-gnu.tar.xz.b32 | tar -xJ -C <dir>`), a new data root of mode 0700, an empty environment:

```
$ mkdir gone && cd gone && rmdir ../gone
$ env -i XDG_DATA_HOME=<data root> <dir>/build/payload/bin/eidnara-host start --payload-dir <dir>/build --payload-manifest-digest d7be7d4a09072691d1f2f56f4eef432a7fcfb7c593632d0292a35ddf8397f26e
{"schema":"eidnara.daemon/v1","command":"start","ok":false,"state":"stopped","reason":"native_payload_invalid","remediation":"reinstall_eidnara","effects":null,"checks":[{"id":"artifact.current_generation","status":"fail","reason":"native_payload_invalid","remediation":"reinstall_eidnara"}, …
exit 1
$ cd / && (the same command)
{"schema":"eidnara.daemon/v1","command":"start","ok":true,"state":"running","reason":"started", …
exit 0
```

The pinned build writes nothing on standard error. `strace -f -e trace=getcwd` of the failing start shows one call and its cause: `getcwd(0x494e7ed1000, 512) = -1 ENOENT (No such file or directory)`. The tip's build (`target/debug/eidnara-host`, development payload, the lane's two test variables) answers the same JSON and exit status, and does say the cause on standard error:

```
eidnara-host: native_payload_invalid: staging it into the data root: working directory is unavailable: <payload dir>
```

Both `--payload-dir` and the data root were absolute paths, so nothing of the start needs the working directory.

**Where it stands.** `crates/daemon/src/bin/eidnara-host.rs`: `INVALID_PAYLOAD` (line 1552) is the refusal `("stopped", "native_payload_invalid")`, mapped to the remediation `reinstall_eidnara` at line 209; the staging of the payload into the data root refuses with it for every cause (`refused(INVALID_PAYLOAD, cause, …)`, lines 1694 to 3031), the unavailable working directory among them. In the suite, `crates/portable-conformance/src/build_provider.rs` quotes the answer's `state` and `reason` and not the launcher's standard error, and `crates/portable-conformance/src/suite.rs` (`failed`, line 331) writes it into each case.

**What I would change.** (1) In the product: resolve what the staging resolves from the payload directory's absolute path, so that a start needs no working directory; or, where it must fail, answer a reason that names the working directory and no remediation `reinstall_eidnara`. (2) In the suite: a `start` that fails before any case is one fact of the run and not 49 failures of the build; say it once (see the request `OUTSIDE-explore-result-table` for the count of conditions under which one failed start became 49 case failures), and carry the launcher's standard error into the reason where it wrote any.

**Commands.** `outside/h368/r2-vary.sh <out dir> <scratch dir>` on the branch runs the cell `cwd-deleted` (`( mkdir -p gone && cd gone && rmdir gone && one.sh … )`); the records are `r2/cwd-deleted-pinned.*` and `r2/cwd-deleted-real.*` under `outside/h368/records/` on the branch.

**Added at 21:25 UTC, behind the filing.** The prototype of `OUTSIDE-explore-inconclusive` (commit `a6908e307` on the branch) lists all 49 failures of each of the two runs under the report's new member `inconclusive`, with `"step": null` and the words above: 49 of 49 on the pinned build and 49 of 49 on the tip (`outside/h368/records/p1/cwd-deleted-*.line`). The tables of every run are `OUTSIDE-explore-result-table` and `OUTSIDE-explore-result-table-2`.
