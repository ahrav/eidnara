OUTSIDE use: a second editor in a project file above the session's directory, or in ~/.opencode, is named by no command, and Eidnara stays on beside it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h462 (use, ergonomics; O5.3). Build `origin/main` at `77cc66a2066f25e6b247a503f3099ffd30109e1d`, host x86_64, OpenCode 1.19.6, `@tarquinen/opencode-dcp` 3.2.2 from npm. Every home is a scratch home of my own; the baseline was written by the real `eidnara setup --harness opencode` at a pseudo-terminal (summarizer `anthropic/claude-haiku-4-5`, every other question answered with Enter), so the user's `opencode.jsonc` holds `"compaction": {"auto":false,"prune":false}` and Eidnara folds.

**What I saw.** The product's own rule is that Eidnara is off in OpenCode while another editor of the history is on (README line 226: "while both are on, Eidnara is off in OpenCode"; the plugin's notice "Eidnara is disabled due to conflicting configuration"). The rule is kept where the other editor stands in a file that the detector reads, and not kept in two places that OpenCode 1.19.6 reads and the detector does not: the project files (`opencode.json`, `.opencode/opencode.json`) of a directory **above** the one the session starts in, up to the root of the checkout, and `~/.opencode/opencode.json`. In nine of nine such states `eidnara doctor` says "PASS No conflicts detected (compaction, DCP, OMO hooks)", `eidnara doctor --force` writes 0 files, the plugin's log at OpenCode's start says "[eidnara] no conflicts detected, plugin enabled", and `opencode debug config`, the check that the README and doctor call authoritative, shows the second editor in effect. The same file one directory lower (the session started at the root) is found, named and repaired in every control.

| state | where the second editor stands | session starts in | `opencode debug config` | `eidnara doctor` | `doctor --force` wrote | plugin at start |
|---|---|---|---|---|---|---|
| a04 (control) | `proj/opencode.json`: `compaction.auto` true | `proj` | auto true | FAIL Conflict: OpenCode auto-compaction is enabled (compaction.auto=true) | `proj/opencode.json` | disabled due to conflicts |
| a06 | the same file | `proj/packages/app` | auto true | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| a07 | `proj/opencode.json`: `compaction.prune` true | `proj/packages/app` | prune true | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| a12 | `proj/.opencode/opencode.json`: auto true | `proj/packages/app` | auto true | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| a10 | `~/.opencode/opencode.json`: auto true | `proj` | auto true | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| b10 (control) | `proj/opencode.json`: plugin `@tarquinen/opencode-dcp@latest` | `proj` | DCP loaded | FAIL Conflict: opencode-dcp plugin is installed | `proj/opencode.json` | disabled due to conflicts |
| b06 | the same file | `proj/packages/app` | DCP loaded (`"scope": "local"`) | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| b11 | `proj/.opencode/opencode.json`: DCP | `proj/packages/app` | DCP loaded | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| b08 | `~/.opencode/opencode.json`: DCP | `proj` | DCP loaded (`"scope": "global"`) | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| b13 (control) | `opencode plugin @tarquinen/opencode-dcp@latest` run in `proj` | `proj` | DCP loaded | FAIL Conflict: opencode-dcp plugin is installed | `proj/.opencode/opencode.json` | disabled due to conflicts |
| b14 | the same command run in `proj/packages/app` | `proj/packages/app` | DCP loaded | PASS No conflicts detected | 0 files | no conflicts detected, plugin enabled |
| c03 | `proj/opencode.json`: plugin `oh-my-opencode@latest` | `proj/packages/app` | not run | PASS No conflicts detected | 0 files | not run |

b14 is the harness's own road: OpenCode 1.19.6 has `opencode plugin <module>` ("install plugin and update config"), and DCP's README gives that command. Run in a subdirectory it answers "Added to <W>/proj/.opencode/opencode.json ... Scope: local (<W>/proj/.opencode)", the checkout's root, and Eidnara in that subdirectory then looks for `proj/packages/app/.opencode/opencode.json` alone.

`eidnara setup` has the same blind spot and says more than doctor. Run in `proj/packages/app` under a root file with `{"compaction": {"auto": true, "prune": true}}` (state s01) it ends with exit 0 and these lines, word for word:

