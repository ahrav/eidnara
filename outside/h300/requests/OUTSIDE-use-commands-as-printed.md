OUTSIDE use: three lines of the doctor and the daemon command name a command that is none as printed, and one sends to the other

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, OpenCode 1.19.6. Each command run once from the person's shell.

**1. `eidnara doctor --harness opencode`, plugin not registered and OpenCode's compaction on.** The page says, among its lines:

```
■  FAIL Plugin @eidnara/opencode is not registered in opencode.jsonc
●    Run 'setup' to register the Plugin
■  FAIL Conflict: OpenCode auto-compaction is enabled (compaction.auto=true)
■  FAIL Conflict: OpenCode prune is enabled (compaction.prune=true)
●    Run 'doctor --force' to repair these conflicts
■  FAIL TUI sidebar plugin @eidnara/opencode is not registered (no tui.json at …/.config/opencode/tui.jsonc)
●    Run 'setup' to register the TUI sidebar plugin
└  Found 4 issue(s) that need manual attention.
```

Typed as printed: `setup` gives "bash: line 1: setup: command not found" (exit 127) and `doctor --force` gives "bash: line 1: doctor: command not found" (exit 127). (On a machine that has another program named `setup`, that one would start.) Every other advice of the same program writes the whole command in backquotes, as "Run `eidnara setup` and answer `Choose a summarizer model`."

**2. With `eidnara` put in front, the second advice is refused and sends to the first.** `eidnara doctor --harness opencode --force`:

```
■  FAIL Leaving conflicts in place: doctor found no local @eidnara/opencode entry in the loaded OpenCode config, so nothing would replace native compaction. Run 'setup' first.
▲  WARN Still unresolved after repair: OpenCode auto-compaction is enabled (compaction.auto=true)
▲  WARN Still unresolved after repair: OpenCode prune is enabled (compaction.prune=true)
└  Found 5 issue(s) that need manual attention.
```

The first page gave the two advices with no order. `eidnara setup --harness opencode` (in a terminal, Enter at each question) then cures all four at once: "OpenCode compaction.auto=false and compaction.prune=false", "TUI sidebar plugin added to tui.jsonc", and the doctor ends "Summary: PASS 10 / WARN 0 / FAIL 0". So the page needed one command, and named two.

**3. `eidnara daemon status` with the daemon stopped.**

```
Daemon status: stopped (not_running)
Remediation: run_daemon_start
```

`run_daemon_start` is a word of `release/host-release.json` and no command; `eidnara daemon start` is meant and works. The notice of a failed start prints the same words with spaces ("Suggested fix: …").

**4. Beside these, two lines of one doctor page that say opposite things.** With no summarizer model and OpenCode's `compaction.auto` false, `eidnara doctor --harness opencode` prints both "●  Fold authority: OpenCode's native compaction folds (no summarizer model is configured)" and "▲  WARN No compaction manager is active: Eidnara compaction is off and OpenCode auto-compaction is disabled". `eidnara doctor --harness opencode --force` there does cure ("PASS Fixed: Enabled auto-compaction").

**Where.** `packages/cli/src/commands/doctor-opencode.ts` lines 447, 474, 595, 772, 802 and the "Run 'setup' first." line; `packages/cli/src/commands/daemon.ts` line 355 ("Remediation: ").

**What I would change.** The sentences that would have been true: "Run `eidnara setup --harness opencode`: it registers the plugin and the sidebar and turns OpenCode's compaction off." once for the page of case 1, in the place of three; "Run `eidnara doctor --harness opencode --force` to repair these conflicts" where the plugin is registered; and "To start it, run `eidnara daemon start`, or open a harness, which starts it." under a stopped status.

Records: `~/research/outside/out/c7-01-doctor-broken.txt`, `c7-02-doctor-force.txt`, `c7-03-setup.txt`, `c7-04-doctor-nomodel.txt`, `c7-05-doctor-nomodel-force.txt`, `c8-00-cli-daemon.txt`.
