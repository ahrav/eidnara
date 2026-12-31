OUTSIDE use: a conflict and its repair name no file, and the repair can change a file that the checkout tracks

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6. Scratch homes; baseline written by the real `eidnara setup --harness opencode`. Commands: `~/research/outside/h462/m-run.sh <state>`; records in `~/research/outside/h462/m/<state>/` (`doctor2-force.txt`, `written.diff`, `written-files.diff`, `git-after-force.txt`) and on the branch under `outside/h462/m/`.

**What I saw.** Where the second editor stands in a file that the detector reads, `eidnara doctor --force` removes it, and the value in effect behind the repair is the repaired one in every such state (`opencode debug config`, 13 of 13; the fourteenth, c05, is oh-my-opencode, for which no OpenCode was started, and the next `eidnara doctor` passes there). What the operator is told about it is one line with no place in it:

```
■  FAIL Conflict: OpenCode auto-compaction is enabled (compaction.auto=true)
◆  PASS Fixed: Disabled auto-compaction
▲  WARN Restart OpenCode for conflict fixes to take effect
```

In 14 of 14 repairs (states a01, a02, a03, a04, a05, a08, a11, b01, b02, b03, b10, b12, b13, c05) neither the Conflict line nor the Fixed line names the file that held the setting or the file that was written. In 8 of them it was the user's own `opencode.jsonc`, which doctor names higher up as "OpenCode config:". In the other 6 it was a file that no line of the run names:

| state | where the setting stood | file that `doctor --force` wrote |
|---|---|---|
| a04 | the project's `opencode.json` | `proj/opencode.json` |
| a05 | the project's `.opencode/opencode.jsonc` | `proj/.opencode/opencode.jsonc` |
| a08 | the file that `OPENCODE_CONFIG` names | `custom.json` |
| a11 | the directory that `OPENCODE_CONFIG_DIR` names | `cfgdir/opencode.json` |
| b10 | the project's `opencode.json` (DCP) | `proj/opencode.json` |
| b13 | `proj/.opencode/opencode.json`, written by `opencode plugin` (DCP) | `proj/.opencode/opencode.json` |

A project's `opencode.json` is a file that a team commits. State g04 is a04 with the file committed first; behind `eidnara doctor --force`, in the project:

```
git status --porcelain:
 M opencode.json
-{"$schema": "https://opencode.ai/config.json", "compaction": {"auto": true}}
+{"$schema": "https://opencode.ai/config.json", "compaction": {"auto": false}}
```

and the run's words are the three lines above. `eidnara setup` does the same in one line, "◆  Disabled auto-compaction" (state s06: it wrote `proj/opencode.json`), and its "Read back" then names the user's file alone.

**The documents.** `packages/cli/README.md` lines 43 to 45 say of the fix that it "can edit a file in your own directory too, such as one that lists `@tarquinen/opencode-dcp`"; no sentence says that it can edit the project's file or the file that `OPENCODE_CONFIG` names. The main README, under "Turning Eidnara off" (lines 1543 to 1545), sends the person back later: "the host's own compaction can stay off until you set the value you want in the file that supplied it." The person who follows that sentence has to know which file supplied it, and the one moment at which the product knew, the repair, did not say. With a project file in play the answer is also not the file a person would guess: in a04 the user's own file still says `"auto":false` from setup, the project's file is the one that was changed, and a teammate who pulls the commit gets OpenCode's compaction switched off without Eidnara installed, so that nothing compacts their sessions (the README's own warning at line 225, "or nothing compacts the session by itself").

**For the statement.** O5.3's first half is kept in these states: the second editor is removed and Eidnara is the one editor. The finding is the operator's reading of the change that made it so: an edit to a configuration file, applied and not confirmed to the person by its place.

**Where it stands.** `packages/opencode-plugin/src/shared/conflict-fixer.ts`: `fixConflicts` returns `actions: string[]` ("Disabled auto-compaction", "Removed opencode-dcp plugin", "Disabled conflicting oh-my-opencode hooks") and drops the paths it holds in `pending` and `document.target`. `compactionRepairTarget` picks "the highest-precedence layer that sets it", which is the project's file whenever the project sets the key. `conflict-detector.ts`: the reasons ("OpenCode auto-compaction is enabled (compaction.auto=true)") carry no source although `checkCompaction` walks the layers in order. `doctor-opencode.ts` line 753 prints `Fixed: ${action}`.

**What I would change.** (1) Return the written path with each action and print it: "Fixed: Disabled auto-compaction in <path>". (2) Name the layer in the reason: "compaction.auto=true in <path>". (3) Before writing a file outside the user's own configuration directory, say so and, in `setup`, ask; in `doctor --force` at least print a line of its own ("this is the project's file"). (4) Add the missing clause to `packages/cli/README.md`: the fix edits the file that supplied the value, which can be the project's or the one that `OPENCODE_CONFIG` names.

**Limits.** One run of each state and a second with the same lines (33 of 33 states of the matrix compared line by line, the log's size apart). g04 was run once. Whether a team wants the project's file changed is a judgment; the finding is that nothing says it was.
