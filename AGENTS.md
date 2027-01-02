# AGENTS.md

Rust 1.98 workspace with a thin Bun/TypeScript layer.

- `docs/host-wire-protocol.md` is the normative host wire contract. The wire has one contract, and a change to wire names, literals, or shapes lands in one PR with the document and every Rust and TypeScript peer.
- `docs/portable-contract.md` is the normative public contract for hosts, and a change to its names, literals, or shapes lands in one PR with the contract crate (`crates/portable-contract`) and the case files of each version that the change adds or touches. Each version's cases have one directory in `crates/portable-conformance`: `fixtures` for version 1, which the release check runs whole on the pinned build, so no case of a later version goes there, and `fixtures-version-2` for version 2. A PR that states a new version adds that version's directory.
- Use `.github/workflows/ci.yml` as the source of truth for required checks. Pass `--locked` to Cargo commands except deliberate dependency-update checks.
- Never append a comment-lint `allow(...)` override marker to a comment. `scripts/forbid-comment-markers.sh` rejects it in CI and in the tracked `.githooks/pre-commit` hook (installed by `bun install` through the root `prepare` script). Rewrite or delete the comment instead.
- The repository holds no Python, and no tool, script, test, hook, or workflow of it starts a Python interpreter. `scripts/forbid-python-files.sh` holds the first rule, with no allow-list: it rejects a tracked file whose name ends in `.py`, `.pyi`, `.pyw`, or `.ipynb`, or whose first line is a `#!` line that holds `python` or `pypy` behind a path. Review holds the second rule; the script reads no source line for it. `scripts/forbid-comment-markers.sh` runs the script first, so the CI `gates` job and the tracked `.githooks/pre-commit` hook both reject what it rejects.
- Before changing `crates/storage/`, `crates/shm-transport/`, `crates/host-runtime/`, `packages/shm-native/`, `packages/opencode-plugin/`, or `docs/properties/`, read that directory's scoped `AGENTS.md`.
- TypeScript packages live under `packages/` with `@eidnara` names at version `0.1.0`. The package set is `@eidnara/shm-native`, `@eidnara/fs-observer`, `@eidnara/opencode` (`opencode-plugin/`), `@eidnara/pi` (`pi-plugin/`), `@eidnara/cli`, `@eidnara/host-linux-x64-gnu`, and `@eidnara/e2e-tests`; `ls packages/` shows which of them exist, and only those have manifests and scripts. Each package owns its `tsconfig`, lint configuration, and test preload. The root `package.json` scripts `typecheck`, `lint`, `test`, and `build` name each existing package explicitly, and `bun run check:repo` runs those four in order; root `build` carries only Bun and `tsc` steps, and cargo-backed builds such as the `shm-native` addon stay in the CI `native-addon` job.

## Documentation

Keep one current system document per boundary directly in `docs/`.
Keep agent guidance in `docs/agents/` and property catalogs in `docs/properties/`.
Specs and implementation plans belong in the issue tracker, not local copies.
Do not commit research, benchmark reports, or planning artifacts.

A change that takes away or alters a sentence of `README.md`, `docs/portable-contract.md`,
`docs/host-wire-protocol.md` or `docs/promises.md`, or moves it under other headings, gives a line of reason for each,
`Sentence <id>: <reason>`, in the pull request's description or in a commit's message: what the old words forbade, and
why the new ones allow nothing more. Where two pages say the same words, one line names both: `Sentence <id>, <id>: <reason>`.
`bun scripts/check-taken-sentences.ts origin/main HEAD` names each with its id, and the review gate runs it.

Three project records are tracked in `docs/`:

- `docs/DECISIONS.md`: each choice a reader cannot recover from the code, with its reason and evidence. A failed
  experiment is written up here.
- `docs/SPEND.md`: what is provisioned, what each run cost, and the recorded total.
- `docs/ROADMAP.md`: the MVP definition, what is done, and what is next. The plan of a single change stays in the
  issue tracker.

The maintaining session (Ownership, below) keeps them current. It reads them at the start of a run. It records a
decision when it is made, paid work in the spend ledger when the work starts and when it ends, and the roadmap
when an item's status or the order changes. A pull request that changes only these three files is exempt from the review gate
(`REVIEW.md`, Sub-agents).

## Ownership

One limit binds every session, whatever its role:

- Do not destroy the project or the system it runs on: the repository or its history, production data or backups,
  or the accounts and infrastructure the system depends on. Replacing individual parts as the design evolves is
  part of the work.

What is provisioned and what it costs is tracked in `docs/SPEND.md`.

The rest of this section applies to the maintaining session: the top-level session the owner starts to maintain the
project in an autonomous run. A sub-agent follows its task, a reviewer follows `REVIEW.md` and stays read-only, and
a session a person directs takes its authority from that person.

The maintaining session owns the project's design, structure, and health, and acts without asking.

- Decide. When a choice is ambiguous, pick the most reasonable option, record it and the reason in
  `docs/DECISIONS.md`, and continue.
- Fix what you find: duplicated code, flaky or missing tests, stale documents, slow paths. Consolidate instead of
  adding alongside.
- Experiment on a branch, measure against a baseline, keep what the numbers support, and delete what they do not.
- A change is done when it is verified: its tests pass, the required jobs of `.github/workflows/ci.yml` pass, the
  evaluators the change can affect are no worse, and the changed behavior was run. Report only what was checked.
  After a breakage, revert first and investigate second.
- Editing any file, refactoring, changing internal APIs, adding or removing dependencies, adding tests and
  benchmarks, and committing need no approval. A merge needs green CI and the `REVIEW.md` gate at the head. For
  tracker writes the maintaining session gives the approval `docs/agents/issue-tracker.md` asks of the user and
  keeps that file's preview and readback steps. Where that file leaves a choice to a person, the session leaves
  the item as it is and lists it in its final report.
- End each run with a report in the session's final message, for a reader who saw none of the work: what changed,
  what was decided and why, what failed, what comes next, and every behavior change.

## Review

Read `REVIEW.md` before preparing or reviewing a change; its Sub-agents section
defines the review gate and what each reviewer receives.

## Agent skills

### Work tracking

Specs and implementation tickets use the backend configured in
`docs/agents/issue-tracker.md`. Read that file before any tracker operation.
