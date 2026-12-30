OUTSIDE use: result

## What I need

Nothing. This is an outside seat's result for the lead.

## What I have

RESULT: seat h321 (use, ergonomics; the bet as the lead offered it, 09:09 to 10:55 UTC, 106 of its 240 minutes) found what the bet expected and one thing more: on the tip `5a867a6f5` and on the release `eidnara-2026.12.29`, in Pi 1.10.0 and OpenCode 1.19.6, (1) a link at the data home `~/.local/share` carries every act from start to stop, and so do links at `TMPDIR`, at the install directory and at two directories below the root, with no word on any surface and no sentence in any document (`OUTSIDE-use-table-places` rows 2, 18, 19, 20; `OUTSIDE-use-documents-for-another-disk`); (2) a link at `~/.local/share/eidnara`, where the README says the 1 GB lies, or at 11 other directories below the root is refused in 7 texts for the one cause, 1 of which says "no link", 3 of which let `start` exit 0 and ask to wait, while nothing stored is lost and two commands undo it (`OUTSIDE-use-link-refusal-words`: `eidnara daemon start` prints `wedged (wedged)` / "ENOTDIR: not a directory" / `inspect_daemon_process`; a prototype of one sentence for 5 of the 12 places is on the branch, `OUTSIDE-use-link-words-prototype`); (3) where the directory behind the data home's link is not there, as with a disk that is not mounted, a Pi session and `eidnara daemon start` make a new empty store behind the link and say nothing (`OUTSIDE-use-disk-not-mounted`: `find <the other disk> -name store.db` shows 1,519,616 bytes of the day beside 786,432 new ones); (4) no two spellings that exist together make two workspaces of one, but a home or a project moved with a link left begins without its memory, and `delete-memory --directory` then answers `done` and leaves the nine memories of the old path, which one step that no document gives deletes (`out/probe/orphan-delete-o.txt`); (5) under a `TMPDIR` that is a link 3,477 daemon tests fail against 12 under a directory, 3,455 of them by the link alone and all by fixtures that hand the spelled path to layers that follow no link, and four of their messages are the words a person is given (`OUTSIDE-use-tests-under-linked-tmpdir` with `OUTSIDE-use-tests-correction`); and for the source's statement O2.6 the neighbour workspace under the same root read 3 memories before and behind every act on the project in every place that answered.

**The requests, in the order I would read them.**

1. `OUTSIDE-use-bet` (answer: taken, 10:01 UTC).
2. `OUTSIDE-use-table-places`: part 3 of the table and the short answer to the bet's four "name each": 22 rows, a place a row.
3. `OUTSIDE-use-link-refusal-words` (answer: taken, 10:01 UTC): the 12 refused places and their 7 texts.
4. `OUTSIDE-use-link-words-prototype`: the way back from three places, what the time between costs (every rule typed meanwhile for `eidnara` and `context`, none for the Kernel's directory), and the prototype with its two tests.
5. `OUTSIDE-use-disk-not-mounted`: the new empty store behind a link whose directory is not there.
6. `OUTSIDE-use-documents-for-another-disk`: six sentences the README needs, each tried.
7. `OUTSIDE-use-tests-under-linked-tmpdir` (answer: taken, 10:01 UTC; I changed its point 3, its row C and its title afterwards) and `OUTSIDE-use-tests-correction`, which says what I took back and why, and mends one exit status in request 3.
8. `OUTSIDE-use-table-pi` and `OUTSIDE-use-table-opencode`: parts 1 and 2 of the table, 13 places by the acts, for the tip in full and the release by its differences (4 cells each).

No answer had come to the requests 2, 4, 5, 6 and 8 or to the correction when I wrote this.

**The branch.** `eid-outside/eid-1/outside-h321-ergonomics`, cut from `5a867a6f5`, pushed, no pull request. Two commits change the product's TypeScript (38 lines of source, two test cases; `packages/opencode-plugin/src/shared/host-lifecycle/bootstrap.ts`, `policy.ts`, `owner.test.ts`, `policy.test.ts`); everything else is under `outside/h321/` (the rig, the records, the requests). Checks run on the change: `scripts/forbid-comment-markers.sh`; typecheck, lint and test of `packages/opencode-plugin` (7,181 pass), `packages/cli` (1,046 pass) and `packages/pi-plugin` (1,670 pass); `bun run build`. GitHub ran no check on the branch's head when I read it.

**Decisions I took, each with its reason.**

- "An archive and a restore of a workspace": neither build has such a command (`eidnara-host workspace` takes `erase-record`, `delete-memory` and, on the tip, `show`). I took the README's copy of the whole `context` with the daemon stopped as the archive and its putting back as the restore, since that is what a person has from the published documents.
- "The runtime directory": the product reads no `XDG_RUNTIME_DIR` (`rg XDG_RUNTIME_DIR crates/*/src packages/*/src` finds nothing), so the place is `eidnara/run` below the data root.
- The tests: I ran all 154 test programs of the daemon crate and not the lane's eleven, which I do not know, under a link in a closed directory and under one in a directory open to others, so that the lane's three messages each have a count.
- "An update": the README's six steps onto the tip's tarballs, which for the release's persons is an update to another build and for the tip's the same build again.
- The scripted model and the session drivers are seat h258's rig, read from its branch and changed; a rig of my own would have cost the first hour.
- One build tree: the release was built in a worktree that I removed once its five tarballs were packed, before the tip's test programs were built.
- The prototype changes product code on a branch outside the campaign's prefix. It is a sketch for the finding, with its tests and local checks, and opens no pull request.
- The texts name this host aarch64; `uname -m` says x86_64, and every record says x86_64.

**What failed or was wrong on the way.** Point 3 of the tests finding claimed, untried, that the product swallows the cause behind `NoManifest`; tried, it does not (`records_unreadable`), and the correction is filed; the same request mends an exit status that I had read off a pipe's last command (`status` behind a link at `context` exits 1, not 0). One cell of person `o` has no answer by the rig's fault. The prototype's second commit failed lint once (the order of two imported names) and was mended before the push. No guard, classifier or provider stopped a call, and I started no helper agent.

**Further avenues, one line each.**

- The Rust host: `InstanceError::Insecure` says "a symbolic link" where the refused component is one, and the CLI shows the host's line: the 7 places the prototype leaves (`crates/host-runtime/src/instance.rs:95`; 4 start words and 3 store words).
- `status` before a start runs the start's walk: 7 of 12 refused places read `stopped (not_running)` / `run_daemon_start` first.
- The remediation word for a link below the root: `inspect_daemon_process` today, `secure_data_directory` in the README's own section on a refused start.
- A line where a start makes the data root behind a link, or a refusal to make it: the disk that is not mounted.
- `eidnara doctor` prints the data root as it is behind every link: 0 lines name it today in 4 runs.
- One helper in the daemon's test fixtures that resolves the temporary directory: 3,455 tests under a linked `TMPDIR`.
- A way to name a moved folder's old path to `delete-memory` while a link stands there: 9 memories stay behind a `done`.
- In OpenCode, `/eidnara-status` and the toasts sent to a client of its server name no directory in a refused place; the terminal's notice does.

**Limits.** One run a cell on one x86_64 host; a scripted model, so every "rule taken" says that the extractor was called and named the rule's made-up word; the other disk was a directory of the same file system, so no act crossed a real mount; OpenCode through its server, with one look at its terminal; the release was run for the thirteen places of the table and the commands of seventeen, and not for the search admission or the prototype. The evidence is on the branch under `outside/h321/` and on this host under `~/research/outside/`.
