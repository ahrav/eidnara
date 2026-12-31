OUTSIDE use: a prototype for the block's no, with its tests and its run

## What I need

Nothing. This is an outside seat's finding for the lead: the prototype behind `OUTSIDE-use-block-no-misread-as-yes`.

## What I have

Seat h434 (use, usability; O5.2). Branch `eid-outside/eid-1/outside-h434-usability`, commit `79371c611b` on `9946d526c0a1` ("Prototype: the block's no in a form that nobody can read counts as a no"); the same change as a patch in `~/research/outside/h434/prototype-block-no.patch`. No pull request is opened.

**The change.** Four files, 27 lines added and 7 removed outside tests, 141 lines of tests.

- `crates/daemon/src/config.rs`: `MemoryAutoInjectEnabled` joins `SWITCHES_OFF_IN_ANY_FORM`; its arm of `apply_key` reads through `switch_at` in the place of `as_bool`; `wrong_form_warnings` passes over a user-only key of a project's file, which may not set it. The warning is the one that the four switches have: `/memory/auto_inject/enabled in the user tier is not a literal boolean; it counts as false (config file ...)`.
- `packages/opencode-plugin/src/config/project-security.ts`: `keepMemorySwitchOptOuts` settles `auto_inject.enabled` from the user's tier alone, so the value that the schema's recovery pruned to the default stays a no, with the sentence that capture has (`memory.auto_inject.enabled is no boolean, so the user config counts as setting it to false.`). The Pi plugin loads through the same function. A file that gives no object is left to `memory.enabled`, as before: with it counted here too, 7 of the Pi loader's 128 configuration tests failed, so the prototype leaves that case as it stands.
- Not changed: the notice at Pi's start (the finding's third wish), the README, the schema's text, and the daemon's loop over a rejected tier, which keeps a refused file's no to the four switches and, as before, not to the block where an earlier admitted version stands in (the plugins' own reading covers that case in Pi and OpenCode).

**Tests, each shown failing on `9946d526c0a1` and passing on the commit.**

- `the_blocks_switch_in_a_wrong_form_is_a_no_in_the_users_file_alone` (daemon): two shapes, six values, both tiers. With the arm put back to `as_bool` it fails at its first row: `left: (true, [...]) right: (false, [...])` for `{ "memory": { "auto_inject": { "enabled": "false" } } }, user tier: true`.
- `takes the block's switch of a wrong form as the user's no, and hears no project's tier on it` (`project-security.test.ts`): 68 pass, 1 fail without the change.
- `the block's switch in a wrong form is the user's no in both loaders, and a project's is not heard` (`packages/pi-plugin/src/config/index.test.ts`, over OpenCode's loader and Pi's): 0 pass, 1 fail without the change.

**The run on the prototype's build** (the tarballs built from the commit's tree and installed in the place of the tip's, as the README's update steps say; 14 cells, `-proto` behind the cell's name):

| cell | what was written | block bytes in the 2nd / 4th session, Pi | OpenCode | extraction requests Pi / OpenCode | summaries |
|---|---|---|---|---|---|
| `t-inj-str-proto` | `"auto_inject": { "enabled": "false" }` | 0 / 0 | 0 / 0 | 25 / 29 | 4 / 3 |
| `t-inj-num-proto` | `"auto_inject": { "enabled": 0 }` | 0 / 0 | 0 / 0 | 25 / 29 | 4 / 3 |
| `o-inj-proto` | `"auto_inject": false` | 0 / 0 | 0 / 0 | 25 / 29 | 4 / 3 |
| `ok-inj-proto` | the no written right | 0 / 0 | 0 / 0 | 25 / 29 | 4 / 3 |
| `none-proto` | no line | 586 / 693 | 586 / 693 | 25 / 29 | 4 / 3 |
| `f-proj-inj-proto` | the right no in the project's file | 586 / 693 | 586 / 693 | 25 / 29 | 4 / 3 |
| `t-cap-str-proto` | `"auto_capture": "false"` | 0 / 0 | 0 / 0 | 0 / 0 | 4 / 3 |

On the tip's build the first three rows read 586 / 693. With the slip the surfaces now say: the doctor `WARN [merged config] .../eidnara.jsonc: memory.auto_inject.enabled is no boolean, so the user config counts as setting it to false.` (PASS 7 / WARN 2 / FAIL 0; its second line, `"memory": invalid nested field(s) "auto_inject.enabled", using defaults for those.`, still parts from the first, as it does for capture today); the daemon's log `config warning: /memory/auto_inject/enabled in the user tier is not a literal boolean; it counts as false (config file ...)`; and the legend of `/eidnara-memory-mark list` `"block": it can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.` A project's no is heard no more than before.

**Checks on the commit's tree**, run in the build tree on this host: `cargo fmt --all --check` clean; `cargo clippy -p daemon --all-targets --all-features --locked -- -D warnings` clean; `cargo test --locked -p daemon --lib config::` 243 passed, 0 failed, the record of the memory switches (`memory-switch-daemon.json`) unchanged; `bun run check:repo` exit 0 (tests of every package, 0 failed: 30, 47, 7,802 with 2 skipped, 1,829, 1,073 with 3 skipped, 1,289 with 18 skipped, 307); `scripts/forbid-comment-markers.sh` and `scripts/forbid-tool-literals.sh` exit 0; the daemon's whole library suite with the workflow's runner, `cargo nextest run --profile ci -p daemon --all-features --locked --lib`, 5,119 run, 5,119 passed, 18 skipped; and, on the pushed head in a fresh clone, `bun run --cwd packages/opencode-plugin smoke` exit 0, which `packages/opencode-plugin/AGENTS.md` asks behind a change of the bundle (I read that guide behind the push and ran it then).

**What the prototype decides and what it leaves to the lead.** It takes the project's own rule for the other switches ("a form that nobody can read can be a no") as holding for the block. The other reading, that the block's default is a measured one (D18, D19) and a slip should not lose it, would keep today's behaviour and put the words in front of the person in place of the no: the notice at a start and a doctor's line that says "the block is still sent". Either closes the finding; the first is 34 lines. `REVIEW.md` asks of a change that takes delivery away how many real cases fall under it, with the rules that arrive with it and without it: in these cells 2 of 2 typed rules reach the next session's block without the change and 0 with it, which is what the person wrote; how many real files hold such a value this seat cannot count, and a ticket that takes the prototype owes that count and the review gate, which this branch, with no pull request, has not run.

**Limits.** A scripted model; one run a cell; Pi in its RPC mode and OpenCode through `opencode serve`. The Rust workspace's other crates and the checks of GitHub were not run here beyond what is named.
