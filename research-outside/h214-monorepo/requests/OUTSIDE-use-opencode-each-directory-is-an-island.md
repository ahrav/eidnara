OUTSIDE use: In OpenCode each directory of a monorepo is a memory of its own: a rule for the whole repository reaches no package, and a package's rule does not reach two levels below it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, x86_64 Linux; a scripted model behind the seat's proxy; made-up text. One run, each cell once.

**The person.** One repository `~/work/orchard`, eight packages under `packages/`; `vendor-kit` is a repository of its own inside the tree. They start `opencode` where they work.

**What I typed** (one plain sentence a message), in OpenCode:

| typed in | sentence |
|---|---|
| root | o1 "Every changelog entry in this repository ends with the name of its author." |
| root | o2 "In the web-ui package every stylesheet is a CSS module next to its component." |
| `packages/web-ui` | o3 "Every release tag in this repository is signed by the person who cut it." |
| `packages/web-ui` | o4 "In this package the stories live in a folder named stories under src." |
| `packages/web-ui` | o7 "A docket in this package is the drawer that shows a visitor's saved filters." |
| `packages/ingest` | o5 "In this package every parser raises a ParseFault and never returns None." |
| `packages/billing` | o6 "A docket in this package is the queue of invoices that wait for a tax check." |
| `packages/web-ui/src/components` | o8 "Widgets in this folder read their spacing from the scale file and never from pixels." |
| `packages/vendor-kit` | o9 "This kit follows upstream's formatter settings and never the outer repository's." |
| `packages/reports/templates/monthly` | o11 "Monthly templates in this folder keep their totals in the last row." |

**What a new OpenCode session at each place was given** (the `<project-memory>` block of its first request as the proxy logged it, `~/research/outside/runs/t1-oc-held-by-place.txt`; p1 to p11 are the sentences typed in Pi, at the root and in six directories below it):

```
opencode root (.) seq=71 holds: p1 p2 p3 p4 p5 p6 p7 p8 p10 p11 o1 o2
opencode webui (packages/web-ui) seq=74 holds: o3 o4 o7
opencode apiclient (packages/api-client) seq=77 holds:
opencode components (packages/web-ui/src/components) seq=80 holds: o8
opencode ingest (packages/ingest) seq=83 holds: o5
opencode billing (packages/billing) seq=86 holds: o6
opencode vendorkit (packages/vendor-kit) seq=89 holds: p9 o9
opencode reports (packages/reports) seq=92 holds:
opencode monthly (packages/reports/templates/monthly) seq=94 holds: o11
```

Counts:

- o1, a rule for the whole repository typed at the root: given at the root and in 0 of the 7 places below it.
- o2, a rule of `web-ui` typed at the root ("In the web-ui package ..."): given at the root, and not in `packages/web-ui` nor in `packages/web-ui/src/components`, the two places it is about.
- o3, a rule for the whole repository typed inside `web-ui`: given in `packages/web-ui` alone, 1 of 9 places.
- o4 and o7, rules of `web-ui` typed in `packages/web-ui`: not given in `packages/web-ui/src/components`, two levels below.
- `packages/api-client` and `packages/reports`: an empty block, with 12 statements stored for the root two levels above.
- The root session holds the ten sentences that were typed in Pi, two at the root and eight below it (p2, p4 to p8, p10 and p11 name a package or "this folder"), and none of the eight typed in OpenCode below the root.
- `<project-docs>` follows the same rule: the session in `packages/web-ui` was given `packages/web-ui/ARCHITECTURE.md` ("# Architecture of web-ui"), the root session the root's, and the Pi session in `packages/web-ui` the root's (seq 54).

**Task 1 in OpenCode ("state a rule for the whole repository"): no way but to type it once in every directory I ever start OpenCode in.** For this tree that is the root, eight packages and each folder below them that I start in. What I tried, by the documents alone:

1. README, "Scope and lifetime": "an OpenCode session's project is the directory OpenCode reports for it". It does not say that this is the directory I started in, and that a folder below a package is one more project; "Moved and copied checkouts" says "A project is a folder, not a repository".
2. The sidebar and `/eidnara-status` in `packages/web-ui` (`shots/t2-oc-webui-status.txt`):
   ```
   Memory
   Memories                         12
   Count of  …14.paKp8r/h/work/orchard
   Block of  …/orchard/packages/web-ui
   ```
   "Memories 12" stands beside a block of 3: the count is the root's, the block the directory's. The two labels are the only words for it, and both paths are cut at the front (a longer home hides the difference).
3. `eidnara doctor --harness opencode` run in `packages/web-ui` (`runs/t0-doctor-webui-oc.txt`): "Eidnara project config: .../work/orchard/.eidnara/eidnara.jsonc" and three lines below "Project: .../work/orchard/packages/web-ui. Memory is kept under this path; another worktree or clone has its own." The settings come from the root, the memory from the directory; "another worktree or clone" is not what this is.
4. Start OpenCode at the root always: then the block holds every package's Pi-typed sentence (finding `OUTSIDE-use-pi-gives-every-packages-rules-to-every-package`) and none typed below.
5. `opencode <dir>` or `--dir`: not tried; the README names neither.
6. Have the agent write it: typed in `packages/web-ui`, "Remember for the whole repository that every dashboard query goes through the reports gateway." The scripted model called `eidnara_memory` with `create`; the tool answered `"outcome":"applied" ... "served":"search_only","note":"Stored for search. It has no line of its own in <project-memory> ..."` (seq 255). A new session in `packages/ingest` had no such line in its block (seq 259) and found it when asked to search ("Found 1 result for "dashboard"", `trust=[labeled] (kept for search; no line of its own in <project-memory>)`, `runs/t1-oc-ingest-search-dashboard.txt`). So the one statement that reaches every directory of the repository in OpenCode is one the agent wrote, it is found only when the agent thinks to search, and `/eidnara-memory-mark list` in that session cannot show or mark it.

**Beside Pi.** The same person in the same directory gets, in Pi, the root's 12 sentences everywhere, and in OpenCode the directory's own. Pi names the project of `packages/web-ui` as `.../work/orchard` (`/eidnara-status`: "Memory of /data/tsw/tmp/h214.paKp8r/h/work/orchard"), OpenCode as `.../work/orchard/packages/web-ui`. A rule typed in `packages/web-ui` in Pi is given to OpenCode at the root alone; a rule typed there in OpenCode is given to no Pi session at all (o3 to o8 and o11 are in none of the nine Pi blocks).

**Where in the code.** `packages/opencode-plugin/src/shared/memory-project.ts`, `memoryRoots` (line 55): the block, capture and list key the project by the session's directory (`session`), the tools by the worktree root (`checkout`) (the tool's own answer says so: "Memory search and the memory tool go by the memories of .../work/orchard; this session's block, capture and list go by .../work/orchard/packages/web-ui").

**What I would change.** One rule for both harnesses: the project of a session below a checkout's root is the checkout's root (as Pi and OpenCode's own tools already have it), and the directory the statement was typed in is kept with it, so that a block can order or leave out by place. Until then: the README's sentence on OpenCode's project should say "the directory you start OpenCode in, also where that is a folder inside a checkout: each such folder has a memory of its own, and a rule typed at the root is not given below it", and the sidebar should print both paths whole or from the checkout's root on.
