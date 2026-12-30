OUTSIDE use: a prototype, a list that stands twice is taken for one that cannot be read (three rows of the shared table that fail on the tip, and a change of 123 lines that passes them)

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype behind `OUTSIDE-use-key-twice-list-dropped.md`.

## What I have

Seat h348 (use, usability), 30 December, for the source's statement O3.3. Branch `eid-outside/eid-1/outside-h348-usability`, cut from origin/main `3f3e86067`, no pull request.

**Commit `32da91175`, the test alone.** Three rows in the table that the daemon and both plugins already share, `packages/opencode-plugin/src/config/__fixtures__/transient-tools.json`: the block twice with a list each (`{"retention":{"transient_tools":["vault"]},"retention":{"transient_tools":["ledger"]}}`), the block twice with the list in the first, and the list twice in one block, each with a `cause`, which by the table's contract means that every tool's result is transient and that the one line on the list names the cause. On `3f3e86067` all three readers fail them:

- `cargo test -p daemon --lib --locked a_list_that_cannot_be_read_makes_every_result_transient`: `panicked at crates/daemon/src/./transient_tests.rs:755:17: "the block twice, each with a list, so that the last alone would keep the first one's tool": vault`; `test result: FAILED. 0 passed; 1 failed`.
- `bun test src/config/index.test.ts -t "transient-tools fixture"` in `packages/opencode-plugin`: `Expected to end with: "/eidnara.jsonc: /retention stands more than once, so retention.transient_tools cannot be read and every tool's result is transient: …" Received: "[user config] …/eidnara.jsonc: retention stands more than once. Only the last one counts, and nothing of the others does."`; 1 fail.
- the same in `packages/pi-plugin`: 1 fail.

**Commit `7188002f8`, the change.** 4 files, 123 insertions and 9 deletions (74 of them the daemon's pass, most of it a visitor's arms for the values it passes over): `list_twice` in `crates/daemon/src/transient.rs` (a pass of its own over the file's text that counts `retention` at the top and `transient_tools` inside it, since a tier's read tells of its first eight repeated keys alone), three places in `crates/daemon/src/config.rs` (the tier keeps the pointer; `TierConfig::transient_tools` answers the cause `/retention stands more than once` or `/retention/transient_tools stands more than once`; the repeated key's own warning is left out where the line on the list says it), and `listTwice` with its use in `packages/opencode-plugin/src/config/fold-authority.ts` and `transient-tools.ts`. A project's file is as before.

**Checks, all on this host (x86_64), on the branch's head.** `cargo fmt --check` clean; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` clean; `cargo test -p daemon --lib --locked config::`: 232 passed, 0 failed; `… transient`: 31 passed; the whole `cargo test -p daemon --lib --locked` at 96 threads: 4,687 passed and 14 failed, all on deadlines under that load (11 in `blocking_unit_tests`, one each in `fold_authority_handler_tests`, `kernel_routes::chain` and `pi_native_serving_tests`; "kernel operation exceeded its deadline"), and all 14 pass at `--test-threads=8` (77 passed, 0 failed over the four filters that hold them); I did not run the tip at 96 threads for the comparison, and seat h298 recorded 13 such failures on the default branch's own tree. A first form of the change kept the two pointers in `config.rs` and failed `every_consumed_pointer_is_a_classified_config_key`, which is why they stand in `transient.rs`. `bun test src/config` in `packages/opencode-plugin`: 382 pass; `src/config`, `index-transient-unread` and `index-config-refusal` in `packages/pi-plugin`: 143 pass; the two doctors' tests in `packages/cli`: 133 pass (run before the pointers moved; no TypeScript changed since); `bun run typecheck` and `bun run lint` in both plugin packages: exit 0; `scripts/forbid-comment-markers.sh` clean. Not run: the e2e suite, the evaluators, `bun run check:repo` whole.

**As a person meets it.** The branch built and installed by the README's update steps (106 s of build; `payload-manifest.json` `de210d4f…` before, `f498f064…` behind), then the four ways of class E of `OUTSIDE-use-table-1-ways.md` and two controls, in Pi and OpenCode, shell's word / read's word as counts of files:

| Way | Tip | Prototype | What is said under the prototype |
|---|---|---|---|
| `["bash"]` then `{}` | 1 / 1 | 0 / 0 | Pi, at the start and as the status's last line: "Eidnara config warning: …/eidnara.jsonc: /retention stands more than once, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again"; both doctors: the same sentence as the one WARN (`PASS 8 / WARN 1 / FAIL 0`, `PASS 10 / WARN 1 / FAIL 0`) |
| `{}` then `["bash"]` | 0 / 1 | 0 / 0 | the same |
| the list twice in one block | 1 / 1 | 0 / 0 | "… /retention/transient_tools stands more than once, so …" |
| two blocks, `["bash"]` then `["read"]` | 1 / 0 | 0 / 0 | "… /retention stands more than once, so …" |
| control: one name where a list belongs | 0 / 0 | 0 / 0 | as on the tip |
| control: a comma behind the last entry | 0 / 1 | 0 / 1 | nothing, as on the tip |

Each is repaired with one start (0 / 1 behind it). OpenCode's server says nothing under the prototype either; that is the other finding (`OUTSIDE-use-opencode-told-for-five-seconds.md`).

**What it leaves open.** The second row is now stricter than a reader may want (an empty block ahead of the list costs every tool's text until the file is repaired); the rule is the neighbour's ("a misspelled key can be the list that the user wrote"), and the sentence names the key. The documents are not changed: the README's paragraph, the schema's description and section 7.9 of `docs/host-wire-protocol.md` say "cannot read the list" and name no key that stands twice, and the wire document is part of the build's wire word, so a sentence there belongs to the ticket and its rebuild of both sides. Other keys that stand twice keep their rule.

**Limits.** One run a cell with a scripted model; no fold. Records: `~/research/outside/h348/run/p-xw08*.row`, `o-xw08*.row`, `p-xw11.row`, `p-xe01.row` and the `o-` files, `proto-rust-tip.log` (the failing run), `proto-rust-config.log`, `proto-rust-fix.log`, `proto-rust-all2.log`, `proto-rust-13.log`, `proto-clippy.log`, `prototype-key-twice.diff`.
