OUTSIDE use: behind an update into another directory `eidnara setup` keeps OpenCode's old plugin URL without a word and `eidnara doctor` passes it ("Everything looks good"), while the session is refused for the build; the one sentence that names the cause sends the person to the two commands that say all is done

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h327 (use, usability), host x86_64, 30 December 2026. Builds installed by the README's Install block: R = `eidnara-2026.12.28.4` (a932e6fb7) in `i-R`, N = `eidnara-2026.12.29` (64398ec5b) in `i-N`, T = `origin/main` at 47104b754 in `i-T`. Pi 1.12.0, OpenCode 1.19.6. Branch `eid-outside/eid-1/outside-h327-usability`, `outside/h327/out/A-PO-repo.json` and its three siblings (order A of the walk), `out/hand-setup-N-over-R-url.txt`, `out/hand-doctor-N-over-R-url.txt`, `out/hand-doctor-pi-N-over-R-registration.txt` (N over R's registrations, by hand, the whole screens) and the three `out/hand-*-T-over-N-*.txt` (the tip over N's).

**The path.** The README allows an update into another install directory and says, in the OpenCode paragraph, that setup "keeps an existing local entry that names a live `@eidnara/opencode` package, so an upgrade into a different directory needs the old URL removed from every OpenCode config that lists it [...] first". A person who does the six update steps and misses that sentence types, in the new directory with `PATH` pointed at it (the home's path shortened here):

```
$ eidnara daemon stop                      -> Daemon stop: stopped (stopped)
$ eidnara setup --harness opencode
  ◆  OpenCode config is in place: ~/.config/opencode/opencode.jsonc
  ◆  TUI sidebar plugin added to tui.jsonc
  ●  Written, restart required: OpenCode reads these files at startup.
  │  Plugin: @eidnara/opencode
  └  Written; restart OpenCode to apply the changes.
  │  Restart OpenCode, including a server that `opencode attach` clients use, so the plugin loads.
  │  Verify with: eidnara doctor
$ eidnara daemon stop                      -> Daemon stop: stopped (already_stopped)
```

`opencode.jsonc` and `tui.jsonc` still hold `"plugin": ["file:///.../i-R/node_modules/@eidnara/opencode"]`. No line of setup names a path of the plugin, and none says that the entry it kept is of another directory than its own.

**What the person then meets** (order A with OpenCode as the second harness: 4 of 4 tellings R to N and 4 of 4 N to T, a checkout and a plain folder, each twice; with Pi as the second harness, 8 more tellings, the doctor does tell, see below). Pi, updated, starts the new daemon. OpenCode loads the old plugin:

```
opencode: Which branch do we deploy from?
  TOOL SAID: Error: The daemon that runs is not confirmed as this install's. It can be from before an upgrade. Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. If you updated Pi or OpenCode, or the restart answers `harness_unavailable`, run `eidnara daemon stop` instead. Then open the harness. If this comes back and you use two harnesses, install the same release for both.
/eidnara-memory-mark list  ->  Eidnara Memory: Unavailable [the same sentence] (unavailable:daemon_unconfirmed)
```

The person does each thing named, and verifies as setup said:

```
$ eidnara daemon restart        -> Daemon restart: running (started)   Effects: stop_committed=true start_committed=true
opencode, opened again          -> the same Error, word for word
$ eidnara daemon status         -> Daemon status: running (healthy) [...] Check compatibility.daemon: pass (healthy)
$ eidnara doctor --harness opencode
  ●  Eidnara CLI v0.1.0 (eidnara-host SHA-256 4cca612ec15e...)
  ◆  PASS Plugin registered in opencode.jsonc (file:///.../i-R/node_modules/@eidnara/opencode)
  ◆  PASS TUI sidebar plugin registered in tui.jsonc (file:///.../i-R/node_modules/@eidnara/opencode)
  ◆  PASS Daemon check readiness.storage: pass (healthy)
  │  Summary: PASS 11 / WARN 0 / FAIL 0
  └  Everything looks good! ✨
```

"It comes back", so the last sentence applies: "install the same release for both". By every command the product gave, that is done: setup wrote, doctor passes with 0 warnings, the daemon is healthy and compatible. The doctor prints the two facts that disagree, its own build's digest and the registered path in `i-R`, two lines apart, and compares nothing. Meanwhile the typed correction waits unread (`OUTSIDE-use-mixed-state-correction-waits-in-its-session.md`), the host's task prints the old decision, and through the old directory's gateway it is refused with `another_build` (h288's `OUTSIDE-use-another-build-loop.md`).

**The tip says the same** (by hand, T's CLI over a home whose registrations name `i-N`): setup prints the block above and leaves the `i-N` URL; `eidnara doctor --harness opencode` prints `PASS Plugin registered in opencode.jsonc (file:///.../i-N/node_modules/@eidnara/opencode)`, `Summary: PASS 10 / WARN 0 / FAIL 0`, `Everything looks good! ✨`.

**Pi, for comparison.** `pi install <new>` without `pi remove <old>` leaves two entries, and there the doctor that the README's steps name does tell: `FAIL Multiple Eidnara entries in Pi packages[]: .../i-R/node_modules/@eidnara/pi, .../i-N/node_modules/@eidnara/pi. Pi runs the first of them; take out each one you do not want with `pi remove <path>`` (`out/A-OP-repo.json`, step `U`). With one entry that names the other directory, which is Pi's state while its steps wait for "a session later" (order D), T's `eidnara doctor --harness pi` and `--force` both print `PASS @eidnara/pi is registered at .../i-N/node_modules/@eidnara/pi`, `Summary: PASS 8 / WARN 0 / FAIL 0`, and `--force` leaves the entry as it is.

**Where it stands.**
- `packages/cli/src/adapters/opencode.ts`, `ensurePluginEntry`: "a local entry naming this package is kept as it is", answer `already_present`; `packages/cli/src/commands/setup-opencode.ts` near 897 prints `OpenCode config is in place` for it.
- `packages/cli/src/commands/doctor-opencode.ts` near 452: `pass(`${what} registered in ${configName} (${pluginEntryName(localEntry)})`)` for any live local entry; `installedPluginEntry()` of the same adapter gives the package beside this CLI and is not asked.
- `packages/cli/src/commands/doctor-pi.ts` near 411: `add(results, "pass", `${PI_PACKAGE_NAME} is registered at ${loaded.where}`)`.
- `packages/opencode-plugin/src/shared/host-lifecycle/unconfirmed-daemon.ts`, `OTHER_INSTALL_REMEDY`.

**What I would change.** The doctor compares each registered local entry with the package installed beside the CLI that runs it and warns where they are two directories: "OpenCode loads `@eidnara/opencode` from <old>, and this CLI is of the install in <new>. Where the two are of two builds the session runs without Eidnara. Take that URL out of <file> and run `eidnara setup --harness opencode`." The same line for Pi with `pi remove <old>` and `pi install <new>`. Setup says which entry it kept when the entry is not its own. `OTHER_INSTALL_REMEDY` ends "run `eidnara doctor --harness <harness>`: it names a harness that loads another install". The README's sentence on another install directory names the two acts and what the harness says when they are left out: `outside/h327/readme-update-steps.patch` on the branch (it applies to 47104b754). Seat h302's `OUTSIDE-explore-refusal-knows-no-direction.md` gives the refusal a direction; this is the other half, the command that finds the stale part.

**A prototype of the doctor's half** stands on the branch as `eebf052ff` (cut from 47104b754; no pull request): `packages/cli/src/commands/doctor-opencode.ts`, 29 lines added and 1 removed, compares a registered local entry with `installedPluginEntry()` and warns where they are two directories; the entry still counts as registered and the exit status stays 0. Its test (`the_doctor_warns_of_an_entry_that_names_another_install_than_its_own`) fails on 47104b754 and passes with the change; `bun test` of `packages/cli`: 1047 pass, 3 skip, 0 fail; `tsc --noEmit` and `biome check` of the package clean but for the one warning that stood before. Run by hand from the build tree over the same home (`out/hand-doctor-prototype-T-over-N-url.txt`): `WARN Plugin registered in opencode.jsonc names .../i-N/node_modules/@eidnara/opencode, and this CLI is of the install that has @eidnara/opencode at .../packages/opencode-plugin. OpenCode loads the entry; where the two are of two builds, its sessions run without Eidnara. Take the entry out of opencode.jsonc and run `eidnara setup --harness opencode``, and the same for `tui.jsonc`. Left out on purpose: Pi's line, since `doctor-pi.test.ts` ("treats a local checkout of @eidnara/pi as registered and adds nothing beside it") pins `PASS` for a registered checkout and that is the maintainer's to change; setup's word; `packages/cli/README.md`.

**Limits.** One host, a scripted model, each telling twice. I did not try a project-level `opencode.json`, `OPENCODE_CONFIG` or `OPENCODE_CONFIG_CONTENT`, which the README's sentence also lists. Setup prints `TUI sidebar plugin added to tui.jsonc` also where the entry stood there before and stays as it was.
