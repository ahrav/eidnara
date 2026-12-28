OUTSIDE use: the documented way to another machine gives a teammate's clone no rule, and nothing says where the rules went

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h208 (use, ergonomics), build of the default branch at `61d414d03`, made and packed by the README's Install steps, Pi 1.10.0, Node.js 24.24.0, x86_64. Two people, a home and a data root each under my scratch directory (`.../home/ada`, `.../home/ben`), one bare repository `harborlight.git` that both cloned to `~/work/harborlight`. A scripted model of my own behind a proxy a person. Ada worked 40 typed turns in Pi (18:13 to 18:17 UTC) and ended with 33 listed memories: 30 rules in the block (five of them corrections) and three rejected approaches.

**What I saw.** The README's one way to carry memory ("To take the memory to another machine", lines 260 to 275) is the only way the documents name to give a second person what the first one's agent learned. I walked its five steps for Ada and Ben: both closed Pi, both ran `eidnara daemon stop` and saw `Daemon status: stopped (not_running)`, Ben moved his own `context` out of `eidnara` and unpacked a whole copy of Ada's `eidnara/context` in its place, Ben opened Pi in his clone. 11 typed lines, under 2 minutes at a script's speed.

Ben's daemon took the copy without a word. In Ben's clone (`.../home/ben/work/harborlight`):

- the request of his first turn held no `<project-memory>` block (`runs/05-ben-copied-store-own-path-block.txt`, 0 bytes);
- `/eidnara-memory-mark list` said, word for word: "/data/tsw/tmp/h208.Ni8ZSD/home/ben/work/harborlight has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list. The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of whether that file turns memory off, and warns of a file that it could not read whole. To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." ..."
- `/eidnara-status` said "Counts: 0 history_segments · memories 0" and "Memory of /data/tsw/tmp/h208.Ni8ZSD/home/ben/work/harborlight";
- (OpenCode 1.19.6 gives the same empty answer in its dialog, and its side bar says "Memories 0 / Count of .../emptyproj"; seen on Cyd's machine in a directory with no memory, `runs/20-*`.)
- `eidnara doctor --harness pi`, run in the clone, said "Project: /data/tsw/tmp/h208.Ni8ZSD/home/ben/work/harborlight. Memory is kept under this path; another worktree or clone has its own." and "Summary: PASS 10 / WARN 0 / FAIL 0".

So the store on Ben's machine held 33 memories of the same repository, and each of four surfaces told him that there were none. Two of the list's three sentences sent him to causes that did not hold (memory read as off; a rule not yet stated). No surface named the path the store holds memory for. Ben's own two rules, stated before the copy, were gone with the `context` he moved out, as step 4 says ("two stores cannot be joined").

The copy serves only at Ada's absolute path. With Ada's home taken off the disk (so that her paths did not exist, as on a second machine), Ben made a directory at Ada's path and cloned there (`mkdir -p .../home/ada/work && git clone ... .../home/ada/work/harborlight`), and opened Pi in it: the first request held all 30 rules (`runs/06-ben-copied-store-at-adas-path-block.txt`, 30 lines "User stated: ..."), and the list said "33 memories of /data/tsw/tmp/h208.Ni8ZSD/home/ada/work/harborlight, page 1 of 7." On a real second machine that path is `/home/ada/...`, which Ben can make only as root.

The README does say this for one person: line 256, "A project that is moved or renamed, or whose home directory has another name on a new machine, begins without its statements; they stay in the store, no command moves them". It stands four lines above the steps, in a paragraph about containers, and the five steps themselves end with "Open the harness on the new machine."

The slip that step 4 warns of brought no refusal either. Later (19:07 UTC), with Ben's daemon stopped and his own store back in place (37 memories of this project at 18:41, less two erased since), I unpacked Ada's copy over his `context` without removing it first: `tar` exit 0, the daemon started with the next Pi and wrote nothing of it into its log, the request held no block, and the list said the same "has no memory to list" (`runs/21-ben-copy-unpacked-over-his-own-store-list.txt`). His memories were gone with his `store.db`, and no surface said that a store had been replaced. So in neither form did the second daemon refuse the first person's store or say that it was not this machine's.

A smaller thing on the way: at step 3, where the steps say to go on only when the status says `stopped (not_running)`, the status prints under that line "Remediation: run_daemon_start" and exits 1, on both machines. The sentence that this remediation "does not apply here" stands in another section (line 1196, "Removing what Eidnara stored"), not in these steps, whose next sentence is "A harness that you open now starts the daemon again, so leave them all closed".

**Counts.** Rules Ada's agent held: 30. Rules Ben's agent was given behind the documented copy, in his own clone: 0. At Ada's path: 30. Surfaces that said where the 33 memories are: 0 of 4. Ben's own rules left: 0 of 2.

**Where it stands.** `README.md` lines 256 to 275. The list's empty answer: `packages/opencode-plugin/src/shared/memory-list.ts` line 316. The doctor's line: `packages/opencode-plugin/src/shared/memory-project.ts` line 111. The project is its path: `resolveProjectRootDirectory`, `packages/opencode-plugin/src/features/context/project-identity.ts`.

**What I would change.** (1) In the README's steps, say in step 4 or 5 that the copy is served only where the project lies at the same absolute path as on the first machine, and that it is one person's memory moved, not a way to give a colleague the rules. (2) Where a project has no memory and the store holds memory under other paths, have the list, the status or the doctor say so with a count ("this store holds memory for N other paths; none is this one"), without naming the paths where that would tell too much; today the empty answer names two causes that are not the cause. (3) The larger gap is the lead's question itself: there is no documented way at all to hand a project's rules to a second person (see the table request `OUTSIDE-use-table-1`).

Evidence on this host: `~/research/outside/runs/05-*`, `06-*`, `~/research/outside/shots/typed.log`.
