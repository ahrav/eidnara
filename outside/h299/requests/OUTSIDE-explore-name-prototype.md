OUTSIDE explore: a prototype that says the name: the refusal's cause, the status of a refused session, and the name a process runs under, measured against the tip

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

This is the measured comparison behind the findings `OUTSIDE-explore-refused-for-the-folder`, `OUTSIDE-explore-no-reader-names-the-name` and `OUTSIDE-explore-waits-under-the-old-name`. It opens no pull request.

**Where.** Branch `eid-outside/eid-1/outside-h299-fields`, commit `e429f40a8` ("Prototype of outside seat h299: a name, not a folder, keeps a reopened session out of capture, and the status says so"), cut from `origin/main` at `a611e993f`. 10 files, 121 lines added and 23 taken out: 8 files of the product, one sentence in `docs/host-wire-protocol.md` and one expectation of a test.

**What it changes.**

- `crates/memory-store/src/memory_capture.rs`: `memory_capture_of_other_principal(project, session_id)`, one read: `SELECT EXISTS(SELECT 1 FROM memory_capture_jobs WHERE session_id=?1 AND project<>?2 AND substr(project,1,64)=substr(?2,1,64))`. The first 64 characters of the queue's key are the project's digest; what stands behind a `:` is the principal's term.
- `crates/daemon/src/memory_capture.rs`: the `project_mismatch` answer of `memory.capture` carries `"cause": "principal"` or `"project"`. Section 7.9 of the wire document has the sentence, and `a_session_with_a_retained_source_under_another_name_or_none_is_a_mismatch` expects the member.
- `packages/opencode-plugin/src/shared/memory-capture.ts`, `hooks/context/hook.ts`, `packages/pi-plugin/src/index.ts`: the refusal keeps the cause; the notice, Pi's footer and OpenCode's toast word the name's case apart; the session is noted as refused for its status.
- `packages/opencode-plugin/src/hooks/context/module-transport.ts`, `command-handler.ts`, `packages/pi-plugin/src/commands/eidnara-status.ts`: `/eidnara-status` names the name the process read at its start.

**What a person reads with it** (story s07, the name set later and the session opened again; `outside/h299/out-proto/s07-pi-p.json`, `s07-oc-p.json`):

```
Pi notice     This session's memory was taken under another name than the one you have now, or under none
              ("principal" in your eidnara.jsonc), so its messages are not queued for new memory under this name.
              What was taken from it stays as it is. To save memory under this name, start a new session.
Pi footer     Memory capture: refused, session of another name
OpenCode      Eidnara memory: Another session goes on under another name than its memory was taken under
              ("principal" in your eidnara.jsonc), so its messages are not queued for new memory. To save memory
              under the name you have now, start a new session.
/eidnara-status, both, behind the refused rule:
              **Memory:** Capture is on, but not for this session: its memory was taken under another name than the
              one you have now, or under none, so what you say here is not taken for memory. Start a new session to
              save memory under this name.
              **Name: "alice" ("principal" in your eidnara.jsonc, as this process read it when it started). What you
              state here is kept for this name alone, and statements kept for another name are not shown.**
with no name: **Name: none. What you state here is kept for the project. A "principal" in your eidnara.jsonc is read
              when this process starts.**
```

