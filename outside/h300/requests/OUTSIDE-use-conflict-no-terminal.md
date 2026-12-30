OUTSIDE use: with OpenCode's own compaction on, a client with no terminal gets "Unexpected server error" for /eidnara-status and no word that Eidnara is off

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, OpenCode 1.19.6, a scripted Bedrock peer. One run in `opencode serve` over its HTTP interface, one with `opencode run`, one in the terminal (tmux, 160 columns).

**The state.** `~/.config/opencode/opencode.jsonc` holds the Eidnara plugin and `"compaction": {"auto": true, "prune": true}`, and the Eidnara file names a summarizer model. (Setup turns both off; a person, another tool or an OpenCode update of the file turns one on again.) The plugin's log says: "[eidnara] disabled due to conflicts: OpenCode auto-compaction is enabled (compaction.auto=true); OpenCode prune is enabled (compaction.prune=true)" and then "[eidnara] conflict-warning: could not find active session for Desktop warning".

**In the terminal the sentence is there and cures.** A dialog opens: "Eidnara Disabled. Type yes to fix these, and any other conflict found then. That edits OpenCode's settings and those of the plugins named below. Enter alone changes nothing. OpenCode auto-compaction is enabled (compaction.auto=true) (resolved config) …". I typed `yes` and Enter: "Configuration Fixed • Disabled auto-compaction • Disabled prune. Please restart OpenCode for changes to take effect." The file then holds `"compaction": {"auto":false,"prune":false}`.

**Without a terminal there is no sentence at all.** The same state through `opencode serve` (as the web app and every other client use it):

```
> We deploy from the release branch only.
 Noted.
> /eidnara-status
 {"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.","ref":"err_712f4e91"}}
> /eidnara-memory-mark list
 {"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.","ref":"err_bc8a8afd"}}
(the agent calls eidnara_memory)
 The arguments provided to the tool are invalid: Model tried to call unavailable tool 'eidnara_memory'. Available tools: bash, edit, glob, grep, invalid, question, read, skill, task, todowrite, webfetch, write.
toasts received: 0
```

and from a shell in the project: `opencode run --command eidnara-status` prints

```
Error: {
  "name": "UnknownError",
  "data": {
    "message": "Unexpected server error. Check server logs for details.",
    "ref": "err_1f6c34e0"
  }
}
```

The typed rule made no memory and nothing said so. The two commands that every other sentence of the product sends a person to ("/eidnara-status says why", "`/eidnara-memory-mark list` shows it") answer with OpenCode's own error, which names OpenCode's server logs; the cause stands in Eidnara's plugin log (`$TMPDIR/eidnara-<uid>/opencode/eidnara.log`), which no sentence here names. `eidnara doctor --harness opencode` does name it ("FAIL Conflict: OpenCode auto-compaction is enabled (compaction.auto=true)"), followed by "Run 'doctor --force' to repair these conflicts", which as written is no command (table row 28).

**Where.** `packages/opencode-plugin/src/index.ts` near lines 395 to 455: a disabled plugin registers no command, and the warning goes to the terminal's dialog or to Desktop (`sendConflictWarning` in `plugin/conflict-warning-hook.ts`) alone.

**What I would change.** Keep the three commands registered while the plugin is disabled by a conflict, each answering with the dialog's own text and a line that can be done from a shell: "Eidnara is off here: OpenCode's compaction.auto is true. Run `eidnara doctor --harness opencode --force`, then start OpenCode again." And write "eidnara doctor --force" where the doctor prints 'doctor --force'.

Records: `~/research/outside/out/c7-06-conflict.txt`, `c7-07-tui-dialog.txt`, `c7-07-tui-fixed.txt`.

Added behind the first writing: the same holds for a second state, a user file that Eidnara refuses. With `"memroy": { "enabled": true }` (a mistyped key) in `~/.config/eidnara/eidnara.jsonc`, OpenCode over `opencode serve` answered `/eidnara-memory-mark list` with `{"name":"UnknownError","data":{"message":"Unexpected server error. Check server logs for details.","ref":"err_2626a92a"}}`, `/eidnara-status` with the same under `err_11d0ee39`, and sent 0 toasts. Pi says of the same file at its start: "Eidnara is off: Unknown Eidnara configuration key \"memroy\" in …/eidnara.jsonc. Remove or rename the key, or update Eidnara to a version that recognizes it. Restart Pi after fixing the file to retry loading it." With the key taken out and OpenCode started again the list answers. Record: `~/research/outside/out/c12-21-oc-badkey.txt`.

Checked once more behind the first writing (`compaction.auto` true alone, `opencode serve` on a port of its own): the session's own messages, read back from the server, hold the typed rule and the model's "Noted." and nothing else, so no warning is written into the session either; `/eidnara-status` again answered `{"name":"UnknownError", …}`. Record: `~/research/outside/out/c12-28-serve-conflict.log`.

A road into this state that the product's own words lay (table rows 86 and 87, run at 02:00 UTC). With `history_summarizer.disable` true and OpenCode's compaction off, the terminal's dialog says "nothing compacts a session: history_summarizer.disable is true, and OpenCode's compaction.auto is false. Run `eidnara setup --harness opencode` and answer `Keep the existing summarizer`, or type /compact in a long session", and offers "Type yes to fix these". Either cure sets `compaction.auto` true (setup: "OpenCode compaction.auto=true … (OpenCode's native compaction folds …)", doctor "PASS 11 / WARN 0 / FAIL 0"). The status of the same state says "What you say still waits and is read once you take the key out". A person who later takes the key out, to have memory back, stands in the conflict: the plugin's log says "disabled due to conflicts: OpenCode auto-compaction is enabled (compaction.auto=true)", the rule typed then ("Our tests run on jest.") made no memory, and over `opencode serve` the list answered "Unexpected server error" with 0 toasts. Neither sentence names the other. Records: `~/research/outside/out/c12-30-setup-disable.txt`, `c12-31-oc-key-out.txt`, `c12-32-tui-disable-dialog.txt`, `c12-33-tui-disable-yes.txt`.
