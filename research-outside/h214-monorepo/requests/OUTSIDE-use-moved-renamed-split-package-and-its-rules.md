OUTSIDE use: A package moved, renamed or split out: in OpenCode it arrives with no rules and its old folder is gone, in Pi the rules stay with the repository it left; the documented way back costs 9 to 21 acts a package

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h214 (use, usability), bet "My repository is a monorepo". Build: default branch at `d46840105`, made and packed by the README's Install steps, Pi 1.10.0 and OpenCode 1.19.6, x86_64 Linux; a scripted model behind the seat's proxy; made-up text. One run, each cell once.

**Task 6: move a package to another directory and rename one, and find its rules again.** In `~/work/orchard`: `git mv packages/billing services/billing`, `git mv packages/scheduler packages/cron`, one commit (`~/research/outside/runs/t6-git-mv.txt`). Before it, each package had rules typed inside it in both harnesses, and at the root stood two rules that name a file of `billing`.

What a new session at the new place was given (`runs/t6-moved-and-renamed.txt`):

```
before the move, pi root seq=152 holds: p1 p2 p3 p5 p6 p7 p8 p10 p11 p12 pc4 o1 o2 p13 p14 p15 p16 o16
after, pi services/billing seq=154 holds: p1 p2 p3 p5 p6 p7 p8 p10 p11 p12 pc4 o1 o2 p13 p14 p15 p16 o16
after, opencode services/billing seq=157 holds:
after, pi packages/cron seq=159 holds: p1 p2 p3 p5 p6 p7 p8 p10 p11 p12 pc4 o1 o2 p13 p14 p15 p16 o16
after, opencode packages/cron seq=162 holds:
```

- **OpenCode: 0 of 2 rules of `billing` and 0 of 1 of `scheduler` at the new place.** `/eidnara-memory-mark list` there (`shots/t6-oc-services-billing-list.txt`): ".../work/orchard/services/billing has no memory to list. ... The daemon may read memory as off for this project. Its log names your own configuration file ...". Memory was on (the two sentences typed there next were stored). The answer sends me to my configuration and the daemon's log, and not to the folder the package came from. The sidebar beside it: "Memories 18 / Count of …14.paKp8r/h/work/orchard / Block of …orchard/services/billing".
- **The README's way back** ("Moved and copied checkouts": "open the old folder in a session, find it with `/eidnara-memory-mark list` ... and state it again in the new folder") **starts at a folder that `git mv` took away.** What worked (`runs/t6-oc-find-again.txt`, `shots/t6-oc-oldpath-list.txt`): `mkdir -p packages/billing`; `cd` there and `opencode`; `/eidnara-memory-mark list` ("2 memories of .../work/orchard/packages/billing, page 1 of 1."); `/exit`; `cd services/billing` and `opencode`; the two sentences typed again; `/exit`; `rmdir packages/billing`. 9 typed lines, 2 sessions, 69 s of the driver's time for two rules; the next session there held both. The dead end before it: nothing names the old path as a place that holds memory, so a person who has forgotten where the package lay has no list of places to try (seats h204 and h212 found the same of projects and of a moved store). The two old statements stay stored for `packages/billing`: a new package made at that path is given them ("A new project at the path of an earlier one is given the earlier one's statements").
- **Pi: 18 of 18 at the new place**, since the package never had a memory of its own. What does not follow: the two rules that name a path are given as they were, "The file packages/billing/src/ledger/mod.rs is the only place that defines money types." and "The file packages/billing/Cargo.toml pins every dependency to an exact version.", to a session working in `services/billing` where neither path exists (`runs/t6-pi-services-billing-block-after-the-move.txt`, lines 12 and 19). The line of the named file ("packages/billing/src/ledger/mod.rs (the agent used it in 1 earlier session, last on 2026-12-28; ...)") left the block with the move, as the README says, and `services/billing/src/ledger/mod.rs` did not take its place (`runs/t6-pi-root-block-before-the-move.txt` against the block after). Seats h206 and h210 reported rules that name files which are gone; here a `git mv` inside one repository makes them.

**Task 7: split a package out into a repository of its own and take its rules along.** `cp -r orchard/packages/web-ui ~/work/web-ui`, `git init`, one commit. A first session in the new repository: an empty block in Pi (seq 175), and its list says ".../work/web-ui has no memory to list ... The daemon may read memory as off for this project" (`shots/t7-pi-newrepo-list.txt`).

- **Pi, by the README** (`shots/t7-pi-old-list-1.txt` to `-6.txt`, `runs/t7-pi-newrepo-after-restating.txt`, `runs/t7-pi-orchard-after-retire.txt`): at the old folder, which is the whole of `orchard`, `/eidnara-memory-mark list` and `list 2` to `list 6` (18 memories, three a page). 11 of the 18 rows say "in this package" or "in this folder" and name none; which five belong to `web-ui` the list does not say, I knew it from having typed them. 5 sentences typed again in the new repository; the next session there held the five. Then `orchard` still gave `web-ui`'s five rules to every other package, so 5 times `/eidnara-memory-mark mark_stale ID` and Enter on "Yes"; a session in `orchard/packages/ingest` then held 13. In all 6 + 5 + 5 typed lines and 5 confirmations, 21 acts, 2 min 05 s of the driver's time (22:40:10 to 22:42:15) with every id copied from a screen.
- **OpenCode** (`runs/t7-oc-split.txt`): the first session in the new repository already held the five that Pi had restated there (one path, one project at a repository's root). For OpenCode's own: the old folders are two memories, so two sessions and two lists (`packages/web-ui`: 3, `packages/web-ui/src/components`: 1); then two sessions in the new repository, since a sentence typed at its root is not given in its `src/components` and the other way round:
  ```
  opencode new repository root after restating seq=203 holds: [p2 p7 p8 pc4 o2 o7 oc4 ]
  opencode new repository src/components after restating seq=206 holds: [o8 ]
  pi new repository src/components afterwards seq=208 holds: [p2 p7 p8 pc4 o2 o7 oc4 ]
  ```
  13 typed lines, 4 sessions. The old statements stay under `orchard/packages/web-ui` and `.../src/components`; nothing of the documents retires them once those folders are deleted, and `eidnara-host workspace delete-memory --directory` does not reach them (finding `OUTSIDE-use-delete-memory-of-a-package-deletes-the-repository`).

**Where in the code.** Memory is keyed by a path (README, "A project is a folder, not a repository"; "no command moves them"); the OpenCode plugin keys block and capture by the session's directory; nothing reads `git mv` or keeps a directory of origin on a statement.

**What I would change.** One command that copies or moves the statements of one path to another, with a count and a dry run (`eidnara-host workspace move-memory --from <old dir> --to <new dir>`), which also serves h146's, h169's and h212's moved checkouts; it has to take a path that no longer exists. With the directory of origin kept on each statement (finding `OUTSIDE-use-pi-gives-every-packages-rules-to-every-package`) the same command can take one package's statements out of a repository's memory. And the empty list should say what is true at a new place: "nothing was stated at this path; statements typed at another path are listed there", in place of "The daemon may read memory as off for this project".