On OpenCode's own terminal (typed in a tmux pane on the build of the second prototype, `outside/h299/out-tui/tui3/04-rule-under-alice.txt`, beside the tip's `tui2`), the toast of the reopened session reads `This session's memory was taken under another name than the one you have now, or under none ("principal" in your eidnara.jsonc), so its messages are not queued for new memory under this name. What was taken from it stays as it is. To save memory under this name, start a new session.` where the tip's reads `This session's memory belongs to another folder, ...`.

**The measured comparison.** The same four stories (s07 none then `alice`; s09 `alice` then `bob`; s11 `alice`, a drop, then `bob`; s15 `alice` then none), each in Pi and OpenCode, 8 runs a build on this host: the tip in round 3 (00:46 to 00:49 UTC), the prototype at 01:07 to 01:10 UTC.

| What was counted | Tip `a611e993f` | Prototype `e429f40a8` |
|---|---|---|
| reopened sessions whose typed rule was stored | 0 of 8 | 0 of 8 (the README's rule is kept) |
| notices that name the name as the cause | 0 of 8 | 8 of 8 |
| notices that name the folder | 8 of 8 | 0 of 8 |
| Pi's footer: `refused, session of another name` | 0 of 4 (`another folder`: 4) | 4 of 4 |
| `/eidnara-status` behind the refused rule says the session is not captured | 0 of 8 | 8 of 8 |
| `/eidnara-status` ahead of the first message of the reopened session says so | 0 of 8 | 0 of 8 (the plugin learns it from the first refusal) |
| `/eidnara-status` answers that name the name in force | 0 of 52 | 52 of 52 |

With the name line, the three stories of `OUTSIDE-explore-no-reader-names-the-name` show on one screen: in s15 the file has no name and the status of the running harness says `Name: "alice"`; a name with a space behind it shows the space inside the quotes.

**Checked on the commit.** `cargo fmt --all --check`; `cargo clippy --locked -p memory-store -p daemon --all-targets` with no warning; the changed test of the daemon (1 passed); `tsc` and `biome` for both plugins; `bun test` of `memory-capture.test.ts`, `notice-limit.test.ts` and `hook.test.ts` of the OpenCode plugin (652 of 652) and of `index-session-release.test.ts` and `eidnara-commands.test.ts` of the Pi plugin (364 of 364). In a first form the name line stood at the end of Pi's status and two tests of `eidnara-commands.test.ts` that read the status's last lines failed; it stands at the head of Pi's status now, and the eight runs were made again on that build.

**The second prototype**, commit `c29a300b4` on the same branch ("the status of a session with a name says what waits under no name"; 4 files, 43 lines added and 2 taken out), for the finding `OUTSIDE-explore-waits-under-the-old-name`. `crates/daemon/src/memory_capture.rs` and `lib.rs`: `session.status` of a route that names a principal carries `waiting_under_no_name` (`count`, `oldest_at_ms`) for the queue of its project and harness that names none; `docs/host-wire-protocol.md` says so beside `waiting_messages`; `packages/opencode-plugin/src/shared/memory-capture.ts` words it in the memory paragraph of `/eidnara-status` of both harnesses. Measured on stories s01, s02 and s14 in Pi and OpenCode, one run a build (the prototype at 01:24 to 01:26 UTC, records `outside/h299/out-proto-a/`):

| What was counted | Tip `a611e993f` | Prototype `c29a300b4` |
|---|---|---|
| status answers of a session under `alice` that say what waits under no name (2 or 4 messages waited there) | 0 of 6 | 6 of 6 |
| the same sentence under `bob` while messages of `alice` wait (another name's queue must not show) | 0 of 4 | 0 of 4 |
| the same sentence under no name (the old count stands there) | 0 of 4 | 0 of 4 |
| the waiting rule read under `alice` | 0 of 3 | 0 of 3 (it tells; it does not read) |

Checked on it: `cargo fmt`, `cargo clippy` for the two crates with no warning, `tsc` and `biome` for the OpenCode plugin, 790 of 790 tests of four files of the OpenCode plugin and 364 of 364 of two files of the Pi plugin. No test of the daemon was written for the new member.

**Checked on the tree with both prototypes** (02:06 to 02:12 UTC, logs under `outside/h299/out-proto-a/proto-final-*.log`): `cargo test -p daemon --lib principal_capture_tests` 39 passed; `cargo test -p memory-store --lib memory_capture` 82 passed; the whole test script of the OpenCode plugin 7,028 passed, 2 skipped, 0 failed in 237 files; that of the Pi plugin 1,595 passed, 0 failed in 57 files. GitHub ran no check on the branch's head (0 check runs), since it has no pull request.

**What a pass leaves open.**

- A wire member is one contract's change: the document, the Rust peer and both plugins moved here, the TUI's compiled copy did not change, and no other reader of `memory.capture` was looked for. The wording alone, "another folder, or another name", would need none of it and would name no cause either.
- The folder's own case was not run on the prototype: the seat's control (story s20, a Pi session opened from another folder) did not reach a refusal, because Pi kept the session's folder. The code keeps the old words wherever the daemon says no cause or `project`.
- The status knows the refusal only behind the first refused message of the process, and forgets it with the process. The daemon could say it in `session.status` instead; that is a second wire member and was not built.
- "under this name" reads oddly where the name was taken out and the person has none now (s15), and "as this process read it when it started" is not exact for Pi, which reads the name anew for a new session inside a running process (story 16).
- The repository's whole set of checks was not run, and no review panel (it is blocked on this worker).
- The measured install was built from the commit's tree but for a comment, the test's expectation and the document's sentence, which were written behind the runs.
