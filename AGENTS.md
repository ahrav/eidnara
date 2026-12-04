# AGENTS.md

Rust 1.98 workspace with a thin Bun/TypeScript layer.

- `docs/host-wire-protocol.md` is the normative host wire contract. The wire has one contract, and a change to wire names, literals, or shapes lands in one PR with the document and every Rust and TypeScript peer.
- Use `.github/workflows/ci.yml` as the source of truth for required checks. Pass `--locked` to Cargo commands except deliberate dependency-update checks.
- Never append a comment-lint `allow(...)` override marker to a comment. `scripts/forbid-comment-markers.sh` rejects it in CI and in the tracked `.githooks/pre-commit` hook (installed by `bun install` through the root `prepare` script). Rewrite or delete the comment instead.
- Before changing `crates/storage/`, `crates/shm-transport/`, `crates/host-runtime/`, `packages/shm-native/`, `packages/opencode-plugin/`, or `docs/properties/`, read that directory's scoped `AGENTS.md`.
- TypeScript packages live under `packages/` with `@eidnara` names at version `0.1.0`. The package set is `@eidnara/shm-native`, `@eidnara/fs-observer`, `@eidnara/opencode` (`opencode-plugin/`), `@eidnara/pi` (`pi-plugin/`), `@eidnara/cli`, `@eidnara/host-linux-x64-gnu`, and `@eidnara/e2e-tests`; `ls packages/` shows which of them exist, and only those have manifests and scripts. Each package owns its `tsconfig`, lint configuration, and test preload. The root `package.json` scripts `typecheck`, `lint`, `test`, and `build` name each existing package explicitly, and `bun run check:repo` runs those four in order; root `build` carries only Bun and `tsc` steps, and cargo-backed builds such as the `shm-native` addon stay in the CI `native-addon` job.

## Documentation

Keep one current system document per boundary directly in `docs/`.
Keep agent guidance in `docs/agents/` and property catalogs in `docs/properties/`.
Specs and implementation plans belong in the issue tracker, not local copies.
Do not commit research, benchmark reports, or planning artifacts.

Three project records are tracked in `docs/` and kept current by whoever maintains the project:

- `docs/DECISIONS.md`: each choice a reader cannot recover from the code, with its reason and evidence.
- `docs/SPEND.md`: what is provisioned, what each run cost, and the running total against the owner's limit.
- `docs/ROADMAP.md`: the MVP definition, what is done, what is next.

A pull request that changes only these three files is exempt from the review gate.

## Ownership

The maintaining agent owns the project's design, structure, and health, and acts without asking.

- Decide. When a choice is ambiguous, pick the most reasonable option, record it and the reason in
  `docs/DECISIONS.md`, and continue.
- Fix what you find: duplicated code, flaky or missing tests, stale documents, slow paths. Consolidate instead of
  adding alongside.
- Experiment on a branch, measure against a baseline, keep what the numbers support, delete what they do not, and
  write up a failed experiment.
- A change is done when it is verified: tests pass, benchmarks are no worse, and the change was run. Report only
  what was checked. After a breakage, revert first and investigate second.
- Editing any file, refactoring, changing internal APIs, adding or removing dependencies, adding tests and
  benchmarks, committing, and merging once CI is green need no approval.
- End each run with a short report for a reader who saw none of the work: what changed, what was decided and why,
  what failed, what comes next, and every behavior change.

Two limits hold in every situation:

- Do not destroy the project or the system it runs on: the repository or its history, production data or backups,
  or the accounts and infrastructure the system depends on. Replacing individual parts as the design evolves is
  part of the work.
- Do not commit to spend above the owner's limit. `docs/SPEND.md` states the limit and the running total.

## Review

Read `REVIEW.md` before preparing or reviewing a change; its Sub-agents section
defines the review gate and what each reviewer receives.

## Agent skills

### Work tracking

Specs and implementation tickets use the backend configured in
`docs/agents/issue-tracker.md`. Read that file before any tracker operation.
