OUTSIDE use: the four prototypes of `eidnara projects` on the seat's branch, with the tests before and behind each

## What I need

Nothing. This is an outside seat's note on its prototypes for the lead.

## What I have

Seat h422 (use, ergonomics; statement O5.1). Branch `eid-outside/eid-1/outside-h422-ergonomics`, cut from the default branch at `4a6ff1b9eb`; no pull request belongs to it. Host x86_64, 31 December 2026. Each prototype is one commit (the third has a second commit for its words), the smallest change I found for one of the findings, with the checks I ran. None of them is a ticket's change.

| Commit | Finding it answers | Change | Files and lines |
| --- | --- | --- | --- |
| `fdd80b9f45` | `OUTSIDE-use-projects-names-no-data-root` | The list begins with `Data root: <path>`, the JSON has `data_root`, and the refusal for an absent connection file names the data root and the README's remedy ahead of a start | `packages/cli/src/commands/projects.ts` 19 added, 2 taken out; its test 22 added, 2 taken out |
| `42a41d4ac8` | `OUTSIDE-use-gone-directory-advice-misses-a-nested-checkout` | The advice sentence takes the second half of the README's rule: "where a directory above it holds a `.git`, put an empty `.git` into the new one" | `projects.ts` 1 line; its test 3 lines |
| `d3e2393104`, `ab9b60d2a7` | `OUTSIDE-use-tool-only-host-projects-are-bare-digests`, `OUTSIDE-use-session-delete-takes-the-projects-path` | `eidnara projects --directory <dir>` prints the one line of the project that holds a directory, found by the SHA-256 of its root's path (the root as the plugins resolve it), under the path where the store keeps none; one sentence below a list with a line by digest names the argument | `projects.ts` 84 added, 20 taken out; its test 80 added, 4 taken out; `dispatch.ts` and `packages/cli/README.md` 1 line each |
| `ad1de3c47f` | `OUTSIDE-use-archived-memory-leaves-the-stored-count`, `OUTSIDE-use-archived-project-missing-from-the-list` | `host.projects` carries `retired`, the count of the memories that a retirement ended with no successor and whose text no erase has replaced (absent at zero); a project that has one is in the list; the command prints `archived, text kept: N` between the stored count and what waits | 12 files, 212 added, 38 taken out: the kernel's two statements (`crates/kernel/src/envelope.rs`), the daemon's one line, `StoredProject` in `crates/host-runtime`, the managed client's check and its type, the command, Section 7.24 of the wire document, one README sentence, and the tests of each |

**What each run showed.**

- The seat's end-to-end tests, real Pi 1.10.0 and real OpenCode 1.19.6 over the fixture daemon (`packages/e2e-tests/tests/operators-count-*.test.ts`; none has an entry in `mode-manifest.json`):

