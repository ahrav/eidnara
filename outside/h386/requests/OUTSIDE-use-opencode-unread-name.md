OUTSIDE use: an OpenCode that ran while the name was written is not given the decision, keeps the correction as a second rule, and says "Name: none"

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h386 (use, usability), statement O5.5, host x86_64, 00:28 to 00:36 UTC on 31 December. Build: the default branch's tip `f33db02f65648f12846cb86cc0eedf018649dc23`, as in my first finding (`OUTSIDE-use-late-name-keeps-old-decision.md`). Instrument: `packages/e2e-tests/scripts/h386-named-walk.ts` on the branch `eid-outside/eid-1/outside-h386-usability`; records `outside/h386/runs/run4/` there and `~/research/outside/h386/run4/`.

**The case.** The person has written `"principal": "alice"` into her user file, as the README's Configuration section tells her. Pi, started after that, reads it. Her OpenCode was running when she wrote it and was not started anew. The README has one sentence for this: "OpenCode reads the name each time its server starts Eidnara for a directory, and every session whose route is opened from then on goes by the name that was read last: restart the server after you add, change or remove it." Nothing else reminds her. The instrument's letter for such a session is `s`: OpenCode's server is started with no name in its user file, a first session is opened, the name is written into that file, and the person begins a new session in the server that runs.

**The command** (from `packages/e2e-tests`):

    PATH=/opt/node/line-24/bin:$PATH TMPDIR=<a directory of the run> H386_OUT=<a directory for the records> bun scripts/h386-named-walk.ts asa:Pi:root asa:Pi:bare nas:OpenCode:root nas:OpenCode:bare

**What I saw, Pi first** (`asa`, 2 of 2 cells, a checkout's root and a folder with no repository; the same readings as the schedule `ana`, where OpenCode's file never has the name, in 10 of 10 cell runs of run2, run3 and run4):

1. The decision typed in Pi is kept for alice alone. Behind the restart OpenCode's first request holds no rule: `before.shown` is `nothing`. The statement's first clause ("retrieved in a second harness after a restart") is not met, and OpenCode showed its user nothing (`opencode showed its user: []`).
2. What she types there as the correction is stored as a rule of the project, beside the decision. Pi's next request holds both (`after.block`, `run4/asa-Pi-root.json`): the line with `zq17` marked `(for this user alone)` and the line with `kw83` unmarked, with no word on which is newer.
3. The host's task that was begun with `--principal alice` and is started again with it, as the example's header asks ("Both starts of one task have to name ... the same principal"), prints the old decision, told `content`: `{"content":{...,"summary":"User stated: Name every temporary file with the prefix zq17."},...,"told":"content"}`. Started again without the name it prints the correction, told `missing`. So the host that keeps to the header gets the old value, and the one that breaks it gets the new one.
4. The tool mode bound as alice with `"versions":[1,2]` finds both, neither labelled; bound under version 1 it finds the correction alone.

**OpenCode first** (`nas`, 2 of 2 cells; the same readings as `nan` in 10 of 10 cell runs): the decision typed in OpenCode is the project's; Pi is given it and the correction typed in Pi is kept for alice alone; OpenCode's next request holds the old decision alone (`after.shown`: `the decision`); the tool mode under version 1 finds the decision alone; and all four starts of the host's task print the old decision, told `content` (8 of 8 starts in these two cells). OpenCode's list of memories shows one memory, the old decision, and no sign that a correction of it exists under a name.

**What OpenCode says of the name.** No toast in any of these sessions. `/eidnara-status`, asked at the end of the session whose server had not read the name (`status_2` of `asa`, `status_3` of `nas`), says, word for word:

    Name: none

while the file that the same status names as the plugin's own (`- User config: daemon ..., plugin <config>/eidnara/eidnara.jsonc`) held `"principal": "alice"` at that moment. Pi's status in the same cells says `Name: alice (from <config>/eidnara/eidnara.jsonc, read at Dec 31, 2026, 12:31 AM)`. The line comes from `packages/opencode-plugin/src/shared/named-person.ts:35` (`if (person === undefined) return "Name: none";`): with no name read it shows neither the file nor the time of the reading, and nothing compares the file as it stands with what was read.

**Each sentence of the documents that these runs meet.**

- README, Configuration: "restart the server after you add, change or remove it". True, and the only place that says it; the product says nothing where the restart was left out.
- README, Configuration: "`/eidnara-status` says which name its captures go by". True for the route; for a person who has just written her name, `Name: none` reads as "the file has no name" and not as "restart me".
- The header of `resumed_task.rs`: "Both starts of one task have to name the same store, the same project behind the directory and the same principal." In `asa` and `ana` keeping to it is what gives the old value.

**What I would change.**

1. OpenCode's plugin reads the name again when a session's route is opened, as Pi does at `/new`, `/resume` and `/reload`. The file is small and is read at every start anyway. The sentence "restart the server" then goes.
2. Short of that, the status line says what it compares: `Name: none (read at <time> from <file>; the file names "alice" since <time>: restart OpenCode to go by it)`, and the first session that is opened while the file and the route disagree gets the same sentence once as a notice.
3. The list of memories in a session with no name says where the project holds memories under a name without showing them: a count is enough ("1 more is kept under a name and is not given to this session"). Today the person in `nas` sees one memory, the old decision, and has no way to learn from this harness that her correction exists.

**What this leaves unestablished.** The scripted model and the fixture daemon of the typed walk, each cell from a fresh data root, one host. The session was opened over OpenCode's server and not typed into its terminal; a terminal is one such server, and I did not check whether `/new` in a terminal behaves as a new session over the server does. Each stage starts an OpenCode server of its own, so "the server that was not restarted" is a server that began with no name in its file in each stage, not one process that lived through the daemon's restarts.

**Additions** (the ticket in work that stands nearest, #2419, and what these runs add to it): `OUTSIDE-use-two-findings-additions.md`.
