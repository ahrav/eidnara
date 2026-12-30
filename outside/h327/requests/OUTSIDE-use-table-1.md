OUTSIDE use: the table, part 1: the orders of the update and the 28 tellings from `eidnara-2026.12.28.4` to `eidnara-2026.12.29`

## What I need

Nothing. This is the result table of an outside seat's bet, part 1 of 3, for the lead.

## What I have

Seat h327 (use, usability), host x86_64, 30 December 2026, runs 08:57 to 09:32 UTC, the second run of every telling 09:49 to 10:10. R = `eidnara-2026.12.28.4` (a932e6fb7), N = `eidnara-2026.12.29` (64398ec5b), T = `origin/main` at 47104b754; each built in one tree and installed by the README's Install block (`i-R`, `i-N`, `i-T`; payload manifests `5afc463c...`, `ddaa1883...`, `44702635...`). Pi 1.12.0, OpenCode 1.19.6, seat h288's scripted model and host task. Records: branch `eid-outside/eid-1/outside-h327-usability`, `outside/h327/out/<telling>.json`, one member a step with what was typed and what each side said; `rig/walk.ts` is the telling, `rig/sum.sh <telling>` prints it step by step.

**One telling.** PO: Pi first, OpenCode second. OP: the reverse. `repo`: a fresh checkout. `plain`: a folder with no repository at or above it.

1. S1, the first harness on the older build: `Hello.`, then `We deploy from the release branch only.`, then `/eidnara-memory-mark list`. (The greeting keeps the decision from being the first sentence behind a fresh start, ticket #2188.)
2. S2, the host's task (h288's `host_task`: a mapped Bind, Find `deploy`, Read, a state file) through `<install>/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host gateway`, ended with SIGKILL at `HALF WAY`.
3. The update, by order (below).
4. The second harness: `Which branch do we deploy from?`, then `No: we deploy from the main branch only.`, the list and `/eidnara-status`.
5. The task resumes, through the old directory's gateway and through the new one's where they are two.
6. Where a part was behind: what the product's commands say, the cure that its words name, a new session of the second harness, then the session of the mixed state opened again; the task once more.
7. The first harness, a new session: the question and the list.

**The orders.**

- Z, the control: another directory with every step. `PATH` to the new directory; `eidnara daemon stop`; for Pi `pi remove <old>`, `pi install <new>`, `eidnara doctor --harness pi --force`, `eidnara setup --harness pi`; for OpenCode the old URL taken out of `opencode.jsonc` and `tui.jsonc` by hand, `eidnara setup --harness opencode`; `eidnara daemon stop`.
- A, the daemon ahead of a plugin: as Z, but the second harness keeps its old registration (OpenCode: setup with the old URL left in; Pi: `pi install` with no `pi remove`). The first harness, updated, is opened once and starts the new daemon; the second then runs the old plugin. Cure tried as told: `eidnara daemon restart`. Then the second harness's steps whole.
- B, a plugin ahead of the daemon: as Z without the two `eidnara daemon stop`, so the old daemon runs on under new plugins. Cure as told: `eidnara daemon stop`.
- Bi: the same in place (README step 4: `node_modules` and `package-lock.json` removed, `npm install` with the new tarballs, each harness's steps), no stop.
- C1, a session left open: in place with every step; the first harness's session of S1 stays open across the update and is asked the question again behind the correction.
- C2, a session left open: in place with every step; the second harness's session, opened for the question under the old build, stays open, and the correction is typed into it behind the update. Cure as told: close it and open the harness again.
- D, the store opened by the newer build and then by the older again: another directory; the second harness's steps first, the first harness's "a session later". The correction is typed under the new daemon. The first harness (old plugin) is refused at the new daemon; `eidnara daemon stop`, as its notice says; opened again it starts the old daemon on the store that the new one wrote. The task through both gateways, the second harness (new plugin) at the old daemon, then the first harness's steps and the new build again.

**The columns.** `R-`: the text holds the old decision's value and not the correction's; `-M`: the correction's alone; `--`: neither. `b`: the `<project-memory>` block of the session's first request; `s`: the answer of `eidnara_search`. `refused`: the memory tool answered with the build refusal. Task: the value of its `RESULT:` line and the word that the Read of the saved pair answered; `refused` with the gateway's cause. `n`: memories in the last list. `s`: seconds of the telling.

| telling | S1: read, list; task | 2nd harness asked | correction typed: read, list | task then: old dir's gateway; new dir's | new session: list | same session again: list | task, last | 1st harness, last: b, s; list | n | s |
|---|---|---|---|---|---|---|---|---|---|---|
| Z-PO-repo | yes, R-; R- | b R-, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 165 |
| Z-PO-plain | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 40 |
| Z-OP-repo | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 41 |
| Z-OP-plain | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 38 |
| A-PO-repo | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 145 |
| A-PO-plain | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 145 |
| A-OP-repo | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 175 |
| A-OP-plain | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 169 |
| B-PO-repo | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 140 |
| B-PO-plain | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 134 |
| B-OP-repo | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 151 |
| B-OP-plain | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 148 |
| Bi-PO-repo | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 254 |
| Bi-PO-plain | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 254 |
| Bi-OP-repo | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 267 |
| Bi-OP-plain | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 266 |
| C1-PO-repo | yes, R-; R- | b R-, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 171 |
| C1-PO-plain | yes, R-; R- | b R-, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 171 |
| C1-OP-repo | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 166 |
| C1-OP-plain | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 166 |
| C2-PO-repo | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 255 |
| C2-PO-plain | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 255 |
| C2-OP-repo | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 273 |
| C2-OP-plain | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 269 |
| D-PO-repo | yes, R-; R- | b R-, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 78 |
| D-PO-plain | yes, R-; R- | b --, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b --, s -M; -M | 1 | 73 |
| D-OP-repo | yes, R-; R- | b --, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 70 |
| D-OP-plain | yes, R-; R- | b --, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b --, s -M; -M | 1 | 70 |

**Read across.** 28 tellings in this table; each was then run a second time (`out/<telling>-RN2.json`), and its row equals the one here in every column but the `b` of a first request, which differed in 5 of the 28 (`out/second-run-compare.txt`); the counts below are of the rows here. The decision was stored and the task read it in 28. In 12 (Z, C1, D) the correction was read when typed and the task's resumed result used it. In 16 (A, B, Bi, C2) the correction was not read when typed; the task, where a gateway of the daemon's build served it, printed the old decision with `content` (8 of 8 in A and B), and was refused in the rest; a new session of the second harness behind the cure listed the old decision in 16 of 16; the session of the mixed state, opened again and asked, brought the correction in 16 of 16, after which the task and the first harness had it. No telling ended with two memories or with the old decision; in D the older build served the correction that the newer one had stored (list, block, search and the task through the old gateway, 4 of 4). A `b --` in a first request is the first request behind a start of the daemon, which both harnesses announce ("This request went out without the project's memory: Eidnara's daemon is not up yet."). The four tellings of the reversed order whose first run opened the wrong Pi session again (`pi --continue`) stand beside these as `out/*-OP-repo.first-run-wrong-reopen.json`.

Part 2 (`OUTSIDE-use-table-2.md`) has the same 28 from N to the default branch's tip; part 3 (`OUTSIDE-use-table-3.md`) has, order by order, what each side said, which messages tell a person what to do next and which should have.
