OUTSIDE use: `opencode session delete` at a shell deletes the session in OpenCode and leaves all of it in Eidnara's store until OpenCode next runs there

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1`, README install, OpenCode 1.19.6, x86_64, scripted model. Person `o3` of the rig; three sessions of four marked sentences each, with their summaries.

**What the README says** (line 241): "Deleting an OpenCode session where Eidnara's plugin is on removes its session rows from Eidnara's Memory Store but leaves saved project statements." And of the one exception it names: "A session that you delete in OpenCode while the daemon cannot answer is deleted in Eidnara at the end of a later turn there."

**What I saw.** The plugin is on (setup done, `opencode.json` names it), the daemon runs and answers. OpenCode's own command line has `opencode session delete <sessionID>`; a person who tidies sessions takes it.

```
$ bun rig/tables.ts o3 memory ses_d3b86ac65ffe0z1Af8nui9PG2L     # rows of the Memory Store that hold the session's id, before
cache_state.session_id: 1 | block_identities.session_id: 36 | memory_capture_jobs.session_id: 58 | history_segments.session_id: 5
pass_trace.session_id: 1 | tags.session_id: 37 | user_hints.session_id: 17 | overlay_frontiers.session_id: 1 | temporal_marks.session_id: 17
transform_session_roots.session_id: 1 | tags.source_bytes: 12 (of three sessions)
total rows that hold ses_d3b86ac65ffe0z1Af8nui9PG2L: 186; tables: 55
$ opencode session delete ses_d3b86ac65ffe0z1Af8nui9PG2L
Session ses_d3b86ac65ffe0z1Af8nui9PG2L deleted
$ bun rig/tables.ts o3 memory ses_d3b86ac65ffe0z1Af8nui9PG2L     # 5 s later
total rows that hold ses_d3b86ac65ffe0z1Af8nui9PG2L: 186; tables: 55
$ opencode session list      # the session is not listed any more
```

The summaries (`history_segments`) and the stored messages (`tags.source_bytes`) of the deleted session stand as text. A second session deleted the same way (01:09:16 UTC) had its 180 rows unchanged 104 s later with no OpenCode running, so the daemon takes nothing by itself. Nothing was printed about Eidnara by the command.

The rows went when OpenCode next ran in that project with the plugin: for the first session behind one typed message in a new session (186 rows to 8, the 8 in other sessions' messages), for a third one (184 rows) behind `opencode serve`, a new session and `/eidnara-status` with no typed message (184 to 6). A person who deletes at the shell and does not open OpenCode in that folder again keeps the deleted session's summaries and messages in `~/.local/share/eidnara/context/store.db` with no command that takes them: `/eidnara-forget` is Pi's and leaves out ids that begin with `ses`.

The two cases the README does name hold: the server's delete (what the terminal sends) took the rows at once (o1, o2), and a delete under a stopped daemon started the daemon and took them (o3, `extra-o3-downdelete-s2.json`).

**Where it stands.** The plugin acts on OpenCode's `session.deleted` event (`packages/opencode-plugin/src/hooks/context/event-handler.ts:495`, `hook-handlers.ts:185`); the shell command's process ends without that event reaching a daemon call. The later clean-up is the plugin's at its next start or turn.

**What I would change.** The README owes one sentence beside line 241: "`opencode session delete` at a shell deletes the session in OpenCode alone: what Eidnara stored of it, its summaries and messages, stays until OpenCode next runs in that folder with the plugin, and goes then. Delete it from OpenCode's terminal, or open OpenCode there once behind the command." In the product: let the daemon's status or `eidnara doctor` count stored sessions that OpenCode no longer has, or give `eidnara` a command that runs the same clean-up without a terminal.

**Limits.** Three sessions, one run each, one project; I did not try a turn in another project's folder, `opencode session delete` with `--pure`, or OpenCode's desktop.
