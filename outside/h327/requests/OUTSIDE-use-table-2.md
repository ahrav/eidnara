OUTSIDE use: the table, part 2: the same 28 tellings from `eidnara-2026.12.29` to the default branch's tip

## What I need

Nothing. This is the result table of an outside seat's bet, part 2 of 3, for the lead.

## What I have

Seat h327 (use, usability), host x86_64, 30 December 2026, runs 09:06 to 09:30 UTC. The older build here is N = `eidnara-2026.12.29` (64398ec5b), the newer T = `origin/main` at 47104b754, the build that the next release would be cut from; the two refuse each other as R and N do (their wire documents differ). The orders, the steps of a telling and the columns are those of part 1 (`OUTSIDE-use-table-1.md`). Records: `outside/h327/out/<telling>-NT.json` on `eid-outside/eid-1/outside-h327-usability`; run with `OLD=N NEW=T rig/lane2.sh <lane> <port> "<order> <PO|OP> <repo|plain>"`.

Why this second pair: N is the first release whose plugins carry the sentence for a session that an update left behind (`SESSION_OUTDATED`), which R's plugins do not have, so C1 and C2 read differently here; and a finding that stands from N to T stands for the person who updates to the next release.

| telling | S1: read, list; task | 2nd harness asked | correction typed: read, list | task then: old dir's gateway; new dir's | new session: list | same session again: list | task, last | 1st harness, last: b, s; list | n | s |
|---|---|---|---|---|---|---|---|---|---|---|
| Z-PO-repo-NT | yes, R-; R- | b R-, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 42 |
| Z-PO-plain-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 37 |
| Z-OP-repo-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 38 |
| Z-OP-plain-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 39 |
| A-PO-repo-NT | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 153 |
| A-PO-plain-NT | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 145 |
| A-OP-repo-NT | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 171 |
| A-OP-plain-NT | yes, R-; R- | refused | no, -- | refused another_build; R- content | R- | -M | -M changed | b -M, s -M; -M | 1 | 169 |
| B-PO-repo-NT | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 140 |
| B-PO-plain-NT | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 134 |
| B-OP-repo-NT | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 149 |
| B-OP-plain-NT | yes, R-; R- | refused | no, -- | R- content; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 148 |
| Bi-PO-repo-NT | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 256 |
| Bi-PO-plain-NT | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 254 |
| Bi-OP-repo-NT | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 267 |
| Bi-OP-plain-NT | yes, R-; R- | refused | no, -- | .; refused another_build | R- | -M | -M changed | b -M, s -M; -M | 1 | 266 |
| C1-PO-repo-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 173 |
| C1-PO-plain-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 171 |
| C1-OP-repo-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 167 |
| C1-OP-plain-NT | yes, R-; R- | b --, s R- | yes, -M | .; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 165 |
| C2-PO-repo-NT | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 255 |
| C2-PO-plain-NT | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 255 |
| C2-OP-repo-NT | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 272 |
| C2-OP-plain-NT | yes, R-; R- | b R-, s R- | no, -- | .; refused discovery_failed | R- | -M | -M changed | b -M, s -M; -M | 1 | 271 |
| D-PO-repo-NT | yes, R-; R- | b R-, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 79 |
| D-PO-plain-NT | yes, R-; R- | b R-, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 72 |
| D-OP-repo-NT | yes, R-; R- | b --, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b --, s -M; -M | 1 | 71 |
| D-OP-plain-NT | yes, R-; R- | b --, s R- | yes, -M | -M changed; -M changed | . | . | -M changed | b -M, s -M; -M | 1 | 70 |

**Read across.** Each telling was run a second time here as well (`out/<telling>-NT2.json`): every row equals its first run in every column but the `b` of a first request (5 of 28 differed there). Cell for cell the values equal part 1's: 12 tellings (Z, C1, D) in which the correction was read when typed and the resumed task used it; 16 (A, B, Bi, C2) in which it was not read, the new session behind the cure listed the old decision, and the session of the mixed state, opened again and asked, brought it. Together with part 1: 56 tellings, 24 whole, 32 in which the correction waited in its session; 0 with a memory doubled, 0 that ended on the old decision, 0 in which the two harnesses disagreed about the project in a plain folder (28 of 28 plain tellings found the decision in the second harness or were refused for the build).

What the build pair changes is the wording in C1 and C2. From N on, the session left open answers `Eidnara was updated while this session was open. Close this harness and open it again to have it back: nothing else is needed, no reinstall and no restart of the daemon.` in the memory tool, the list and the status, and Pi's footer reads `Memory capture: off, close and open Pi again`; R's plugin said the general refusal in Pi and, in OpenCode, `Memory hit an internal error; see the plugin log. (invalid:internal)` and `managed daemon demand failed: native_payload_invalid` (part 3).

One more telling, `out/B-OP-repo-RN.json` (R to N, Pi second, run with `REOPEN_QUIET=1`): the Pi session of the mixed state was opened again over Pi's RPC mode with `--session <id>` and nothing was typed for 40 s: the correction was not read; it was read 11 s after the question was typed there.

**Limits of both parts.** One host; each telling twice; a scripted model, so the agent's words are the script's, and a model of a provider could itself restate a correction; sessions typed over Pi's RPC mode and OpenCode's server, where a notice that only a terminal shows does not appear (four tellings typed into the terminals are in part 3); every data root on local disk; no principal, version 1 of the contract in the host's task; the way back to the older packages was not walked beyond order D's old daemon on the newer store.
