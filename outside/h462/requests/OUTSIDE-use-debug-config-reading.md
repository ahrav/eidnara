OUTSIDE use: the check the documents call authoritative, `opencode debug config`, prints no `compaction` where the default is in effect and `"plugin": []` while Eidnara's plugin loads, and no sentence says how to read it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, x86_64, OpenCode 1.19.6. Records `~/research/outside/h462/m/a02/`, `m/b10/`, `m/b13/` (`oc1.json`, `oc2.json`, the whole output of `opencode debug config`), on the branch under `outside/h462/m/`.

**The sentences.** Three places send the operator to one command of OpenCode's for the truth about a second editor:

- README lines 1552 to 1553, behind the list of what Eidnara's fix changed: "Then check OpenCode's effective configuration with `opencode debug config`, run in the directory and environment it starts with".
- `eidnara doctor`, in every run: "Compaction check: file-based; the running server's resolved config may differ — `opencode debug config` is authoritative".
- The plugin's notice where a file edit cannot help: "Fix: change the listed source; `opencode debug config` shows the resolved values".

The advice is the right one, and in this seat's matrix it was the one check that showed every state that Eidnara's own commands passed (request `OUTSIDE-use-layer-above`). Two ordinary outputs of it read the other way round to a person who follows the sentence as it stands.

**1. The value in effect that the command does not print.** State a02: the user's `opencode.jsonc` lists Eidnara's plugin and says nothing of `compaction`, as with a plugin entry added by hand. OpenCode's auto-compaction is on there by its default, and Eidnara knows it: doctor says "FAIL Conflict: OpenCode auto-compaction is enabled (compaction.auto=true)" and the plugin's log "disabled due to conflicts: OpenCode auto-compaction is enabled (compaction.auto=true)". `opencode debug config` in the same directory prints (`m/a02/oc1.json`, 0 lines with `"compaction"`):

```
{
  "plugin": [
    "file://.../packages/opencode-plugin"
  ],
  "$schema": "https://opencode.ai/config.json",
  "plugin_origins": [
```

No `compaction` key stands in it: the command prints what the layers set and not the defaults. A person who is told that `compaction.auto=true` conflicts, and goes to the authoritative place to see it, finds no such value and no way to tell "off" from "not set, so on". The same blank stood behind `eidnara setup` in state s02, where the person declined the fix and setup left the settings as they were (`s/s02/oc.txt`).

**2. The plugin list that reads as empty.** States b10 and b13: DCP stood in the project's file, `eidnara doctor --force` took it out and left `"plugin": []` there. `opencode debug config` behind the repair (`m/b13/oc2.json`):

```
  "plugin": [],
  ...
  "plugin_origins": [
    {
      "spec": "file://.../packages/opencode-plugin",
      "source": "<W>/h/.config/opencode",
      "scope": "global"
    }
  ],
```

`plugin` is the list of the last file that has one; the plugins that load are under `plugin_origins`. Eidnara's plugin did load (its log: "no conflicts detected, plugin enabled"). A person who checks the repair by the README's sentence reads a list with no plugin in it, Eidnara's included, straight behind a command that said "Restart OpenCode for conflict fixes to take effect". 2 of 2 repairs of a project's list.

**For the statement.** Neither output breaks O5.3. They are the operator's one documented way to confirm that Eidnara is the only editor, and both mislead in the direction that matters: the first hides a second editor that is on, the second hides that Eidnara is.

**What I would change.** Two clauses in the README's sentence and one in doctor's line: a `compaction` key that is absent means OpenCode's default, auto-compaction on and prune off; the plugins that load are those of `plugin_origins`, with the file each came from. Where doctor already knows the default is the cause (its reason for a02 could say "by OpenCode's default; no file sets it"), say it in the Conflict line.

**Limits.** These are properties of OpenCode 1.19.6's command, read once in each state and again in a second run; another release may print defaults. Nothing here is a defect of Eidnara's code.
