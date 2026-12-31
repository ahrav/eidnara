OUTSIDE use: "Removed opencode-dcp plugin" leaves DCP's entry in tui.json, where OpenCode's own install command wrote its second half

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6, `@tarquinen/opencode-dcp` 3.2.2. Commands: `~/research/outside/h462/m-run.sh b12`, `b13`; `s-run.sh s09`. Records `m/b12/`, `m/b13/`, `s/s09/` (`prep.txt`, `written-files.diff`, `after.files` on this host), on the branch under `outside/h462/`.

**What I saw.** OpenCode 1.19.6 installs a plugin with a command of its own, and DCP's README gives it. Run in a home that `eidnara setup` had configured:

```
$ opencode plugin -g @tarquinen/opencode-dcp@latest
◇  Detected server + tui targets
●  Added to <W>/h/.config/opencode/opencode.jsonc
●  Added to <W>/h/.config/opencode/tui.jsonc
```

So DCP stands in two files. `eidnara doctor` then names the conflict, and `eidnara doctor --force` answers "PASS Fixed: Removed opencode-dcp plugin". What it wrote, by the files before and behind it (`written.diff`): `opencode.jsonc` alone. Behind the repair `tui.jsonc` still reads

```
{
  "plugin": [
    "file:///.../packages/opencode-plugin",
    "@tarquinen/opencode-dcp@latest"
  ]
}
```

and the next `eidnara doctor` says "PASS No conflicts detected (compaction, DCP, OMO hooks)". The same in the project (b13: `opencode plugin` without `-g` wrote `proj/.opencode/opencode.json` and `proj/.opencode/tui.json`; the repair emptied the first list and left the second), and in `eidnara setup` answered with yes (s09: "◆  Removed opencode-dcp from plugin list", `tui.json` behind it lists DCP ahead of Eidnara's own entry). 3 of 3 runs in which DCP came by OpenCode's command; where a person had typed the entry into `opencode.jsonc` by hand (b01, b02, b03) there is no second entry to leave.

**What it means for the operator.** The server half of DCP, the one that edits the history, is gone, so O5.3's first half is kept. What stays is a plugin that the person was told had been removed: OpenCode's terminal still loads DCP's interface part at each start, the package stays installed, and the one command that looks for DCP says there is none. A person who later asks why DCP's commands still show, or who lists plugins to see that the conflict is gone, finds a word of Eidnara's that the files contradict. The README's list of what the fix changed ("a `@tarquinen/opencode-dcp` plugin entry removed", line 1549) is right by the letter and reads as the whole.

**Where it stands.** `packages/opencode-plugin/src/shared/conflict-fixer.ts`: the DCP removal runs over `readOpenCodeLayers`, the `opencode.json(c)` files of `openCodeConfigLayerPaths`; no `tui.json(c)` is read. `conflict-detector.ts`, `collectPluginEntries`: the same files. Setup and doctor do know `tui.json(c)`, for Eidnara's own sidebar entry (`TUI sidebar plugin registered in tui.jsonc`).

**What I would change.** Take the entry out of the `tui.json(c)` beside each `opencode.json(c)` that the repair edits, with the same matcher, and say both files in the line ("Removed opencode-dcp from opencode.jsonc and tui.jsonc"); or, where that is not wanted, say in the line that the entry in `tui.jsonc` stays.

**Limits.** I did not start OpenCode's terminal to see what DCP's interface part does without its server part; that it is loaded follows from the file alone. One run of each state and a second of b12 and b13 with the same files.
