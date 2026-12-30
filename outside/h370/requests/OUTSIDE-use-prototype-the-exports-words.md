OUTSIDE use: prototype: an export of an open id that holds nothing says so, and one over the bound says that the archive stands

## What I need

Nothing. This is an outside seat's finding for the lead: a prototype to weigh, on the seat's own branch, with no pull request.

## What I have

Seat h370 (use, usability), host x86_64 by `uname -m`. The branch `eid-outside/eid-1/outside-h370-usability`, cut from the default branch at e39478d2b; its first commit, d5e4c287b, is the prototype. It answers the two findings whose smallest change fits beside what stands: `OUTSIDE-use-export-advice-archives-a-mistyped-id` and `OUTSIDE-use-over-8192-revisions-the-hand-over-stops`.

### What it changes (30 lines added, 10 removed, three files)

- `crates/portable-gateway/src/export.rs`: a new `refused_open` beside `held`. An open workspace of which the daemon's `kernel.project.export` answers no row and counts no record left out is refused with `nothing is stored under this workspace; nothing was written`, in place of `archive the workspace first`. Every other open workspace keeps the advice. The refusal over the bound gets a clause: `the workspace holds more than one export can carry (8192 revisions at most); it stays archived until `workspace restore`; nothing was written`. The daemon, the wire and the file's form are untouched; the statuses are as they were.
- `crates/daemon/tests/workspace_lifecycle/export.rs`: `an_export_of_an_open_workspace_is_refused` now exports the id `never-written` once before its archive and holds the new line; its words say that it rejects "one that tells the operator of a mistyped id to archive it". The two expectations of `an_export_that_fails_leaves_no_file` hold the new clause.
- `README.md`, the section "Handing one workspace's memory to another data root": "Read the workspace first with `eidnara-host workspace show`: an open id under which nothing is stored is refused with `nothing is stored under this workspace`, and an archived one gives a file that holds no memory. One file carries at most 8,192 revisions or 8 MiB of them, and a correction and a retired memory count: a workspace that holds more is refused once it is archived, and stays archived until `workspace restore`."

### What it leaves, on purpose

- An archived id that holds nothing still gives its file of two lines with status 0: the test holds that as a decision (`"records":0 ... "state":"written"`), so a person who mistypes the id at the archive as well is still told `written`. Seat h357's prototype has the archive say that no memory is stored under the id; the two together close the slip. Whether the export of nothing should write no file is the lead's to weigh (the finding's point 1 of "What I would change").
- The bound itself. A paged export is a change of `docs/host-wire-protocol.md` Section 7.23 with its peers, which I left to a ticket.
- The README sentences stand in the section that the open branch of ticket #2304 rewrites: they are sentences to take, not a change to land beside that ticket.

### Typed against the daemons of the default branch's build (`out/replay-prototype.log`)

```
$ host workspace export --workspace alhpo --operator op-h370 --to $S/carry/alhpo.mem
stderr: eidnara-host workspace: nothing is stored under this workspace; nothing was written        exit: 1
$ host workspace export --workspace beta --operator op-h370 --to $S/carry/beta-open.mem          (open, 207 memories)
stderr: eidnara-host workspace: archive the workspace first; nothing was written                  exit: 1
$ host workspace export --workspace alhpa --operator op-h370 --to $S/carry/alhpa-2.mem           (archived in X04, holds nothing)
stdout: {"records":0,"revisions":0, ... ,"state":"written"}       136 bytes                        exit: 0
$ host workspace export --workspace big --operator op-h370 --to $S/carry/big-2.mem               (8,193 memories, archived)
stderr: eidnara-host workspace: the workspace holds more than one export can carry (8192 revisions at most); it stays archived until `workspace restore`; nothing was written        exit: 1
```

The binary is the debug build of the prototype's `eidnara-host` that its tests made (`sha256: be154bae55296e3881b0cc5c7f85665a9659ccc776c7722fa4827091adf916c5`).

### Checks at d5e4c287b, each run once on this host (`out/checks.out`)

- `cargo test --locked -p daemon --test workspace_lifecycle`: 193 passed, 0 failed.
- `cargo test --locked -p portable-gateway`: passed (2 and 1 tests).
- `cargo clippy --locked -p portable-gateway -p daemon --all-targets -- -D warnings`: clean. `cargo fmt --check -p portable-gateway -p daemon`: clean.
- `bun test ./scripts`: 307 pass, 0 fail. `scripts/forbid-comment-markers.sh`: clean.
- The TypeScript test files that read the README, by package: cli 4 pass, e2e-tests 189 pass, opencode-plugin 206 pass, pi-plugin 28 pass, 0 fail.
- Not run: the whole workspace's tests and clippy, `bun run check:repo`, and a release build of the prototype. The release build failed here for a cause of the rig, not of the change: the worktree of ticket #2304's head shares the checkout's build tree by a link, and its older crates stood in `target/release` as fresh; the debug tree, which the tests and clippy use, was never shared.

### Limits

One host, one run of each check. The new line rests on the daemon's answer for an open workspace holding `rows` and `left_out`, as Section 7.23 says it does ("It asks nothing of the memory switch or of the project's state"); an answer without them keeps the old advice.
