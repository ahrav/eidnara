OUTSIDE use: the result table of the seat h383, part 3 of 3: the prototypes, the tests in the real harnesses, the counts and the limits

## What I need

Nothing. This is an outside seat's result table for the lead.

## What I have

Seat h383 (use, usability; statement O5.1). The table stands whole as `outside/h383/result-table.md` on the branch `eid-outside/eid-1/outside-h383-usability`; this is its part 3 of 3, lines 220 to 262, as it stands there.

### M and N. The two prototypes (commits on this branch, on top of `33bded449b`)

| Cell | Who, where | Act | Tip | Prototype |
| --- | --- | --- | --- | --- |
| M1 | bob, Pi | `mark_stale <the project's note>`, no `--yes` | `Applied`, written at once (G1, G9) | `## Eidnara Memory: Confirmation Needed` `Nothing was written. To apply it, run:` ... `mark_stale on mem_395b... changes its mark (active -> stale) and no surface that serves it.` `This memory is kept for the project and not under the name "bob": a mark on it holds for every session of this project, whatever name it has.` |
| M3 | alice, OC | `mark_stale <her own note>`, no `--yes` | `Applied` (G2) | `Applied` ... `Receipt #42.` (unchanged) |
| M4 | nobody, OC | `mark_stale <the project's note>`, no `--yes` | `Applied` | `Applied` ... `Receipt #43.` (unchanged: a session with no name is asked nothing) |
| N1 | alice, OC | search that finds her own note | `(kept for search; no line of its own in <project-memory>)` (B1, L2) | `(kept for this user alone, not for the project; no line of its own in <project-memory>)` |
| N2 | alice, OC | `get` of her own and the project's | no member (B3, L3) | `"keptFor":"the project"` and `"keptFor":"this user alone"` |
| N4 | bob, Pi | `get` of both | the project's alone | the project's alone, with `"keptFor":"the project"` |
| N5, N6 | nobody, OC | search and `get` | as at the tip | unchanged: no member in a session with no name |

### The seat's tests in the real harnesses

| Test (`packages/e2e-tests/tests/`) | Harness | Tip `33bded449b` | First prototype `2c6bbef26d` | Both prototypes |
| --- | --- | --- | --- | --- |
| `named-person-mark-on-tool-note-pi.test.ts` | Pi 1.10.0, RPC mode; Alice's note written by the tool body, Bob marks | fails 3 of 3: `"method": "entry"`, `## Eidnara Memory: Applied` | passes 3 of 3 | passes 1 of 1 |
| `named-person-mark-on-tool-note-opencode.test.ts` | OpenCode 1.19.6; the scripted model calls `eidnara_memory` with `forProject: true`, then `opencode run --command eidnara-memory-mark -- mark_stale <id>` | fails 3 of 3: `Error: Eidnara Memory: Applied` | passes 3 of 3 | passes 1 of 1 |
| `named-session-pi.test.ts` (the repository's) | Pi 1.10.0 | passes 2 of 2 | passes 2 of 2 | passes 2 of 2 |
| `pi-rust-delivery.test.ts` (the repository's; an own note in a real session) | Pi 1.10.0 | not run by the seat | not run | passes 2 of 2 |

### The counts

- Second sends of a write, a correction, a retirement or an erase under the identity of the first: 17 (A3, A4, B6, B7, E3, E4, E5, F2, F7, I9, J2, J14, J20, K3, and the refused E8, E9, I10). In 17 of 17 the count behind the send was the count ahead of it. Two further sends were the first to take effect behind an answer that had not come (K2, K7), and each took effect once.
- The same words under a new call: 6 (E6, E7, H3, I13, O3, O4). 6 of 6 stored a further memory; three of them (H3, O3, O4) stored words that the person had rejected and one (I13) words that the operator had erased.
- A mark typed again: 3 (G7, G8, G9). In its own session it answered `Unchanged` and wrote nothing (G8); from the other harness and from another person's session it answered `Applied` on a commit that changed nothing (G7, G9).
- Corrections made in another harness than the one that wrote the memory's newest version, by a session that may: 9 (B4, B5, F1, F4, F5, G2, L5, L6, and H10 on the host's). 9 of 9 took effect, and the lists of both harnesses and the tool mode showed them (G3, F9, D2a to D2e).
- Acts by a session that may not (another name, or none, on a person's own note; a named session's agent on a shared memory that no tool made; a seeding statement under another author or none): 13 (C5, C6, C7, C11, C12, H8, H9, I6, I7, J11, J12, J17, J18). 13 of 13 refused, nothing written.
- Reads of a person's own note by another name or by none: 7 in the plugins (C1, C3, C4, C8, C9, C10, C13) and 11 in the tool mode (the finds of D1a, D1f and D1g, and D2g's find and seven reads); 0 of 18 served it. Under her own name and version 1 alone the tool mode left it out as well (D1c), as the README says.
- Sentences of the README that a run contradicts: 3 (R455; R1773's second half, with the list's "You confirm it first"; R106 as a person reads it). Sentences that held in every cell tried: R40, R180, R1762, R1777, R1803, R1369, R1371, R1557, R1158.
- A tool-only harness wrote nothing: the tool mode lists two tools and neither writes, as the README's table says.

### What a pass here leaves unestablished

The agent's calls were made by a driver with the arguments that the tool's schema gives a model, so nothing here says what a
model does with `forProject` when a person says "remember that for the team". The daemon was the fixture daemon; an installed
daemon, its capture, its reviews and a ranked search were not in the run, so R40's and line 1796's words on the ranked search
and line 106's words on captured text were not tried. Each cell ran once, but the two tests (3 runs each at the tip and at
the first prototype). OpenCode's terminal and Pi's interactive terminal were not driven.
