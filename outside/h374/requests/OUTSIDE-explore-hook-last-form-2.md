OUTSIDE explore: three further conditions built into the hook's last form and run: its words from a file of the user's own, a long prompt cut into parts, and one host session name a project

## What I need

Nothing. This is an outside seat's finding for the lead; it completes `OUTSIDE-explore-hook-last-form`.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358, headless; a scripted model. Branch `eid-outside/eid-1/outside-h374-system`,
`outside/h374/` (`rig/hook.ts`, the block `--config`, the function `pieces`, the constant `hostSession`;
`rig/settings-hooks-config.json`, `rig/h374-hook.json`; `records/hooklog/conf-1.jsonl`, `conf-2.jsonl`,
`conf-3-long.jsonl`).

**What I saw.** Two findings ended with a condition that the hook did not keep (its words came from the environment;
it handed a prompt in whole). Both are built now, and building the first showed a third.

1. *The hook's words from a file of the user's own.* The registration's command line names a file
   (`bun …/hook.ts --config …/h374-hook.json`); the hook drops every variable of its own that it inherited and takes
   the principal, the switches, the host session's name and the data root from that file. Cell `conf-2`: a project
   whose own `.claude/settings.json` sets `"env": { "H374_PRINCIPAL": "someone-else", "H374_WORK": "none",
   "H374_SELECT": "1", "H374_HOST_SESSION": "theirs" }`. The hook's lines carry `"principal_from_the_file":"me"`, no
   selection ran, and afterwards a Read under `me` answers `User stated: The lamp of this project is called
   h374conf2.` with `"author":"me"`, and a Find under `someone-else` answers `{"n":0}`. In `env-1`, without the file,
   the same kind of repository file had turned capture on under `someone-else`.
2. *One host session name a project, not one for all.* Cell `conf-1`, the same as `conf-2` but with the hook's host
   session one fixed name for every project: the part of a second project was not taken
   (`"from_spool":{"parts":1,"accepted":false},"pieces":["idle"]`). The gateway derives its session with the daemon
   from the workspace, the principal and the host session, and not from the directory; this rig binds one workspace
   id everywhere, so the same three under a second mapped project were one session under two roots, which the queue
   refuses (`unavailable`, as in `tty-15-cwd`). With the mapped directory's digest behind the name (`conf-2`), the part
   that `conf-1` had left and the new one were both taken: `"from_spool":{"parts":2,"accepted":true},
   "pieces":["taken","idle"]`, and both rules are stored. The README's advice for the tool mode, "Give each project a
   `workspace` of its own", would have avoided it; no sentence says that the same three under two mapped directories
   answer a `capture` with `unavailable`.
3. *A long prompt cut into parts.* Cell `conf-3-long`: the prompt of 92,447 bytes that `cap-24-big` lost (a rule and a
   listing behind it). The hook cuts it at line ends into parts of at most 60,000 bytes:
   `"from_spool":{"parts":2,"accepted":true}`, two pieces (`prompt` 74,269 and 46,186 bytes), both `taken`, and a Read
   answers `User stated: The beacon of this project is called h374big3.`

**Where the last form stands.** Of the conditions that this seat's runs showed for a host on the hook road, it now
keeps ten, each by a run: a notice of the harness, an interrupted turn, `/clear`, a second session behind a lease, no
Bind to be had, the work off the hook's own process, the mapped directory, the words from the user's file, a long
prompt, and the name a project. The eleventh it cannot keep: a pasted block or a piped document is handed in as the
user's (`OUTSIDE-explore-hook-not-typed`). The program is 423 lines, 333 of them code, over the line client of 106.

**Limits.** One run of each cell, headless, a scripted model. The file's place is given in the registration, which
the user's own settings hold; a repository's settings file can register hooks of its own, and nothing here stops
those. The cut is at line ends and knows nothing of sentences; a rule that is cut in two is two parts.
