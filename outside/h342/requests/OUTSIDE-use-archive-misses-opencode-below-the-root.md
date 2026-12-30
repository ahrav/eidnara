OUTSIDE use: an archive of a project leaves the memory of OpenCode sessions that were started in a folder below its root in use, `show` reads "archived" for that folder, and no command archives it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h342 (use, usability), x86_64, build of the default branch at f5f554ed3 installed by the README's Install block, Pi 1.12.0, OpenCode 1.19.6, scripted model that takes each sentence beginning "We always" for a rule. Project `alpha` is a Git checkout at `$S/w/alpha`; `$S/w/alpha/sub` is a plain folder in it.

**What the documents say.** README, "Turning Eidnara off": "To take one workspace's memory out of use and keep it, archive it [...]. For the memory of a project that a harness works in [...] add `--directory` with the project's root to `show`, `archive` and `restore`: the directory alone then says whose memory is meant." Of the delete the README says that it "does not delete what OpenCode captured in a session that started in a directory below it"; of the archive it says nothing of the kind.

**What ran.**

1. An OpenCode session started in `$S/w/alpha/sub` typed "We always vendor alpha sub modules zq1a50."; a Pi session started in the same folder typed "We always doc alpha sub packages zq1a51.". `workspace show --workspace any --directory $S/w/alpha` went from `"memories":3` to `"memories":4`: Pi's rule is alpha's. OpenCode's rule stands under a scope of its own, `project:9c869e025b3e50a1...` (alpha is `project:3f97a57599a61b19...`), and the store roots that session at `"project_root":".../w/alpha/sub"`.
2. `eidnara-host workspace archive --workspace any --directory $S/w/alpha --operator ops-h342` printed `{"state":"archived","at":"2026-12-30T15:07:12Z"}` and "the workspace is archived; its memory is kept and its people are served as with memory off", exit 0.
3. In the open OpenCode session in `sub` I typed "We always fuzz alpha sub parsers zq1a52.": a capture request went to the model one tenth of a second later and the rule was stored (`mem_af96afec...`, live). The Pi session in `sub` typed "We always bench alpha sub code zq1a53.": no capture, as for alpha.
4. A new OpenCode session in `sub`, one typed line: its request held a `<project-memory>` block of 572 bytes with both rules (zq1a50 and zq1a52). A new Pi session in `sub`: 0 bytes.
5. `workspace show --workspace any --directory $S/w/alpha/sub` printed `{"memories":4,"kept_for_one_person":0,"state":"archived","operator":"ops-h342","at":"2026-12-30T15:07:12Z","root":"$S/w/alpha"}`: for the folder whose OpenCode sessions are being served and are storing, the operator reads "archived", with alpha's count.
6. The folder's own memory cannot be archived: `workspace archive --workspace any --directory $S/w/alpha/sub --operator ops-h342` answered "archive refused: $S/w/alpha/sub is inside $S/w/alpha, and the archive would take all memory of $S/w/alpha out of use; give that folder if you mean it; nothing was written", exit 1.

So for the people of one checkout an archive has two outcomes by harness and by the folder in which the session was started, the operator's one reading command shows the same line for both, and one of the two memories has no archive at all. Counts: with alpha archived, 1 of 1 rule typed in OpenCode below the root was stored, and 2 of 2 of that folder's rules were given to its next OpenCode session.

**Where it stands.** The project of an OpenCode session is the folder it starts in; the operator's commands resolve `--directory` to the Git worktree root and refuse a folder below it (`crates/daemon/src/bin/eidnara-host.rs`, the workspace commands; README lines 1349 to 1355, 1480 to 1486 and 1560 to 1564).

**What I would change.** At the least the README's archive paragraph says what the delete's says: an archive of a checkout's root does not reach what OpenCode captured, and serves, in a session started below it. Better, `show` prints for a folder below a root whether sessions are rooted at that folder itself, and `archive`, `restore` (and `delete-memory`) take such a folder where the store holds a project rooted there, in place of refusing it.

**Limits.** One host, one run, one folder one level below the root; OpenCode over `opencode serve`, Pi over its RPC mode. Records: `~/research/outside/walk.log` (act 2.8), on the branch `eid-outside/eid-1/outside-h342-usability` under `outside/h342/`.

**Replay.** Walked once more on a fresh data root (`replay.log` beside `walk.log`, part R4): the OpenCode session in `sub` stored its rule typed behind the archive, its next session was given 572 bytes with both rules, `show` for `sub` read `"state":"archived"` with the root's count, and `archive` of `sub` was refused in the same words.

**At the head of ticket #2270's branch** (`eid/eid-1/2270-intake-under-archive`, 96044ef09; `replay-2270.log`, part R4) the same: the OpenCode session in `sub` stored its rule typed behind the archive of the root, its next session was given 572 bytes with both rules, `show` for `sub` read `"state":"archived"`, and `archive` of `sub` was refused.
