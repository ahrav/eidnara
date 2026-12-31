OUTSIDE use: additions (the fifth prototype, the README's paragraph, and four cells behind the result table)

## What I need

Nothing. This is an outside seat's note for the lead, behind `OUTSIDE-use-prototype` and `OUTSIDE-use-result-table-1` to `-3`.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Branch `eid-outside/eid-1/outside-h422-ergonomics`, head `72339df930` at 09:57 UTC on 31 December 2026. Host x86_64.

**The fifth prototype, `72339df930`, for `OUTSIDE-use-256-lines-of-empty-directories`.** Where the stores hold more than 256 projects, `host.projects` chooses those for which a memory or a pending capture source is stored ahead of those with a session root alone, each kind in the digests' order, and the answer stays in that order. `crates/daemon/src/projects.rs` 18 added, 4 taken out (its test 26 added, 9 taken out); Section 7.24 and the README's sentence on the cut name the choice.

- The data root of phase Y (260 directories with a session and nothing stored, one project with a note) under a daemon and a command built from it (`records/prototype-5-the-choice-of-the-256.txt`): 255 lines of `memories stored: 0  waiting: none`, the line `.../wt/keep-2673  directory: here  memories stored: 1  waiting: none`, and "5 more projects are not shown."; the JSON has 256 objects in the digests' order, `"more":5`, 1 object with a memory. At the tip the same data root gave 256 lines with nothing stored and the project among the 5.
- Time of `eidnara projects` on that data root, three runs before the change and three with it (not by turns): 0.15 s, 0.15 s, 0.15 s before and 0.15 s, 0.16 s, 0.15 s with it. The spread of one build against itself is 0.01 s here, so the runs show no difference; the data root is small (261 projects, 1 memory), and I did not time a store with many memories.
- The daemon's test of 257 projects, which held the first 256 by digest, holds the new choice with two projects whose digests stand behind every root's (one with a memory, one with a waiting message); it fails against the daemon's source before the commit (1 run, `records/prototype-5-test-against-the-earlier-choice.txt`) and passes with it. `cargo test -p daemon --locked --test projects`: 12 pass. `cargo clippy -p daemon --locked` and `cargo fmt --check` clean.
- A project behind the cut is still not reachable by `--directory`; that needs a member of the request that names one digest, which I did not build.

**The README's paragraph, `4ff3d1b73e`.** The paragraph on `eidnara projects` names the first line (the data root), says when the store keeps a project's path (with a session of Pi or OpenCode) and names `--directory`. The fourth and fifth prototypes each changed the sentence that they touch.

**The seat's end-to-end tests at the head `72339df930`, one run of the three files together** (`records/e2e-all-three-at-the-head.txt`): 6 pass, 1 fail. The one that fails is the project's path behind the delete of its one OpenCode session, which no prototype answers.

**Four cells behind the table.**

| Cell | What was done | What was printed, word for word | Note |
| --- | --- | --- | --- |
| E30 | `eidnara projects` of a command built from another build than the running daemon (their wire documents differ by the fourth prototype's sentence) | "The list of projects is unavailable: the running daemon is of another build. Close every harness. If you updated Eidnara alone, run `eidnara daemon restart` with the HOME, XDG variables, API keys, AWS and proxy variables that the harness has; it keeps the harness release the daemon was started with. If you updated Pi or OpenCode, or the restart answers `harness_unavailable`, run `eidnara daemon stop` instead. Then open the harness. If this comes back and you use two harnesses, install the same release for both." Status 1; `--json`: `{"kind":"incompatible","detail":"daemon of another build",...}` | a read that changes nothing asks for every harness to be closed; the words are the product's one remedy for two builds, shared with the session's notices (`records/phase-e-other-build.txt`) |
| X01 | a real Pi started with `--no-session`; the agent writes a note | the project's line names its path: `.../proj/eta  directory: here  memories stored: 1  waiting: none`, also behind Pi's end | the store keeps a root for such a session too (`records/phase-x-no-session.txt`) |
| W01 to W13 | a Pi under the name alice types three sentences; a Pi under no name types six | `waiting: 2 (Pi)` behind alice's third, and 2 throughout the second and third session | the README's sentence on what waits under every name is not established by this rig: each Pi of the rig has a home of its own, and only the first session of a daemon had its typed messages wait (`records/phase-w-*.jsonl`) |
| Y01, Y02 | see `OUTSIDE-use-256-lines-of-empty-directories` | | `records/phase-y.txt` |

**One avenue that I leave, as a line.** Region: `crates/daemon/src/projects.rs` and the memory store's `transform_session_roots`. Approach: keep one root a project for as long as the project holds a memory or a waiting message, apart from any session, so that a session's delete and a tool-only host's Bind both leave the project its name. What prompted it: 3 runs of 3 in which `opencode session delete` turned `.../work  directory: here  memories stored: 1` into `project:5c34515b...  (no path is kept for it)  memories stored: 1`, and 2 of 2 tool-only projects that read as a digest.
