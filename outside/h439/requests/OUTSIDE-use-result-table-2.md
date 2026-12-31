OUTSIDE use: result table, part 2: the same lines with a real Pi session behind the project, and the README's sentences on the list, each against a run

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1, default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f. Part 1 had no harness, so no line of `eidnara projects` with a path, a `directory` word or a `waiting` count. This part has them. It stands on the repository's own scripted-model road, as `packages/e2e-tests/scripts/typed-walk.ts` drives it: the pinned Pi that the package installs, the fixture daemon (`direct_host_fixture`, debug build of the same commit) and a scripted model peer on the loopback that answers each reading of a message for memory. The list is read by the installed command line of part 1; the operator's lines by `target/debug/eidnara-host`, the build that the fixture's own walks use beside it. Three scripts of the seat, each a world of its own that ran once in under 20 s: `rig/roads.ts` (R), `rig/roads2.ts` (Q), `rig/roads3.ts` (X); logs `out/roads.log`, `out/roads2.log`, `out/roads3.log` on the seat's branch. `$W` is the project's folder, a checkout's root.

| Record | What was done | The list's line, word for word | Beside it | For O3.1 |
| --- | --- | --- | --- | --- |
| R00, R01 | a daemon with empty stores; then a Pi session opened, nothing typed | `This data root holds memory for no project.`; `--json`: `{"kind":"projects","projects":[],"more":0}` | | a session that typed nothing leaves no line |
| R02 | one rule typed in Pi, read by the scripted model and stored | `$W  directory: here  memories stored: 1  waiting: none` | `show`: `{"memories":1,…,"root":"$W"}` | for |
| R03, R04 | a second rule typed, its reading held at the model; then Pi closed | `$W  directory: here  memories stored: 1  waiting: 2 (Pi)` | the 2 are the typed message and the agent's answer, as `/eidnara-memory-mark` counts them | for: what is not yet accepted is counted apart |
| R05 | `workspace delete-memory --workspace any --directory $W --operator opr-h439`: `{"joined":[],"state":"done"}`, exit 0 | `$W  directory: here  memories stored: 0  waiting: none` | `show`: 0 | **for**: the delete took the memory and both waiting messages |
| R06, R07 | the held answer released; 8 s later; then the same delete again (`done`) | `$W  directory: here  memories stored: 0  waiting: none`, both times | `show`: 0 | **for**: an answer that was at the model when the delete ran made no memory |
| R08 | a new Pi session stated the first rule again and was closed | `… memories stored: 1  waiting: none` | | as the README says: the same words stated again are stored anew |
| R09 | `mv $W $W-moved` | `$W  directory: gone  memories stored: 1  waiting: none` and under it `An empty directory at that path, with no link on the way to it, reaches these memories again. Making it can need rights that you do not have, as under another person's home.` | `show --directory $W`: `show refused with directory_unresolved`, exit 1; `show --directory $W-moved`: 0 | as README lines 874 to 875 say |
| R10, R11 | the advice followed: `mkdir $W`; then the delete at the old path (`done`) | `directory: here  memories stored: 1`, then `memories stored: 0` | `show --directory $W`: 1, then 0 | for: the advice leads to the memory, and the delete reaches it |
| R12 | `rmdir $W` | `$W  directory: gone  memories stored: 0  waiting: none` | | the line of a project with no memory, no waiting message and no folder stays: the wire document lists a project "for which the stores hold a live memory, a pending capture source … or a session root", and the session's rows stand. Seen once; no command of this walk took the line away, and `/eidnara-forget` "leaves out … one whose folder is missing" (README, lines 1638 to 1639), which this rig could not run |
| Q01, Q02 | one rule stored, a second held at the model, Pi closed, then the folder moved | `$W  directory: gone  memories stored: 1  waiting: 2 (Pi)`, the sentence of R09, and `While that directory is gone, no session that you open elsewhere on this machine sends what waits here. `` `/eidnara-memory-mark drop-waiting all` ``, typed in a session of the harness named, drops what still waits to be read for memory in every project of that harness under the same `principal`, or none.` | | |
| Q03 | a Pi session opened at `$W-moved`, nothing typed | the three lines of Q02 unchanged; no line for `$W-moved` | | the session elsewhere sent nothing of what waits, as the line says |
| Q04 | the advice followed: `/eidnara-memory-mark drop-waiting all --yes` typed in that session | `$W  directory: gone  memories stored: 1  waiting: none` | | **for**: the drop reached the two messages of the project whose folder is gone |
| Q05 | the held answer released; 8 s later | the same line | | for: nothing came back |
| Q06, Q07 | `mkdir $W`, the delete at the old path (`done`), `rmdir $W` | `$W  directory: gone  memories stored: 0  waiting: none` | `show`: 1 before the delete | as R12 |
| X03 | one typed rule; two rejected approaches seeded into the project, one with `Expires at` in 2023 | `$W  directory: here  memories stored: 3  waiting: none` | `show`: 3; `/eidnara-memory-mark list --all`: `2 memories of $W.`; `/eidnara-status`: `- Memories: 2, 1+ by search alone`; a Find: 2; `workspace export`: `"records":3` | **against**: finding `OUTSIDE-use-an-expired-approach-is-counted-exported-and-read.md` |

