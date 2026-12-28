OUTSIDE use: "Which project is this session, and why?": one package directory is one project in Pi and two in OpenCode (the directory for its block, the root for its tools), each surface names one of them, and none gives the rule

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0 and OpenCode 1.19.6, x86_64 Linux; made-up text. One run, each cell once.

**Task 2: learn from a surface which project a session belongs to, and why.** The place: `~/work/orchard/packages/web-ui`, a package of a repository whose root is `~/work/orchard`. Every surface I found, word for word (`~/research/outside/runs/t0-doctor-webui.txt`, `t0-doctor-webui-oc.txt`, `t2-doctor-webui-noharness.txt`; `shots/t2-pi-webui-status.txt`, `t2-oc-webui-status.txt`, `t5-pi-webui-list.txt`, `t5-oc-webui-list.txt`; `runs/t9-oc-webui-search-docket.txt`):

| surface, in `packages/web-ui` | what it names as the project |
|---|---|
| `eidnara doctor` (both harnesses installed, no terminal) | none: "OpenCode and Pi are both installed, and with no terminal nobody can say which one to diagnose. Nothing was done. Name it with --harness opencode or --harness pi.", exit 1 |
| `eidnara doctor --harness pi` | "Project: /data/tsw/tmp/h214.paKp8r/h/work/orchard. Memory is kept under this path; another worktree or clone has its own." |
| `eidnara doctor --harness opencode` | "Project: /data/tsw/tmp/h214.paKp8r/h/work/orchard/packages/web-ui. Memory is kept under this path; another worktree or clone has its own." and two lines on "A session's memory search, memory tool and count go by /data/tsw/tmp/h214.paKp8r/h/work/orchard." |
| Pi, `/eidnara-status` | "Counts: 0 history_segments · memories 5 / Memory of /data/tsw/tmp/h214.paKp8r/h/work/orchard" |
| Pi, `/eidnara-memory-mark list` | "12 memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard, page 1 of 4." |
| OpenCode, sidebar and `/eidnara-status` | "Memories 12 / Count of …14.paKp8r/h/work/orchard / Block of …/orchard/packages/web-ui" |
| OpenCode, `/eidnara-memory-mark list` | "3 memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard/packages/web-ui, page 1 of 1." |
| OpenCode, the agent's `eidnara_search` answer | "Memory search and the memory tool go by the memories of .../work/orchard; this session's block, capture and list go by .../work/orchard/packages/web-ui." |

**Which.** Two projects for one directory, in three roles: Pi's project is the root; OpenCode's block, capture and list are the directory; OpenCode's tools and its count are the root again. Each surface is true for what it names. A person with both harnesses who runs the one command the README gives for looking (`eidnara doctor`) is first asked which harness, and the answer to "which project is this directory" changes with that choice. 6 typed lines to see all of it; 1 dead end (`eidnara doctor` alone).

**Why.** 0 of 8 surfaces say why. "Memory is kept under this path" and "Memory is kept by path" name a path and not the rule that chose it: the Git worktree root for Pi, the directory OpenCode was started in for OpenCode. "another worktree or clone has its own" is about other checkouts; here the same checkout has two. The rule stands in the README alone ("Scope and lifetime", lines 46 to 48, and the Search paragraph, lines 114 to 117), in two places, and a person who meets the two paths on a screen is given no pointer there.

**Smaller things on the same screens.**

- OpenCode's sidebar cuts both paths at the front, to 24 characters behind a "…" ("…14.paKp8r/h/work/orchard", "…/orchard/packages/web-ui"). With a package two levels deeper the two lines read "…14.paKp8r/h/work/orchard" and "…es/web-ui/src/components" (`shots/t2-oc-components-status.txt`); with a longer path to the checkout both ends can read alike. "Count of" and "Block of" are the only words that say these are two memories, and the number beside them (12) is not the number of statements this session can be given (3).
- In the nested repository `packages/vendor-kit` the sidebar has one line ("Count of …hard/packages/vendor-kit") and no "Block of": there the two are one, and the missing line is how a person would see it.
- Every status dialog of this walk carries "This checkout was made today. Memory is kept by path: anything that was stated at this path before then is listed by /eidnara-memory-mark list and can be given to the agent." In `packages/web-ui` in OpenCode "this path" is the package, in Pi the root; the sentence does not say which.

**Where in the code.** The lines of all these surfaces come from `packages/opencode-plugin/src/shared/memory-project.ts` (`statusProjectLines`, `searchProjectLead`, `doctorProjectLines`, `shownRootEnd` for the cut paths) and the Pi status dialog (`packages/pi-plugin/src/dialogs/status-dialog.ts`); `eidnara doctor` is `packages/cli/src/commands/doctor-pi.ts` and its OpenCode twin.

**What I would change.** One line, the same on every surface, that gives the rule with the path: Pi "Memory of <root> (the Git checkout that holds <dir>)"; OpenCode "Block, capture and list: <dir> (the directory OpenCode was started in). Search, memory tool and count: <root> (the Git checkout that holds it)". In the sidebar cut paths from the checkout's root on, not at the front. Have `eidnara doctor` with two harnesses and no terminal print the project line of both in place of nothing.
