OUTSIDE use: result table, part 2 of 3: a project that exists, bound by a host with `existing_project`, across the events of its life

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h454 (use, usability; O2.1). Build and setting as in part 1 (`OUTSIDE-use-table-1`): the tip at `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, data root `$S/d`, one run a row, whole lines in `~/research/outside/walk.log`. The project `alpha` is a Git checkout at `$S/p/alpha` with a shared record `mem_e5c2eb…` ("the alpha lighthouse deploy runs on fridays") and one of alice's own, `mem_120e57…`, both written by the seeding statement with `"directory":"$S/p/alpha","existing_project":true`. The baseline Bind is `{"versions":[1,2],"workspace":"alpha","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"],"directory":"$S/p/alpha","existing_project":true}`; Find "lighthouse" names both keys at revision 1. No Pi or OpenCode session wrote these records: I could not install the integrations here (their payload needs 600 MB of inputs from a site this host may not ask), so "a project that exists" is here one that the documented seeding statement filled under a project's root.

| Row | Event | Sent | Answered | Verdict |
| --- | --- | --- | --- | --- |
| P1 | daemon `restart`, then `stop` and `start` | the baseline | both keys, same revisions | for |
| P2 | none | `"workspace":"anything"`, `"directory":"$S/p/alpha/src"` | both keys; `scope` returns `anything` | for; as written |
| P3 | none | the directory as `…/alpha/`, `…/alpha/.`, `…/alpha/src/..`, a link to the checkout, a link and `src`, a link to the folder above and `alpha`, `…/p//alpha` | 7 of 7: both keys | for |
| P3 | none | `$S/links/alpha-link/..` | bound; `complete`, no result | as written ("`link/..` names the directory that holds the link") |
| P3 | none | `p/alpha` (relative); a file; a missing directory | `malformed_request`; `directory_unresolved`; `directory_unresolved` | as written |
| D | none | 28 directory shapes given to the integrations' own resolver (`resolveProjectRootDirectory`, `packages/opencode-plugin/src/features/context/project-identity.ts:565`, run by bun 1.3.14) and to `eidnara-host workspace show --directory` | 24 name the same root; in the other 4 the gateway refuses with `directory_unresolved` (a missing directory, a file, a loop of links, the home directory) where the resolver names a path | for the contract's sentence "which is the project that the product's explicit memory tools use for a session started there"; the 4 are the documented refusals |
| L2, L3 | none | a project whose root's path is 240, 520, 1,030, 2,100 and 4,000 bytes long | 5 of 5 bound; a record seeded at the 4,000-byte root is found | for |
| T0 | none | the baseline as the launch of `gateway --tools` | launch line `"outcome":"bound","mapped":true,…,"version":2`; `memory_find` names both keys with their `provenance` | for |
| A2 | two gateways at once under the README's triple (`ws-1`, `me`, `tools-1`), mapped to `alpha` and to `beta` | — | both bound, each serves its own project | for |
| RE1 | none | a `reach` that maps `team` to `ws-1` and `shop` to the project `beta` | `reached`; one Find names the records of all three under their sources, alice's own among them | for |
| RE2, RE3 | none | a `reach` whose entry maps the Bind's own project by a link and a subdirectory under another id; two entries, two ids, one project by two spellings | `malformed_request` both | for; as written |
| H1, H5 | `HOME` is the directory; `git init` in `HOME` above a plain folder that held a record | mapped Binds | `directory_unresolved`; `workspace show --directory` is refused as well | as written; against in effect for a project whose root is the home directory |
| G3 | `git init` in the folder above a plain folder `$S/w/notes` that held `mem_3da17f…` | the same Bind, same directory | bound; `complete`, no result; Read of the key `missing`; `workspace show --directory $S/w/notes` prints `"memories":0 … "root":"$S/w"`; `archive` "refused: $S/w/notes is inside $S/w" | against: the same three ids and the same directory now name another project; the README's cure stands under "Erasing one memory" alone ("where a directory above it holds a `.git`, one that holds an empty `.git` of its own") |
| V1, V2 | a second worktree; a second clone | the baseline with the new directory | bound; `complete`, no result | as written; against |
| M1a | the checkout renamed | the baseline with the new directory | bound; `complete`, no result; Read of the saved key `missing`; `workspace show` prints `"memories":0` | as written ("A project is the path of a folder"); against |
| M1b | the same | the baseline with the old directory | `directory_unresolved` | as written |
| M2a | a link left at the old path | the old path | bound; `complete`, no result | as written ("a link at the old path does not bring them back") |
| M3a | an empty directory made at the old path | the old path | the record is found and read | as written |
| M4a | another repository made at the old path | workspace `other`, principal `bob`, the old path | the earlier project's shared record is found | as written ("A new project at the path of an earlier one is given the earlier one's statements"); against: the new project has the old one's identity |
| M5a | the checkout moved back | the baseline | the record is found, same key and revision | for |
| M6 | the checkout renamed between the halves of `resumed_task` | the task's second half with the old and with the new directory | `resumed_task: the Bind was refused; see the gateway's log`; with the new one `the record is gone or marked outdated; finding again` and `the Find named no result`, status 1 | against; the example's words name a record that is gone where the project moved |
| W2 to W4 | the documents' way to bring a moved project's memory along: an empty folder at the old path, `archive`, `export`, `restore`, one seeding `put` for each live line under the new directory with the name `alice` typed from memory (the file holds `principal:87e9eb5e…`), `rmdir` | the baseline at the new path | both texts are found under new keys (`mem_54f242…@1`, `mem_2c662f…@1`); the two saved pairs read `missing`; the earlier revision's text is not carried; the old project still stands under its digest | against: 5 steps and one hand-written statement a record, 0 of 2 keys kept |
| E1 | none | `eidnara projects` (the product's command line, run from the checkout's source by bun) | 10 lines, each `project:<digest>  (no path is kept for it)  memories stored: N  waiting: none` | as written ("prints the path where the store keeps one"); for a project that a gateway alone wrote, and for a host's own workspace, no path and no id is kept |

Counts for this part: 10 rows for, 7 against (each follows from a rule that the documents state: a project is the path of its folder, and its root is the nearest folder with a `.git`), 6 as written with no verdict.

What a pass leaves unestablished: the same as part 1; and whether a Pi or OpenCode session started in each of these directories reaches the same memory was not run, only the resolver's root (row D).