| Test | Tip's daemon and command | With the prototypes |
| --- | --- | --- |
| `operators-count-two-harnesses`: a note written in OpenCode, corrected in Pi, the correction sent again and asked again; both harnesses from a subdirectory | 2 pass, 1 run | 2 pass, 3 runs |
| `operators-count-findings`, an archived note reads 0 over a stored text | fails, 3 runs of 3 | passes with `ad1de3c47f`, 3 of 3 |
| `operators-count-findings`, the advice for a gone directory, followed for a nested checkout | fails, 3 of 3 | passes with `42a41d4ac8`, 3 of 3 at that commit and 3 of 3 at the head |
| `operators-count-findings`, a project that the seeding mode wrote to by its directory is named by its path | fails, 3 of 3 (also at `42a41d4ac8`, 3 of 3) | passes with `d3e2393104` by `--directory`, 3 of 3 |
| `operators-count-deleted-session-opencode`, an archived note behind the delete of its session | fails: "This data root holds memory for no project." (1 run, built from `bd58ffac7b`, which has the tip's daemon) | passes with `ad1de3c47f`, 3 of 3 |
| `operators-count-deleted-session-opencode`, the project's path behind the delete of its one session | fails, 3 of 3 | fails, 3 of 3: no prototype keeps the path |

  The runs called "tip" for the first three rows of `operators-count-findings` used the tip's daemon and a command built from the branch at the first prototype; the three assertions do not touch what that prototype prints.

- Unit and crate tests at the head `2a11e70d2c`: `packages/cli` `bun test` 1060 pass, 3 skip, 0 fail before the fourth prototype and `src/commands/projects.test.ts` 10 pass with it; `packages/opencode-plugin` `src/shared/host-client` 0 fail; `cargo test -p kernel --locked` every result ok (63 result lines); `cargo test -p daemon --locked --test projects` 12 pass; `cargo test -p host-runtime --locked --test protocol_vectors` 22 pass; `cargo clippy -p kernel -p daemon -p host-runtime --locked` with no warning; `cargo fmt --check` clean; `tsc --noEmit` clean in `packages/cli`, `packages/opencode-plugin` and `packages/e2e-tests`; `biome check` clean on the changed files; `bun scripts/check-doc-anchors.ts 4a6ff1b9eb` "no citation fails". I did not run the whole `bun run check:repo` or the whole end-to-end suite.
- The data root of the walks under a daemon and a command built from the fourth prototype (`records/prototype-4-archived-counted-apart.txt`): `.../proj/gamma  directory: here  memories stored: 0  archived, text kept: 1  waiting: none`; the project of phase R, which the tip's list left out, as `project:09fa83fc...  (no path is kept for it)  memories stored: 0  archived, text kept: 1  waiting: none`; `beta` stays `memories stored: 5` with no archived part (its archived note was erased in F03, and the earlier versions of a revise and a merge have a successor); behind `erase-record` of the archived note the project of phase R leaves the list.

**The decisions in the fourth prototype, each the lead's to overrule.**

1. Counted apart, not added to `memories`. The daemon's tests of ticket 2212 hold on purpose that a retired memory is not counted in `memories` (the first test's own sentence: it rejects a count "with the retired ones"), and a retired restatement that a correction left beside a rule would make a stored count grow with every correction. So `memories` keeps its meaning and its tests, and the retired rows whose text stands get a name of their own. This is a new member of Section 7.24, so it is a change of the wire's shape, which a ticket would land with the document and every peer as `AGENTS.md` says; the prototype changes the document, the Rust side and the managed client together.
2. Three existing cases of `crates/daemon/tests/projects.rs` held the earlier answer and hold the new one: `busy` has `"retired": 1` beside its 5; the project whose one memory was retired is listed with `"memories": 0, "retired": 1` until an erase of that memory; and a row that both tables hold as ended is counted as retired. I changed them because the change is what they hold; they are the place where the earlier decision is written down.
3. `eidnara-host workspace show` keeps to Section 7.19 (`memories` counts the live rows), so for a project with an archived note it still prints `"memories":0`. The README's sentence on a delete, "an id under which nothing is stored reads zero there", stays loose for that case. A ticket may want `kernel.project.show` to carry the same count.
4. What counts as retired with its text: `object_registry.invalidated_commit_seq` and `decisions.invalidated_commit_seq` both set, `superseded_by` null, and the payload not the operator's rewrite (the expression by which `project_revisions` reads `erased`). An agent's archive is such a row; so is a restatement that a correction retired beside the rule it replaced, which the README's section on an erase says keeps its text until it is erased by its own id.

**Limits.** The kernel's new test and the daemon's cases use the stores' own operations (`retire_decision`, `correct_decision`, `remediate_text`, `erase_decision`); the path from a real agent's `archive` to the count is held by the seat's two end-to-end cases alone. I measured no time of the changed statements: the count reads the same rows as before with one more condition, and the list of projects has one more term in its `EXISTS`; on a data root of 257 projects the tip's command took 0.16 s three times of three, and I did not time the prototype on a large store.
