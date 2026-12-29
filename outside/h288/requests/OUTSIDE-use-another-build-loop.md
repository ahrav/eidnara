OUTSIDE use: behind an update into another directory the gateway's `another_build` line and the harness's notice each send the person to break the other side, and neither names the way out

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h288 (use, usability), host x86_64, 29 December 2026. The release `eidnara-2026.12.28.4` (a932e6fb7) installed in `i-rel` and the default branch's tip 64398ec5b in `i-tip`, each by the README's Install block; Pi 1.12.0, OpenCode 1.19.6; a scripted model. Cell `hand8`; records `~/research/outside/out/hand8/`; branch `eid-outside/eid-1/outside-h288-usability`.

**The telling.** "A restart" taken as the update between the decision and the correction, into another install directory, which the README allows ("For another install directory, first point `PATH` at its `node_modules/.bin` and take the old registrations out, or the old release runs").

1. Pi on the release: `We deploy from the release branch only.`; the list shows it. The host's task starts through `i-rel/.../payload/bin/eidnara-host gateway`, prints `HALF WAY: read the decision: User stated: We deploy from the release branch only.`, and is killed.
2. The update by the README's steps: `eidnara daemon stop`, `pi remove <old path>`, `pi install <new path>`, `eidnara doctor --harness pi --force`, `eidnara setup` for both harnesses, the old URL taken out of OpenCode's files, `eidnara daemon stop` once more. All answered as the README says.
3. OpenCode on the tip finds the decision and takes the correction; the list: `block: User stated: No: we deploy from the main branch only.`
4. The host's task resumes. Nothing in the update's steps speaks of a host's task, so its gateway is still the release's:
   ```
   {"event":"answered","request_id":"c1","outcome":"daemon_unreachable","cause":"another_build",...}
   {"event":"another_build","message":"the daemon under this data root is of another build: stop it and start this build's"}
   {"request_id":"c1","refusal":"daemon_unreachable"}
   ```
5. The person does what the line says, with the commands of the gateway's build: `eidnara daemon status`: `running (incompatible_daemon)`; `eidnara daemon stop`: `stopped (stopped)`; `eidnara daemon start`: `running (started)`. The task now resumes and is right: `RESULT: User stated: No: we deploy from the main branch only. [the Read of the saved pair answered changed, followed 1 time(s); ...]`.
6. But the release's daemon now serves the product's root. Pi, registered at the tip's package, is opened: its search answers `Error: The daemon that runs is not confirmed as this install's. It can be from before an upgrade. Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` ...`, `/eidnara-memory-mark list` answers `Eidnara Memory: Unavailable ... (unavailable:daemon_unconfirmed)`, the status line reads `Memory capture: unconfirmed`, and the session runs without the project's memory.
7. The person does what that notice says: `eidnara daemon restart` (the tip's): `running (started)`. Pi is healed, and the host's task is refused again with the line of step 4.

Each of the two texts, followed, undoes the other's cure: 2 texts, 2 commands each, no end. The way out is in neither: run the task through the gateway of the daemon's build. With `i-tip/.../payload/bin/eidnara-host gateway` the task resumes at once: `RESULT: User stated: No: we deploy from the main branch only. [...changed, followed 1 time(s)...]`.

**Where it stands.**
- `crates/portable-gateway/src/serve.rs` line 36: `"the daemon under this data root is of another build: stop it and start this build's"`.
- README, the gateway bullet of "The contract release's pinned build", near line 947: "`another_build`, from a gateway built from this checkout's source: the daemon is of another build than the gateway: stop that daemon, start the daemon of the gateway's own build with its `--payload-dir`, and bind again". That is right for the pinned build on a root of its own, which is what the section is about, and wrong for a host beside the installed product.
- `docs/portable-contract.md`, the caller's action for `daemon_unreachable`, has both ways: "bind again only once that daemon is stopped and a daemon of the gateway's build is started, or bind through a gateway of the daemon's build". The line on standard error and the README kept the first half.
- README, Install, the update's six steps: no word that a host's own program names `eidnara-host` by the install directory's path and has to follow the update.

**What I would change.** The line: "the daemon under this data root is of another build than this gateway: run the gateway of the daemon's build, or stop that daemon and start this build's where this build is to serve the root". The README's `another_build` bullet: the same two ways, the product's own install first. One sentence in the update steps: "A host of your own that starts `eidnara-host gateway` by the old directory's path is refused with `daemon_unreachable` until it names the new one."

**Limits.** One telling, by hand, release to tip; the two builds' store baselines were equal, so the release's daemon opened the store that the tip had written. With the update made in place (the README's step 4, the same directory) the path does not change and the story held in 4 of 4 tellings (`out/*-U-rel.json`), 150 s to 178 s from the first command to the right result, of which the `npm install` was 114 s.
