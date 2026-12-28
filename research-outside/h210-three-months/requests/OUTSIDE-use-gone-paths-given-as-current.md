OUTSIDE use: after three months, every rule that names a path or a command that is gone is given to the agent as current, with no word of its age

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months". Build: default branch at `61e637ee4`, made and packed by the README's Install steps, Pi 1.10.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, x86_64. The project `saltmarsh` (made-up) was laid by typed lines in Pi and OpenCode with every process of the product under a clock of my own that read 31 July to 27 September 2026 (a preloaded library over the wall-clock calls of my own processes, carried across each exec; the daemon's own log lines read `2026-07-31T18:58:09Z`), then stopped, file times set back 92 days, and opened again on the real clock on 28 December 2026 at 19:09 UTC with no preload. While I was "away" a colleague's four commits (12 October to 5 December) renamed `engine/` to `solver-core/`, moved `fixtures/tides` to `testdata/tides`, deleted `docs/STYLE.md` and replaced `./tools/check.sh --all` by `make verify`. Of the 60 rules in memory, 18 name one of these four things.

**What the agent is given.** The first request of each session, as my proxy holds it (`proxy/model-requests.jsonl`, `runs/t1-*-block.txt`):

| session | typed to open it | request | "User stated" lines in `<project-memory>` | of the 18 that name a gone thing | lines with a date or an age |
|---|---|---|---|---|---|
| Pi, the session of 27 September | `pi -c` | seq 322 | 60 | 18 | 0 |
| Pi, new | `pi` | seq 324 | 90 | 18 | 0 |
| OpenCode, the session of 27 September | `opencode -s ses_f1bb…` | seq 329 | 90 | 18 | 0 |

A line reads `mem_10aab8194660c4021bdfab43a9c39a4a: User stated: Regenerate engine/tables/index.json after a table changes.` The block's one date is of a document, not of a rule: `README.md (changed 2026-12-05)` under `CHANGED_DOCS`. That list held the README alone in all three requests: `docs/STYLE.md`, which five rules cite and a commit of 20 November deleted, is not on it. The old session's conversation does carry the gap (`<!-- +13w 1d -->` ahead of my new message, in Pi and in OpenCode), so the product knows the age of what was typed and says it there; the rules beside it have none. No screen said anything at either open: Pi's footer read `eidnara: 3K (2%) · on`.

**An agent that follows such a rule.** My scripted model does what the request's own text tells it: for the typed line `Run the project check as my rules say.` it takes the command from the first rule of the request that gives one. In the new Pi session (seq 326 on):

```
 Run the project check as my rules say.
 $ ./tools/check.sh --all
 /bin/bash: line 1: ./tools/check.sh: No such file or directory
 Command exited with code 127
```

The product then stored the failure and left the rule where it was. `/eidnara-memory-mark list command` showed both: `not in block: Tool failure recorded from the result of bash at 2026-12-28T19:13:02.798Z: the harness mar…` and, under `list check.sh`, `block: User stated: Run ./tools/check.sh --all before every commit.` The next new session was given the rule again, until I marked it stale by hand.

**The product can date a rule, and does so only beside a named file.** After I named a file that exists (`Open the file README.md …`, one typed line, the agent read it), the next new session's block held a `NAMED_FILES` section, and every listed rule ended in the minute it was recorded: `User stated: Print every tide height in metres with three decimals. [2026-08-30T19:01Z]`, with a note that tells the agent how to weigh a statement against a file's last change (`runs/t5-pi-block-with-named-file.txt`: 71 dated lines, 7 of 4 August, 6 of 30 August, 8 of 19 September, 50 of 28 December). In the first sessions of my return no such section stood, because the one file I had named before I left, `engine/tables/klm.csv`, lay under the renamed directory and is no longer listed. So the repository change that made 18 rules false is also what took the dates off all of them.

**Where it stands.** `crates/daemon/src/canonical_memory.rs:97` ("A statement's recorded minute is outside the proof: the mark is there only while the same read lists a file"); `crates/daemon/src/memory_render.rs:96` (`NAMED_FILES_NOTE`, the only place that explains the minute); `packages/opencode-plugin/src/shared/memory-project.ts:25` ("A memory carries no time of its making, so nothing says whether one is older than the checkout"); the tool-failure record is written by the Pi recorder with no link to the rule whose command it ran.

**What I would change.** (1) Date every statement line of the block whether or not a file is listed; the minute is already read from `commit_log` for the dated form. (2) When the block is composed, test each path-like word of a rule against the tree, as `NAMED_FILES` already tests "each file existed when this block was composed", and mark a rule whose path is not there (`names engine/tables, which this checkout does not hold`) for the agent, and in `/eidnara-memory-mark list` for the person. (3) When a recorded tool failure's command stands word for word in a rule of the block, say so in the list beside that rule.

**Limits.** One run, one host, each cell once. The model is a script: it shows what reached a request and that a literal reader of the rule runs a dead command, not what a real model would have done with it. The checkout's `.git` was made today on this host (a birth time cannot be set back), so the status and the list also said `This checkout was made today. Memory is kept by path: …`; a person's own checkout of three months would not get that line.

Files: `research-outside/h210-three-months/` on `eid-outside/eid-1/outside-h210-usability` (`runs/t1-pi-old-block.txt`, `runs/t1-pi-new-block.txt`, `runs/t1-oc-old-block.txt`, `shots/t1-pi-new-check.txt`, `runs/t5-pi-block-with-named-file.txt`, `shots/typed.log`).
