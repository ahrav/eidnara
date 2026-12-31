OUTSIDE use: three conflicts send the operator round a circle: the notice says run doctor, doctor says run doctor --force, and --force repairs nothing and names no act

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6. Scratch homes; baseline written by the real `eidnara setup --harness opencode`. Commands: `~/research/outside/h462/m-run.sh c01`, `b09`, `a09`, and `c05` as the control; records in `~/research/outside/h462/m/<state>/` and on the branch under `outside/h462/m/`.

**What I saw.** In three states the product finds the second editor, switches itself off, and then gives the operator advice that ends where it began. Each step is the product's own word.

1. **oh-my-opencode with no file of its own** (c01: the user's `opencode.jsonc` lists `"oh-my-opencode"`, and no `oh-my-opencode.json`, `oh-my-openagent.json` or `omo.json` stands anywhere; c02 the same with `@latest`).
   - The notice that the plugin's `formatConflictShort` gives for these files: "⚠️ Eidnara is disabled due to conflicting configuration:" with the three hooks, then "Fix: run `eidnara doctor`".
   - `eidnara doctor`: three lines "FAIL Conflict: oh-my-opencode ... hook is active", then "Run 'doctor --force' to repair these conflicts".
   - `eidnara doctor --force`: the same three FAIL lines, then three lines "WARN Still unresolved after repair: oh-my-opencode ... hook is active", "Summary: PASS 9 / WARN 3 / FAIL 4", exit 1. It wrote 0 files (`written.diff` is empty), and it names no file and no act.
   - `eidnara doctor` again: the same three FAIL lines and again "Run 'doctor --force' to repair these conflicts".
   - The control c05 differs by one file, `~/.config/opencode/oh-my-opencode.json` holding `{}`: there `--force` says "PASS Fixed: Disabled conflicting oh-my-opencode hooks" and writes `{"disabled_hooks": ["context-window-monitor","preemptive-compaction","anthropic-context-window-limit-recovery"]}` into it, and the next doctor passes. So the whole difference is whether a file exists, and doctor never says so.
   - `eidnara setup` does say it, in the same state (s02): "For oh-my-opencode without a config file, add `disabled_hooks` (context-window-monitor, preemptive-compaction, anthropic-context-window-limit-recovery) to its config, then rerun setup." (`packages/cli/src/commands/setup-opencode.ts` line 499). It names no path either, but it names the act. Doctor has no such line.
2. **DCP in `OPENCODE_CONFIG_CONTENT`** (b09: `OPENCODE_CONFIG_CONTENT={"plugin":["@tarquinen/opencode-dcp@latest"]}`; `opencode debug config` shows the entry with `"source": "OPENCODE_CONFIG_CONTENT"`).
   - Notice: "• opencode-dcp plugin is installed — it conflicts with Eidnara's context management", "Fix: run `eidnara doctor`".
   - `eidnara doctor`: "FAIL Conflict: opencode-dcp plugin is installed ...", "Run 'doctor --force' to repair these conflicts".
   - `eidnara doctor --force`: the FAIL line, then "WARN Still unresolved after repair: opencode-dcp plugin is installed — it conflicts with Eidnara's context management", 0 files written. No line says where the entry stands. For `compaction` in the same variable the product does say it (next item), so the sentence exists and is not used here.
3. **`compaction.auto` in `OPENCODE_CONFIG_CONTENT`** (a09). Here the source is named, "WARN Not repairable by a config file edit: compaction.auto is set by OPENCODE_CONFIG_CONTENT; a config file edit cannot change it to false", and the notice ends rightly with "Fix: change the listed source; `opencode debug config` shows the resolved values". Two lines below that warning doctor still prints "Run 'doctor --force' to repair these conflicts", before `--force` and after it. One screen says both that no file edit can repair it and that `--force` repairs it.

Counts: in 4 of 4 runs of these states (c01, c02, b09, a09) `doctor --force` wrote 0 files; in 3 of 4 (c01, c02, b09) no line of any of the three commands names what the operator has to change; in 4 of 4 the plain doctor before and behind the repair says "Run 'doctor --force' to repair these conflicts".

**For the statement.** The first half of O5.3 is kept here (Eidnara is off while the other editor is on), and what fails is the operator's way back: Eidnara stays off, no history is folded and no edit is made, until the person finds by themselves what three commands did not say.

**Where it stands.** `packages/cli/src/commands/doctor-opencode.ts` lines 725 to 778: the line "Run 'doctor --force' to repair these conflicts" is printed for every disposition that is not `none`, whether or not `fixConflicts` can reach a file; behind `--force` the remaining reasons are listed with no cause. `packages/opencode-plugin/src/shared/conflict-fixer.ts`: `fixConflicts` edits only OMO files that exist (`omoConfigCandidatePaths`) and only plugin lists of files (`readOpenCodeLayers`), and returns no word about what it could not reach. `conflict-detector.ts`, `formatConflictShort`: "Fix: run `eidnara doctor`" whenever `unresolved` is empty, and `unresolved` is filled for `compaction` alone.

**What I would change.** (1) Let the detector fill `unresolved` for a DCP or OMO entry that stands in `OPENCODE_CONFIG_CONTENT` ("opencode-dcp is listed in OPENCODE_CONFIG_CONTENT; a config file edit cannot remove it"), as it does for `compaction`. (2) For oh-my-opencode without a file, give doctor the sentence that setup has, with the path that the fixer would read first (`~/.config/opencode/oh-my-opencode.json`), or let `--force` write that file with the three hooks. (3) Print "Run 'doctor --force' to repair these conflicts" only where the repair has something it can write.

**Limits.** One run of each state and a second run with the same lines; the notice's text is what the plugin's own two functions return for the state's files, run by `bun` under the state's environment (`m/<state>/notice.txt`), not a screen of OpenCode's.

**Beside it: setup in the same state leaves no editor at all, under the heading "Eidnara folds".** State s07 is c01 in a fresh home, with the question on conflict fixes answered yes (`~/research/outside/h462/s-run.sh s07`, record `s/s07/setup.txt`). Setup cannot turn the hooks off, since there is no file, and it turns OpenCode's compaction off all the same. Its screen, in this order:

```
●  OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; OpenCode's compaction would interfere)
▲  Conflicts remain after the automatic fixes; Eidnara stays disabled until they are resolved:
│  For oh-my-opencode without a config file, add `disabled_hooks` (...) to its config, then rerun setup.
│  Fold authority: Eidnara folds (summarizer chain: anthropic/claude-haiku-4-5)
│  Compaction: OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; OpenCode's compaction would interfere)
```

Behind it `opencode debug config` shows `"compaction": { "auto": false, "prune": false }` and the plugin's log at OpenCode's start "disabled due to conflicts: oh-my-opencode preemptive-compaction hook is active ...". So OpenCode's own compaction is off, Eidnara is off, and the summary of the run says twice that Eidnara folds. The README warns of exactly this end at line 225 ("or nothing compacts the session by itself"); here setup makes it, and `eidnara doctor` behind it lists the three hooks and has no line for it (its warning "No compaction manager is active" comes only where Eidnara's compaction is off by its own configuration). With Enter at the question (s02) setup leaves OpenCode's compaction as it was, which is what `packages/cli/README.md` says of a declined fix. What I would change: where conflicts remain that keep Eidnara off, leave `compaction.auto` as found, as for a declined fix, and let the summary say "Eidnara is off until ..." in the place of "Eidnara folds".
