OUTSIDE use: h288's finding of 29 December stands at the tip: a host's task that names the gateway of the release before is told to stop the running daemon

## What I need

Nothing. This is an outside seat's finding for the lead. It is a second run, on the next pair of builds, of what seat h288 filed on 29 December as `OUTSIDE-use-another-build-loop.md` from one telling by hand; I found that request only behind my own run, and what is new here is the count, the tip, and the two additions under "How often a host meets it" and "No line names a build". It also makes point 5 of my `OUTSIDE-use-lines-that-name-no-cause.md` a run in the direction that an update has.

## What I have

Seat h412 (use, ergonomics), statement O5.5, host x86_64. The daemon's side is the default branch at `3e3647d13c315b07269661fe9cf0387a148b221d` with my branch's prototype (`5ca47bb6d8` on `eid-outside/eid-1/outside-h412-ergonomics`), debug profile, the typed walk's fixture daemon. The gateway is `eidnara-host` of the release tag `eidnara-2026.12.29` (`64398ec5ba`, two days older), built from that tag's source with `cargo +1.98 build -p daemon --bin eidnara-host --locked` (64 s). Records: `~/research/outside/h412/out/p3/`.

**What I did.** The story of each of the typed walk's four tellings (decision, restart, correction in the other harness, restart), the example `resumed_task` begun behind the decision, and then the task started again with the older program as its gateway and everything else as at its first start (`e4`). It is what a unit file holds once a person has updated Eidnara into another directory, which the README allows: the harnesses and the daemon are of the new build, and the line written for the host's task still names `payload/bin/eidnara-host` of the old one.

```
H412_OLDER=<eidnara-host of eidnara-2026.12.29> TMPDIR=<dir> H412_OUT=<records> bun scripts/h412-second-start.ts "" "e4"
```

**What I saw, word for word**, 4 of 4 tellings, status 1:

```
{"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"another_build","duration_us":7247,"wait_us":1052}
{"event":"another_build","message":"the daemon under this data root is of another build: stop it and start this build's"}
{"event":"input_ended"}
resumed_task: the Bind was refused; see the gateway's log
```

In the same tellings the tip's own gateway prints the correction, told `changed` (`a0`, 4 of 4), and so does the gateway of release 1's pinned build, which makes no such check (`e3`, 4 of 4).

**Why the words lead away** (h288's point, unchanged at the tip). "This build's" is the older one. The operator who does what the line says stops the daemon that the person's open Pi and OpenCode sessions use and starts the daemon of two days ago under them; h288 followed it and met the harness's notice that sends the person back. The contract's row for `daemon_unreachable` has the other way, which is the right one here: "or bind through a gateway of the daemon's build". The line (`crates/portable-gateway/src/serve.rs`, line 36), the README's bullet `another_build` and the README's update steps read on 31 December as h288 quoted them on 29 December; I found no open branch of the campaign that changes the line.

**How often a host meets it** (new). The check is by the wire's word, which is the digest of the bytes of `docs/host-wire-protocol.md` (`crates/host-runtime/src/wire_digest.rs`, line 14; `crates/portable-gateway/src/route.rs`, line 617). Between the tag of 29 December and the tip that file changed by 496 lines added and 296 taken out. So every release that touches the wire document, by one byte, turns the gateway of every host's task that names the program of the release before into "another build", though the contract that the host speaks, Bind, Find and Read of version 1, is the same: the pinned build of release 1, whose tag is of 25 December, binds and serves.

**No line names a build** (new). `eidnara-host --version` prints `eidnara-host 0.1.0 (eidnara-host/0.1.0)` for both programs, with a digest of the program beneath it, and the `another_build` line holds neither wire word, so an operator cannot read from the log or from the two programs which is the newer.

**What I would change.** h288's three changes stand (the line and the README's bullet name both ways, the daemon's build first; one sentence in the update steps on a host's own program). I add: the `another_build` line names the two wire words, the gateway's and the daemon's.

**For and against the statement.** Against: behind an update into another directory, the host's task of the story ends with 1 at its second start until its line is changed, and the product's own advice, followed, ends the daemon of the story's other half. For: nothing is lost or served wrongly; the refusal is immediate (7 ms).

**What this leaves unestablished.** I did not follow the advice; h288 did, once. The fixture daemon stands for the tip's daemon; the tip's gateway against the real daemon of release 1's pinned build gave the same two lines by hand (`~/research/outside/h412/out/pinned-by-hand/another-build-and-no-daemon.txt`). One run of four tellings, one host.