A first try of Q asked `/eidnara-memory-mark drop-waiting all` without `--yes`; the command asks a question there, which the rig did not answer, and the run ended at its 60 s bound (`out/roads2-first-try.log`). That is the rig's, not the product's.

**The README's sentences on the list (lines 872 to 879 at 92e7843059), each against a run.**

| Sentence | Run | Held |
| --- | --- | --- |
| "`eidnara projects` shows up to 256 projects of your data root, with their stored memory counts and what waits in each, says how many more were not shown, and opens no session" | B01: 256 lines and `4 more projects are not shown.`; R02, R03 | yes; "opens no session" was not measured |
| "The store names a project by a digest of its root's path, and the command prints the path where the store keeps one" | E25: `printf %s <root> \| sha256sum` is the line's digest for a project; for a host's workspace the root is one that no document names | yes for a project; a host's workspace is not covered by the sentence (finding on the join) |
| "Moving a project leaves its memories under the old project's digest, and the command shows the old path if the store still keeps it" | R09 (path kept), L11 (no path kept) | yes |
| "The count is of the memories stored, also those that you rejected" | not run for a rejected memory; for an expired one X03 and L09 | not contradicted; silent on an expired and on an archived one |
| "It asks the daemon of the shell's own data home" | E17, E27 | yes; the refusal does not name the data home |
| "What waits in projects that are not shown is not told" | not run | |
| "Of what waits, the count holds what waits under every name and under none" | not run with a name | |

Two README sentences of another place are contradicted by X03: "`/eidnara-memory-mark list` in the harness shows the memories stored for the project" (lines 68 to 69) and "`list --all` prints every memory of the one read in one answer" (line 73): the list printed 2 of the 3 that `eidnara projects` calls stored, with no word of the third.

**Limits.** One host; each script once; the fixture daemon and debug programs, not the installed release build; Pi alone, no OpenCode session; the model scripted, so no word of a real model's reading; `/eidnara-forget` not run, since the rig names its daemon by `host.connection_file`, under which the command deletes nothing (README, line 1642).

**Added at 14:15 UTC: the second runs of R and Q.** `rig/roads.ts` and `rig/roads2.ts` ran once more, each in a new world (`out/roads-second.log`, `out/roads2-second.log`). The lines that `eidnara projects` printed at the records R00 to R12 (14 lines) and Q01 to Q07 (12 lines) are equal byte for byte in the two runs. By the second run the plugin and the debug `eidnara-host` were the seat's two prototypes, which do not touch the list; `show` there ends with the member `project`. X ran once on the default branch's plugin and once more on the first prototype's (`out/roads3-prototype.log`), where the list's lines of `eidnara projects` are again `memories stored: 1`, `3` and `3`.
