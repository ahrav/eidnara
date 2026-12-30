OUTSIDE use: a prototype: `eval:compare --configuration <file>`, and the report says under each arm what was laid over its file

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h333 (use, ergonomics; bet "the defaults on trial", for the source's statement O6.5). Branch `eid-outside/eid-1/outside-h333-ergonomics`, commit `e4f7562ab` on top of the default branch's tip `e35d9790bf180de42d7945097c2d78759d98acc8`; no pull request. Host x86_64 (`uname -m`).

**What it answers.** The finding `OUTSIDE-use-turned-defaults-one-page`: the comparison's page names no setting, three turned defaults leave one page, and the command has no way to turn one. The prototype is the smallest change I found that makes "run it again with this default turned" a documented act whose page says what was turned.

**What it does** (15 files, +178 and -23 lines outside the seat's kit):

- `packages/e2e-tests/scripts/eval-compare.ts`, `src/ab-eval/usage.ts`: a flag `--configuration <file>`. The file holds a JSON object; a list or a bare value is refused ahead of the arms (`<file>: a configuration is a JSON object`).
- `src/ab-eval/arms.ts`: `laidOver` lays the object over the file of each arm with Eidnara and over its daemon's, member by member; a null takes a member out (so "no summarizer named" can be said: `{"history_summarizer":{"model":null,"module_model":null},"context_researcher":{"model":null}}`). The arm `eidnara_off` gets its `memory.enabled: false` last, so no file turns that arm on.
- `src/ab-eval/compare.ts`: the head's `run` of an arm with Eidnara states `configuration`, the object as given and `{}` where nothing was given. It is an open member as `search_admission` is, and `cell_agreement` compares none of `run`, as before.
- `crates/eval-core/src/compare.rs`, `compare_report.rs`: the reader takes the member (any JSON but null), and the report prints it under "What each arm lived", where the head states it. A record of today, which has no such member, gives the page it gave.
- `docs/evaluator.md`, `packages/e2e-tests/README.md`: the member, the flag, and that the inputs' tools have to be those the arm then offers.

**What the page reads now** (seven rows of my table run again through the flag, both harnesses, `<scratch-2>/r/*/report/report.md`):

    - configuration: the arm's own file; laid over it: none
    - configuration: the arm's own file; laid over it: memory (auto_capture false)
    - configuration: the arm's own file; laid over it: compaction (enabled false)
    - configuration: the arm's own file; laid over it: memory (auto_search (enabled false))
    - configuration: the arm's own file; laid over it: context_researcher (model none), history_summarizer (model none, module_model none)

and a record's head: `"run":{"sandbox":"off","configuration":{"compaction":{"enabled":false}},"search_route":"fixture_scan",...`. The 14 runs give the scores, the stored counts and the `lost` stages of the hook's runs; their token figures are lower by what one byte of the scratch directory's name weighs (12 tokens in the fresh work turns, 917 in the aged ones in OpenCode), since that name is one byte shorter here (`OUTSIDE-use-out-name-in-the-token-figures`).

**Checks on the branch's head.** `cargo fmt --all --check`; `cargo clippy --locked -p eval-core --all-targets --all-features -- -D warnings`; `cargo test -p eval-core --locked` (32 test binaries, 0 failed); `cargo build -p daemon --example eval_runner --features eval-runner --locked`; `scripts/forbid-comment-markers.sh`; in `packages/e2e-tests`: `bunx tsc --noEmit -p tsconfig.json`, `bunx biome check src/ab-eval scripts tests` (no error; the 11 warnings stand on the tip too), `bun test src/ab-eval/compare.test.ts scripts/eval-compare.test.ts src/ab-eval/arms.test.ts` (72 pass), and the whole of `bun test src/ab-eval scripts/eval-compare.test.ts scripts/support-matrix.test.ts` (355 pass, 14 skip, 0 fail). The workspace's whole suite, its whole clippy and `bun run check:repo` were not run; the branch opens no pull request, so no check of GitHub's runs on it. `bun test tests/compare-scripted.test.ts`, the whole scripted comparison in OpenCode, whose list of the head's members I changed: 21 pass, 1 skip, 0 fail in 286 s under a `TMPDIR` of 22 bytes (under one of 31 bytes it ends in the command's own refusal, `--out is 52 bytes long, and an arm with Eidnara has room for 47`).

**The tests, and the wrong implementation each rejects.** `arms.test.ts`: the file of both arms under `{memory: {enabled: true, auto_capture: false}, history_summarizer: {model: null}}` (rejects a file laid over the arm's switch, which would turn `eidnara_off` on; a whole object replaced, which would drop `auto_promote`; a null written out). `eval-compare.test.ts`: the driver is handed the file's object, and a list and an absent file are refused in one line. `compare.test.ts` and the fixture `run-invented-stated`: the writer's head equals the reader's stored one with the member in its place. `compare_record.rs`: the member reads and writes back, two records of a cell under two files agree, a null is refused by the member's name. `compare_report.rs`: a turned arm's line, and the line of an arm under its own file (rejects a page that prints nothing for a turned default).

**What it leaves out, each a change of its own.** (1) The wait: an arm whose capture a configuration turns off still stands 480 s (`OUTSIDE-use-eight-minutes-then-a-log`); my runs of such rows set the seat's hook `H333_NO_CAPTURE_WAIT`, which stays in `compare.ts` on the branch and is not meant to land. (2) The refusal for the tools names the tool and not the setting; the inputs' list is written anew by hand (`make-day.ts` with `H333_WITHOUT_TOOLS`). (3) The manifest: `--configuration` is no sixth fixed input, so two runs under two files still have one `fixed`; the seat h290's finding asks for that. (4) What the daemon read is not asked back: the head states what the run laid over the files, not what took effect.

**Decisions that were mine.** The line is printed where the head states the member and not as "not stated" where it does not: that keeps the stored report of the tree and seven tests' line counts as they are, and the driver states the member for every arm with Eidnara. The member is open JSON and not a closed form of the 111 keys: the product's schema owns the keys.
