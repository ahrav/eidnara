OUTSIDE use: The list of memories cannot be narrowed to a package: Pi's has no place and shows three rows of a word search with no next page, OpenCode's holds one directory and stands beside the count of another

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0 and OpenCode 1.19.6, x86_64 Linux; a scripted model behind the seat's proxy; made-up text. One run, each cell once.

**Task 5: list and correct the rules of one package alone** (`packages/web-ui` of the repository `~/work/orchard`). In Pi five stored sentences are about `web-ui`: two typed at the root that name it ("In the web-ui package ...", one of them typed in OpenCode at the root), two typed inside it ("In this package the tests live beside the component ...", "A ledger in this package is the sidebar ..."), one typed two levels below ("Components in this folder ..."). The store held 12 for the project.

**Pi, session in `packages/web-ui`** (screens under `~/research/outside/shots/`):

| typed | answer |
|---|---|
| `/eidnara-memory-mark list` | "12 memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard, page 1 of 4." Three rows a page: an id and "block: User stated: ..." (`t5-pi-webui-list.txt`). No row says where it was typed, in which session or when. |
| `/eidnara-memory-mark list web-ui` | "2 of 12 memories ... with "web-ui"": the two typed at the root. None of the three typed inside the package (`t5-pi-webui-list-webui.txt`). |
| `/eidnara-memory-mark list packages/web-ui` | "No memory of .../work/orchard has "packages/web-ui"." (`t5-pi-webui-list-path.txt`) |
| `/eidnara-memory-mark list this package` | "5 of 12 memories ... with "this package". The first 3 are listed; add a word to narrow them." The three listed are of `reports`, `billing` and `ingest`; the two of `web-ui` are the fourth and fifth (`t5-pi-webui-list-thispackage.txt`). |
| `/eidnara-memory-mark list this package 2` | "5 of 12 memories ... with "this package 2". The first 3 are listed": the same three; a word search has no second page (`t5-pi-webui-list-thispackage-2.txt`). |
| `/eidnara-memory-mark list tests` | 1 of 12, the rule I was after: found once I remembered a word of it. |

So in Pi the rules of one package are listed only by reading all four pages (4 typed lines for 12 memories, 3 a page) and judging each row by its text; "in this package" rows of four packages look alike. Dead ends: 3 (the package's name, its path, "this package"). **To list one package alone: no way in Pi under the person's own user file.** (Under a user file of its own for the package that sets `"principal"` to the package's name, the list in that session held the package's one statement and the repository's unnamed one, "2 memories of .../work/orchard, page 1 of 1."; finding `OUTSIDE-use-pi-gives-every-packages-rules-to-every-package` has that road and its cost.) To correct one: 1 typed sentence once its words are known ("In this package the tests now live in a folder named tests next to src." replaced the old line in the block of the next session, seq 101); the correction is again a "this package" line that every package is given.

**OpenCode, session in `packages/web-ui`:**

| typed | answer |
|---|---|
| `/eidnara-memory-mark list` | "3 memories of /data/tsw/tmp/h214.paKp8r/h/work/orchard/packages/web-ui, page 1 of 1." (`t5-oc-webui-list.txt`). Beside it the sidebar: "Memories 12 / Count of …14.paKp8r/h/work/orchard / Block of …/orchard/packages/web-ui". |
| `/eidnara-memory-mark list web-ui` | "No memory of .../packages/web-ui has "web-ui"." The rule "In the web-ui package every stylesheet is a CSS module next to its component.", typed in OpenCode at the root, is in the root's list alone (`t5-oc-webui-list-webui.txt`). |
| `/eidnara-memory-mark list docket` | "1 of 3 memories ... with "docket"" (`t5-oc-webui-list-docket.txt`). |

OpenCode's list is narrowed to a directory, since each directory is a memory of its own (finding `OUTSIDE-use-opencode-each-directory-is-an-island`): the three typed in `packages/web-ui`. It leaves out the rule about `web-ui` typed at the root, the rule typed in `packages/web-ui/src/components`, and all five Pi-typed ones. To see "the rules of web-ui" I start OpenCode three times (root, the package, the folder), and the count in the sidebar (12) is the number of none of the three lists I can open there (3). A correction typed in the package replaced the package's line (`t5-oc-webui-list-after.txt`).

**Counts.** Pi: 6 typed lines, 3 dead ends, the package's five rules never on one screen. OpenCode: 3 sessions and 3 typed lines for 5 of the package's OpenCode-typed rules; the Pi-typed five only at the root, among 12.

**Where in the code.** The list of both plugins is `packages/opencode-plugin/src/shared/memory-list.ts`: `MEMORY_LIST_PAGE_ROWS = 3` (line 47) pages the plain list, and a word search is cut at the same three with "The first 3 are listed; add a word to narrow them." (line 382); a stored statement carries no directory of origin, so there is nothing to narrow by.

**What I would change.** Keep the directory of the session (relative to the checkout's root) with each captured statement and print it in the row; let `list` take a path (`/eidnara-memory-mark list packages/web-ui`) and match that field; give a word search its pages as the plain list has them ("page 1 of 2", `list WORDS 2`), since "add a word" needs the words I am looking for. In OpenCode's sidebar, put the number of the block's own memory beside "Block of".
