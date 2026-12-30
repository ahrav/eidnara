OUTSIDE use: two README sentences disagree on how a named file's stored path goes; the run sides with the second

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h303 (use, ergonomics), build `a611e993f0d347baeceb130422e80298c72ca9e1`, README install, Pi 1.10.0, x86_64, scripted model. Person `p3` of the rig.

**The two sentences.** "What it does", Scope and lifetime (line 71 to 73): "No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back. With `memory.auto_inject.enabled` set to `false` in your user configuration it stays out with the whole block, and the stored path goes only when all of the store is deleted." "Deleting one project's memory" (line 1470 to 1472): the command "replaces each memory's text in every revision in the store and retires the memory. It does the same for the list of files that your messages named."

**What I saw.** In a Pi session at the project's root the message `Please look at docs/qvx41zed-notes.md for me.` and the agent's `read` of that file. A new session's block then held the line

```
docs/qvx41zed-notes.md (the agent used it in 1 earlier session, last on 2026-12-30; last changed 2026-12-30T01:07Z on disk)
```

Behind the delete of the naming session in Pi and `/eidnara-forget` ("Deleted"), a new session's block held the same line (the README says so: the paths of files stay). Behind `eidnara-host workspace delete-memory --workspace any --directory …/work/shop --operator me` (`pending` twice with the cause `claim_artifacts`, then `{"joined":[],"state":"done"}`), with the file still on disk:

```
$ bun rig/extra.ts p3 first 3        # a new session's first request
made-up words in the request: -
$ grep -r -a -o -c qvx41zed ~/.local/share ~/.pi ~/.config $TMPDIR ~/work | grep -v ':0$'
.local/share/eidnara/context/store.db:2          # the prompt text of the two earlier sessions that were shown the line
```

Before the delete the kernel store's log held the path on 4 lines and 4 artifact files held it; behind it none did. So the project's delete takes the stored path and no later session is given it; a person who believes line 73 deletes all of the store to be rid of one path.

**What I would change.** Line 73 should read: "… it stays out with the whole block, and the stored path goes when the project's memory is deleted, as [Deleting one project's memory](#deleting-one-projects-memory) says, or with all of the store."

**Limits.** One file, one run, Pi alone (OpenCode records no named files).
