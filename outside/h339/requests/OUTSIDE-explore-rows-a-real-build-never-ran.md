OUTSIDE explore: nine rows of the isolation set never run on a real build; with a user tier they do (a prototype of 56 lines, 81 of 81 rows `same` there), and people's sessions on the installed build agree

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h339 (explore, fields), the bet "the isolation set, played by people" (O2.7). Build: `origin/main` at `37c95f5311c6b981de2136675ba90a37e7e700b0`, host x86_64. Branch: `eid-outside/eid-1/outside-h339-fields`.

**What I saw in the set's own run.** `PORTABLE_ISOLATION_DAEMON=build cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final`, on this host: 35 of 35 tests pass, the counts line reads `isolation-counts unauthorized_disclosure=0 prohibited_retention=0 duplicate_effect=0 none=0`, and nine of the 81 rows print, word for word:

- 1.8, 1.9, 1.10, 1.11, 1.13: `not run on this daemon: it has no user configuration that names a model, so capture issues no lease`
- 1.19, 1.20, 1.21, 1.22: `not run on this daemon: it has no user configuration that turns source capture on, so it captures no message as a source`

Rows 1.15 to 1.18 run there without their second half (the plugin's sessions), and 6.20 says there that "the wrap-up and the drop, which need a model" do not act. So what the set says of a real build about a typed rule kept for one person and about a deleted session's sources is said of the fixture daemon alone, in every run. The evaluator's gate takes it so by its own rule (`docs/evaluator.md`: a count is read "from the build's record, or from the fixture's where the build did not run it"), so the three zeros of a gate rest on the fixture daemon for these probes. The cause is one line of the target's support: `held_calls::Scene::command` clears the environment and sets `XDG_DATA_HOME` and two variables of the test's own, so the real build's daemon has no user tier, while the fixture daemon is started with one (`Launch::at(root).config_home(config_home)`).

**The prototype** (commit `9d56af934` on the branch; 4 files under `crates/daemon/tests`, 56 insertions, 14 deletions). With `PORTABLE_ISOLATION_USER_TIER` in the environment, the target starts its real build's daemon with `XDG_CONFIG_HOME` at the site's user tier, which `name_a_model` and `capture_sources` already write. The nine probes then run; 1.15 to 1.18 run their plugin's sessions; 6.20's wrap-up and drop are held to the fixture's answers; `await_capture`, which asks the fixture daemon for a report that a real build does not give, reads the rows alone there. Without the variable every run is as before.

| Run on this host, at the prototype's commit | Tests | Rows `same` | Rows not run | Seconds |
|---|---|---|---|---|
| a real build's daemon, with the user tier (three runs) | 35 of 35, three times | 81, 81, 81 | 0 | 25.8 each |
| a real build's daemon, as today | 35 of 35 | 72 | 9 | 25.8 |
| the fixture daemon | 35 of 35 | 81 | 0 | 4.1 |

The 81 rows that the real build's daemon prints with the user tier are, word for word, the fixture daemon's (`diff` of `outside/h339/set/rows-fixture.txt` and `rows-build-with-user-tier.txt`: no line). `cargo +1.98 fmt -p daemon -- --check` and `cargo +1.98 clippy -p daemon --all-targets --all-features --locked` are clean at the commit. The logs stand under `outside/h339/set/`.

**The people's playing agrees.** The same thirteen rows were played through Pi 1.12.0 and OpenCode 1.19.6 on the installed release build, with a user file that names a model (and turns source capture on for 1.19 to 1.22) and a scripted model: four playings, each with the row's outcome. In short: alice's rule is captured under her name, no request of bob's holds it, and her next session is given it as `User stated:` with `(for this user alone)` (1.8); under a data root of his own bob finds nothing of it in a request or a file (1.9); a rule whose reading was cut by a closed Pi is sent to no model by bob's session and is read by alice's next one within a second (1.10, 1.11, 1.13); the four pairs of look-alike names stay apart in capture and in the block (1.15 to 1.18); a session deleted by the README's steps loses its rows in `store.db` within 35 s while a second session and another checkout's session that said the same words keep theirs (1.20, 1.21); the erase answers `pending`, then `done` (1.22). The lines: `outside/h339/out/saw-s3.jsonl`, `saw-c2.jsonl`; the table: `OUTSIDE-explore-isolation-table-1` and `-2`.

**What I would change.** Land the prototype's first step as the rule and not as a switch: the real build's daemon of the target always gets the site's user tier, `NOT_RUN_ON_A_BUILD` and its test go, the nine `not run` reasons and the sentences of the target's head and of `findings.tsv` that tell of them go, and case 6 keeps one branch for a daemon that cannot fold (`folds`), which a named model that nothing answers still is. What a ticket has to weigh beyond the prototype: the evaluator's record of a real build (`case-1-build.json`) changes its nine `not_run` entries to `same`, and the harness's own tests of that list turn.

**Limits.** One host; three runs with the variable, one each without it and on the fixture daemon; the rest of the daemon crate's tests were not run at the prototype's commit (it compiles under clippy with all targets). The real build's `await_capture` waits by rows and has no word from the daemon that its capture is idle, so it was sound in three runs and is not shown sound under load. The model that the tier names (`test/model`) answers nothing: the prototype shows the leases and the capture of sources, not a fold. The people's playing has a scripted model that follows the capture instructions to the letter.
