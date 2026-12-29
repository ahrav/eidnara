OUTSIDE use: on OpenCode 2 the doctor says "could not be executed" of a program that runs, and passes the plugin that does not load

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h258 (use, ergonomics), 29 December, host x86_64. Build: the default branch at `6b2eedd55f0a60c04bc155e449c62652fe15ed71`, installed by the README; the person of `OUTSIDE-use-opencode-2-loads-no-eidnara`, on OpenCode 2.7.0 behind `opencode upgrade --major`. Records: `~/research/outside/out/doctor-o-r270-before.txt`, `acts-o-r270.json` (steps "before: eidnara doctor", "behind: eidnara doctor"), `setup-o-r270.txt`.

**The run.**

```
$ opencode --version
opencode v2.7.0
$ echo $?
0
$ cd ~/eidnara-install && eidnara doctor --harness opencode; echo "exit $?"
◇  Running doctor for OpenCode…
┌  Eidnara Doctor
■  FAIL OpenCode CLI was found at /…/o/g/bin/opencode but could not be executed
●  Eidnara CLI v0.1.0 (eidnara-host SHA-256 311d9aeb18e3…)
◆  PASS OpenCode config: /…/o/.config/opencode/opencode.json
◆  PASS Eidnara user config: /…/o/.config/eidnara/eidnara.jsonc
◆  PASS Eidnara user eidnara.jsonc parses as valid JSONC
◆  PASS Eidnara config loads successfully
◆  PASS Plugin registered in opencode.json (file:///…/o/eidnara-install/node_modules/@eidnara/opencode)
●  Fold authority: Eidnara folds (summarizer chain: amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0)
◆  PASS No conflicts detected (compaction, DCP, OMO hooks)
◆  PASS TUI sidebar plugin registered in tui.jsonc (file:///…/@eidnara/opencode)
◆  PASS Daemon check readiness.storage: pass (healthy)
│  Summary: PASS 8 / WARN 0 / FAIL 1
└  Found 1 issue(s) that need manual attention.
exit 1
```

(Five lines of information, marked ●, are left out above: the project, the daemon's fold authority at a bind, the compaction check, pasted blocks, the log file. The whole text is in the record.)

In the same minute OpenCode 2's own log held `level=WARN message="failed to load plugin" target=/…/@eidnara/opencode … Plugin must export a default definition with an id and an effect or setup function`, its terminal showed `Plugin failed: /…/@eidnara/opencode` / `Run /plugins to view details.`, and 8 of 8 requests of a new session went out without the block and without a tool of Eidnara's.

**What is wrong in it, by count.**

- 1 FAIL whose cause is not so. The program was executed and printed its version; the doctor could not read `opencode v2.7.0` as a version. A person who reads "could not be executed" looks at permissions, at `PATH`, at a broken install, and finds the program in order.
- 0 lines name the release in use. The README says "`eidnara doctor --harness opencode` names another release by its version"; for 1.19.5 and 1.18.35 it does ("PASS This is OpenCode 1.18.35. The daemon makes its own OpenCode model calls with its copy of OpenCode 1.19.6 from before."), for 2.7.0 it does not.
- 3 PASS lines that the person reads as "the plugin is in order" (`Plugin registered in opencode.json`, `No conflicts detected`, `TUI sidebar plugin registered`), and 1 line `Fold authority: Eidnara folds`, on a harness in which the plugin is not loaded and nothing folds: the old session of the week answered 13 of 13 typed lines with "Input is too long for requested model."
- 0 lines say what the FAIL costs. On every other failure of the version check the doctor says what follows ("older hosts may not load the extension", "the plugin may fail to load").

`eidnara setup --harness opencode` has the better word of the two (`out/setup-o-r270.txt`): "OpenCode detected (its version could not be read)" and "The OpenCode version could not be read, so setup cannot check it against OpenCode 1.19.6, the release the daemon's harness closure pins.", then, behind the preset No, "Setup cancelled: make `/…/opencode --version` print its version on a line of its own, or put opencode-ai@1.19.6 first on PATH, and try again." The first half of that asks the person to change what a program of another maker prints.

**Where it stands.** `packages/cli/src/lib/opencode-helpers.ts`, `getOpenCodeVersion`: `standaloneVersion(runOpenCode(["--version"], …))` gives null for any text that is not a bare version on a line of its own, and for a probe that failed, alike. `packages/cli/src/commands/doctor-opencode.ts:506-509`: `activeInstallation.version === "unknown"` becomes `unsupportedReason = "the OpenCode CLI version could not be read"` and the printed FAIL "… but could not be executed". The repository already knows the shape: `packages/e2e-tests/src/corpus-sessions/freeze.test.ts:164` lists `"opencode v2.1.1\n"` among reported versions that a freeze refuses.

**What I would change.** Keep the two cases apart where they part: a probe that exited with a status other than 0 or printed nothing is "could not be executed"; a probe that printed a text is "printed `opencode v2.7.0`, which is no release Eidnara supports". Read a `v` and a leading program name off the version, and for a major of 2 or more say the sentence that matters: "This is OpenCode 2.7.0. Eidnara's plugin does not load in OpenCode 2. Install 1.19.6 (README, Install)". Hold the three PASS lines of registration back, or word them as "listed in opencode.json", while the release is one in which a listed plugin is not loaded.

**The smallest check.** One case in `packages/cli/src/lib/opencode-helpers.test.ts` and one in the doctor's tests with a shim that prints `opencode v2.7.0` and exits 0: the doctor's FAIL names 2.7.0 and does not say "could not be executed". The expected text comes from OpenCode 2's own output, not from the code under test.

**Limits.** OpenCode 2.7.0 alone; one run before and one behind the acts, the same words both times.
