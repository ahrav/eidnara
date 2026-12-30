OUTSIDE explore: no surface says under which name a session runs, and a running harness keeps the name it read at its start

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h299 (explore, fields), the bet "the name that came later". Build `origin/main` at `a611e993f0d347baeceb130422e80298c72ca9e1`, installed by the README's Install block on this host (x86_64), Pi 1.12.0, OpenCode 1.19.6, a scripted model. Rig and records: `outside/h299/` on `eid-outside/eid-1/outside-h299-fields`.

**What I saw.** The lead asked for the smallest story in which the status and the memory commands disagree on the name. They never disagree, because neither of them says a name. In round 3 (39 runs, 150 steps, 111 of them with a `principal` in the user file) I read 195 answers of `/eidnara-status` and 150 answers of `/eidnara-memory-mark list` (every page): 0 name a `principal`, and 0 mark a listed memory as kept for the user alone. `eidnara doctor --harness pi` and `--harness opencode`, run with `"principal": "bob"` in the file, print 0 lines that hold `principal` or `bob`. The search's answer carries no such mark either. The one place that shows it is the `<project-memory>` block, which the model is sent and the person does not read: `mem_<id>: (for this user alone) User stated: ...`.

So a person cannot ask the product "who am I to you now?", and three ordinary stories end wrongly without a word:

1. **The name set while the harness runs** (story 7, Pi and OpenCode; story 16, OpenCode). The file says `alice`; the running process read no name at its start. A rule typed now, also behind `eidnara daemon restart`, also in a new session on the running OpenCode server, is stored for the project: `s07-pi e2`, `s07-oc e2`, `s16-oc e2`: `c:zq7c2 ... onDisk: project`. Everybody on the project is served it. The README says of OpenCode "restart the server after you add, change or remove it", and of both "name yourself ... before you start a session"; Pi reads the file anew for a new session inside the running process (`s16-pi e2`: `onDisk: alice`), as "before you start a session" allows, and OpenCode does not; no document says the difference.
2. **The name taken out or changed while the harness runs** (story 15, Pi and OpenCode; story 17, OpenCode). The file has no name, or `bob`; the running process still is `alice`. It goes on being served alice's rows (`s17-oc e2`, a new session on the running server: the block holds `(for this user alone)` with alice's statement, the list and the search hold it), and a rule typed now is stored for `alice` (`s15-pi e2`, `s15-oc e2`, `s17-oc e2`), where no session reads it once the harness is restarted. For the source's statement that a changed membership ends access: in OpenCode it ends at the server's restart, not at the change.
3. **The name with one byte more** (story 8: `alice`, then `alice` and a space, as an editor or a template leaves it). Every statement of the person is gone from every reader. The list says, word for word:

```
<root> has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.
The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of whether that file turns memory off, and warns of a file that it could not read whole.
To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." ...
```

and the status says `- Memories: 0` and `Capture is on`. Both send the person to look for a switch that is not off. The rows stand on disk under the first name (`s08-pi`: `zq8c1 owner alice`, `zq8c2 owner "alice "`), and the first name brings them back.

**The counts** (round 3). Rules stored under another owner than the name in the file at the moment they were typed: 6 in 6 runs (`s07-pi`, `s07-oc`, `s15-pi`, `s15-oc`, `s16-oc`, `s17-oc`). Statements that no reader shows at the story's end because the file holds another name than they were written under: 15 in 14 runs, each of them as the README's rule has it, and none of them named or counted by any surface. Surfaces that say the name in force: 0 of 345 answers.

**Where it stands.** `packages/opencode-plugin/src/hooks/context/module-transport.ts` (`configurePrincipal`: "for each route that this process opens from now on. A route that is open keeps the name it was opened with"); `packages/pi-plugin/src/index.ts` (the factory calls `configurePrincipal(config.principal)` at each run); `packages/opencode-plugin/src/index.ts` (once, at the plugin's start); the status texts of `packages/pi-plugin/src/commands/eidnara-status.ts` and `packages/opencode-plugin/src/hooks/context/command-handler.ts`; the empty list's text in `packages/opencode-plugin/src/shared/memory-list.ts`.

**What I would change**, and prototyped on the seat's branch for its first part (request `OUTSIDE-explore-name-prototype`):

1. `/eidnara-status` says the name that the process runs under, and that it read it at its start: `Name: "alice" ("principal" in your eidnara.jsonc, as this process read it when it started)...` or `Name: none...`. With that line the three stories above each show on one screen (the file says one thing, the line another; the line shows the space inside the quotes).
2. The empty list's hint names the name beside the switch: "or your `principal` is another than the one these were stated under".
3. The README says in one sentence that Pi reads the name at each session's start and OpenCode at the server's.

**Limits.** One host, a scripted model, stories 7 and 8 and 15 to 17 run twice a harness. OpenCode's terminal was not on a screen: the rig read the commands' answers over the server's API. The doctor was read once for each harness.
