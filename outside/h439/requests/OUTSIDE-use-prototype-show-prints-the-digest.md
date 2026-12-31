OUTSIDE use: prototype: `workspace show` prints the digest that names its place in `eidnara projects`

## What I need

Nothing. This is an outside seat's prototype for the lead to weigh; it opens no pull request.

## What I have

Seat h439 (use, ergonomics), host x86_64 by `uname -m`, for the source's statement O3.1. One commit on the seat's branch `eid-outside/eid-1/outside-h439-ergonomics`, cut from the default branch at 92e7843059a468ee462ce5c7177fbfa0b19b807f: `3d9e3ff9b4`, "Prototype (outside seat h439): workspace show prints the digest that names its place in eidnara projects". It is the smallest change that the finding `OUTSIDE-use-a-line-of-the-list-joins-no-workspace-line.md` names, and the one that seat h407 asked for before the list existed.

**What it changes (7 files, 68 lines added, 8 removed).**

- `crates/portable-gateway/src/show.rs` (5 lines): the operator's line ends with the member `project`, the 64 digits of `shared_scope` of the root that the read's route was opened on. The gateway holds that root already; the daemon is sent nothing new, `kernel.project.show` and `docs/host-wire-protocol.md` are as they were.
- `crates/daemon/tests/workspace_lifecycle/show.rs`: the new test `show_names_what_it_read_by_the_digest_of_its_root`. It writes one memory under a host's workspace and one under a checkout, and holds the member to the SHA-256 of the root that each was written under, for the workspace's id, for the checkout's root and for a directory below it. With the member taken from the directory as it was given, the test fails (`left: … "0d96266d…"`, `right: … "2de509ce…"`); with the change it passes.
- `crates/daemon/tests/workspace_lifecycle/scene.rs`, `archive.rs`, `isolation.rs`, and `show_in` of `show.rs`: the three places that compare the line whole take the member off first (`less_project`), so each holds what it held.
- `README.md` (3 lines beside line 875) and `docs/portable-contract.md` (1 line in "Deployment"): that `show` prints the digest as `project`, and that it finds the place's line in the list.

**What I ran, on this branch.** `cargo fmt --all -- --check`: exit 0. `cargo clippy -p portable-gateway -p daemon --all-targets --all-features --locked -- -D warnings`: exit 0, 126 s. `cargo nextest run -p portable-gateway -p portable-contract --all-features --locked`: 327 passed. `cargo nextest run -p daemon --all-features --locked --test workspace_lifecycle`: 201 passed, twice (once before the documents' lines, once behind them). Log: `out/checks-prototype-show.log`.

**The join, once, over the fixture daemon with a debug build of the commit (`rig/roads4.ts`, `out/roads4-prototype.log`).** Two host workspaces and one project by its directory were seeded; the list printed three lines of 64 digits and `(no path is kept for it)`.

- `host workspace show --workspace w-plain`: `{"memories":3,"kept_for_one_person":0,"state":"open","project":"7f4249124429a4a582ce56f4b73b45caf5a3e04bdd95ed4b370a1c9fadb03b83"}`; `eidnara projects | grep 7f4249…`: 1 line of 3, `… memories stored: 3  waiting: none`.
- `show --workspace w-other`: `"project":"b21785ac…"`, 1 line of 3, `memories stored: 2`.
- `show --workspace any --directory $W`: `…,"root":"$W","project":"66949d68…"}`, 1 line of 3, `memories stored: 2`.
- `show --workspace w-never`: `{"memories":0,…,"project":"815e508a…"}`, 0 lines of 3.

The digest of `w-plain` is the one that the installed release build listed on the seat's first data root, and the one that the shell line of the finding gives.

**What it leaves.** The way from a line of the list back to an id (the store holds digests alone, so that needs the host's own record of its ids); a place past the 256th line, which `show` now names by its digest and the list still does not print; the archive's state, which the list does not say (`OUTSIDE-use-the-list-reads-an-archived-workspace-as-any-other.md`); and the export's file, which names neither the id nor the digest.

**Not run.** The workspace's whole test run (`cargo nextest run --workspace --all-features`), the release build with the change installed by the README's block, and the TypeScript packages, which this commit does not touch.