```
●  OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; OpenCode's compaction would interfere)
●  No additional conflict changes were needed
│  Read back: <W>/h/.config/eidnara/eidnara.jsonc → Eidnara folds (summarizer chain: anthropic/claude-haiku-4-5); <W>/h/.config/opencode/opencode.jsonc → compaction.auto=false, compaction.prune=false
│  Compaction: OpenCode compaction.auto=false and compaction.prune=false (Eidnara folds; OpenCode's compaction would interfere)  │
```

and `opencode debug config` in that directory, straight behind it: `"compaction": { "auto": true, "prune": true }`. The same with `~/.opencode/opencode.json` (s04: read back `compaction.auto=false`, in effect `"auto": true`), and with DCP installed by `opencode plugin` in the subdirectory (s03: setup asks nothing about DCP, says "No additional conflict changes were needed", and its "Verify with: eidnara doctor" then passes while both plugins load).

**The commands.** `~/research/outside/h462/m-run.sh <state>` lays one state and runs `eidnara doctor --harness opencode`, `opencode debug config --print-logs`, `eidnara doctor --harness opencode --force`, then both again; `s-run.sh <state>` runs `eidnara setup --harness opencode` at a pseudo-terminal in a fresh home. Records: `~/research/outside/h462/m/<state>/` (`doctor1.txt`, `oc1.txt`, `oc1.json`, `doctor2-force.txt`, `written.diff`, `doctor3.txt`, `oc2.txt`) and `~/research/outside/h462/s/<state>/`; both go to the branch `eid-outside/eid-1/outside-h462-ergonomics` under `outside/h462/`. OpenCode's own log shows the read, for a06: `message=loading path=<W>/proj/opencode.json` with the instance at `<W>/proj/packages/app`.

**For the statement.** For the operator the first half of O5.3 fails here without a word: the product holds that its edit is the one edit of the history only while it is the one editor, it switches itself off where it sees another, and in these states it sees none and no surface says so. The sentence of the README that the runs contradict is line 226, "while both are on, Eidnara is off in OpenCode": both were on in a06, a07, a10 and a12, and Eidnara was on. What two editors then do to one session is in the requests `OUTSIDE-use-two-editors` (OpenCode's own compaction, state a06 as a session) and `OUTSIDE-use-dcp-by-path` (DCP, state b14 as a session: the summary of Eidnara's fold reaches the model in 0 of 11 requests).

**Where it stands.** `packages/opencode-plugin/src/shared/conflict-detector.ts`, `openCodeConfigLayerPaths`: its own comment lists what it leaves out ("Of OpenCode's layers it omits `~/.opencode/`, the project files and `.opencode/` of the directories above `directory`, `config.json` of the person's own directory, and managed, organization and remote configurations"). The plugin's start (`packages/opencode-plugin/src/index.ts`, "Detection goes by the configuration files. OpenCode answers no request while a plugin starts"), `doctor-opencode.ts` and `setup-opencode.ts` all go by that list. `resolveCompactionForBoot` in the same file asks OpenCode for its resolved configuration and has no caller in the sources (`grep -rn resolveCompactionForBoot packages --include=*.ts` finds its definition, its tests and `dist/*.d.ts`).

**What I would change.** (1) In `openCodeConfigLayerPaths`, walk from the session's directory up to the checkout's root for `opencode.json(c)` and `.opencode/opencode.json(c)`, as OpenCode does, and add `~/.opencode/`; the fixer then has the file to edit and the control rows show that it edits it rightly. (2) Since a file list can never hold every layer, let the plugin ask OpenCode once a session exists (`client.config.get()`; the answer's `compaction` and `plugin_origins` are what `opencode debug config` prints) and switch off, or at least warn, where that differs from what the files said. (3) Let setup's "Read back" say what it read: one file's value, not "OpenCode compaction.auto=false".

**Limits.** One run of each state; the records are deterministic file reads, and a second run of a06, b14 and s01 gave the same lines. The managed and remote layers of OpenCode were not laid (no write to `/etc` from this seat). c03 was read by doctor alone; no OpenCode was started with oh-my-opencode.
