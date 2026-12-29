OUTSIDE use: no surface says which list of transient tools a session holds; three ways the list a person wrote is not the one in force

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h276 (use, usability). Build origin/main d8ffb485e installed by the README's Install block, host x86_64, Pi 1.10.0 and OpenCode 1.19.6, a scripted model, a tool server `crm` and the shell. A made-up word that each tool prints is looked for in every file under `$XDG_DATA_HOME/eidnara`.

**The task.** "See from inside a session that the list is in force", and "see it for a session that was open before you wrote it". With a correct list in force (`["mcp__crm__*", "bash"]` in Pi, `["crm_*", "bash"]` in OpenCode, run 02: 0 files hold any of the three words) I read every surface a person has:

| Surface | What it says of the list |
|---|---|
| `/eidnara-status`, Pi (19 lines) and OpenCode (about 35 lines) | nothing: the words "transient" and "retention" stand 0 times |
| `eidnara doctor --harness pi`, `--harness opencode` | nothing while the list can be read |
| `eidnara daemon status` (18 lines), `--json` | nothing |
| the plugin's log, and the daemon's (`$XDG_DATA_HOME/.eidnara-coordination/eidnara.log`) | nothing while the list can be read (the daemon's has a `config warning` line for an unreadable list and for a project's list, and none for a list in force) |

So the only way I found to see that the list is in force is the one a person does not have: run the tool and search the store's files for what it printed.

**Three ways the written list is not the one in force, each without a word in the session.**

1. *The session was open before.* Run 13, one session of each harness: a call, then the list written, then the same call again in the same session.

   | Call | Pi | OpenCode |
   |---|---|---|
   | before the list (`zq?13a`) | kept | kept |
   | same session, the list written a second before (`zq?13b`) | kept, `context/store.db` | kept, `context/store.db` |
   | a new session in the same running harness (`zq?13f`) | left out | left out |
   | the first session again behind a restart of the harness (`zqp13c`, `zqo19b`) | left out | left out |

   The README says the first three rows in one clause ("A change of the list holds from the next start of your harness") and is wrong on the third: a new session of the running harness already has the list, as the schema says ("A session takes the list as it stands when it starts"). `/eidnara-status` in the open session, asked behind the edit, has no word of either list.

2. *The daemon reads another file.* Run 12: the daemon was started by a harness under one `XDG_CONFIG_HOME` (list `["bash"]`), and the person then works under another (list `["mcp__crm__*"]` or `["crm_*"]`). The daemon's list holds: both `crm` results are kept (`context/store.db`, `context/store.db-wal`), the shell's is left out. The README says to set the list in both files. What the surfaces say: Pi's status names no file; `eidnara doctor` in the second environment reads its own file and ends `PASS 9 / WARN 0 / FAIL 0`; OpenCode's status has one line among 35, `User config: daemon …/o/c/eidnara/eidnara.jsonc, plugin …/o/c2/eidnara/eidnara.jsonc`, with no word that the list of the second is not read.

3. *The list stands in the project's file.* Run 07: all three results kept. Pi says nothing in RPC mode and nothing on its terminal (`run/p24.typescript`: "retention" 0 times on the screen); OpenCode's terminal shows at its start "[project config] Ignoring retention from project config (security: which tools' results Eidnara keeps is a user-level choice)." (`run/o24.typescript`), `opencode serve` shows nothing; the doctor of both has that line as a WARN.

A fourth, smaller: with both `eidnara.jsonc` and `eidnara.json` in the person's directory (run 11) the first counts, as the README says, and the doctor names the first alone (`WARN 0`), so a list in the second is read by nobody and nobody says so.

**Where it stands.** The list is the daemon's, read "when the route binds" (`docs/host-wire-protocol.md` line 3158; `crates/daemon/src/config.rs`, `TierConfig::lists_tools_in`), and the route keeps it (`crates/daemon/src/transient.rs`, `for_a_route`). The status texts are built in `packages/pi-plugin/src/commands/eidnara-status.ts` and `packages/opencode-plugin/src/hooks/context/command-handler.ts`, and neither asks the daemon for the route's list.

**What I would change.** The one line that would have saved me the most time in the whole walk, in `/eidnara-status` of both harnesses, from the route's own list: "Transient tools of this session: `mcp__crm__*`, `bash` (from <the daemon's file>, as it stood when this session started); 3 results left out". Where the file has changed since: "your file lists others now; they hold for a new session". Where the plugin's file and the daemon's differ in the list, a WARN in the doctor. And the README's clause corrected to the schema's: "holds for each session that starts from then on; an open session keeps the list it started with until your harness is started anew."
