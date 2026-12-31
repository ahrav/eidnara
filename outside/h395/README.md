# Outside seat h395 (use, usability; statement O5.1)

The two passages on explicit writes and corrections that came to the default branch behind every earlier O5.1 seat,
each walked as a path by the published words alone: the word `forProject` that a named person's agent needs for a
change of a project's note (#2558, 00:34 UTC on 31 December 2026), and the README's section "A rule file beside
memory" with its two commands (#2540, 01:00 UTC). Build of the default branch at `9d78a21f2e`, host x86_64,
31 December 2026 from 01:56 UTC. No pull request belongs to this branch.

## What stands here

| Path | Holds |
| --- | --- |
| `result-table.md` | every cell: who, where, what was sent or typed, the answer, the count before and behind, and the sentence that the cell holds or contradicts |
| `records/phase-*.txt` | the cells as the runs printed them, one file a phase (A to O) |
| `records/e2e-*.txt` | the seat's four tests in the real harnesses, run by run, at the tip and at the prototype |
| `records/explore-*.txt` | six looks in the real harnesses: a number behind `--` in `opencode run`, the page flag there at the first prototype, a note against the rule file in Pi, a name that OpenCode reads for a second directory, the section's two commands on a rule of the block, and a name that Pi reads at `/new` |
| `rig/env.sh`, `rig/tool.ts` | the driver, after the rigs of seats h354 and h383: the fixture daemon on a data root of the seat's own, and the plugins' own `eidnara_memory` and `eidnara_search` tool bodies and the words a person types behind `/eidnara-memory-mark`, parsed in the order of Pi's command, over the plugins' kernel client, one process a call |
| `rig/notes40.ts`, `rig/idmatch.ts` | the forty notes of the project `ledger`, and the count of words in texts and in ids |
| `prototype-2-stale-in-the-plugin.patch` | a remedy for the stale mark that was tried and set aside (it is no commit) |
| `requests/` | the seat's requests as filed |

The tests, in `packages/e2e-tests/tests/` (none has an entry in `mode-manifest.json`):

| Test file | Harness | Tip | With the two prototypes |
| --- | --- | --- | --- |
| `rule-file-list-by-words-pi.test.ts` | Pi 1.10.0, RPC mode | 4 fail, 3 runs of 3 | 4 pass, 3 of 3 |
| `rule-file-section-opencode.test.ts` | OpenCode 1.19.6, `opencode run --command` | 5 fail, 3 of 3 | the 2 of the list and the 1 of a mark sent again pass, the 2 of the stale mark's get and revise fail, 3 of 3 |
| `stale-mark-and-the-agents-revise-pi.test.ts` | Pi 1.10.0 | 2 fail, 3 of 3 | not touched |
| `note-against-the-rule-file-pi.test.ts` | Pi 1.10.0, a scripted model | the control passes, the note's case fails, 3 of 3 | not touched |

The prototypes, each a commit on this branch:

| Commit | Change | Lines |
| --- | --- | --- |
| `331114ecbb` | `packages/opencode-plugin/src/shared/memory-list.ts`: a list by words has its pages (`--page=<n>`), a number typed alone past the last page is looked for as a word, and a short word of an id's own characters finds no id by chance; with its unit tests | 50 added, 11 taken out; tests 45 added, 3 taken out |
| `5a5b9d700c` | `packages/opencode-plugin/src/shared/memory-mark-command.ts`: a mark that cites no evidence records nothing where the memory has its disposition already, whichever session sends it; with its unit test | 4 added, 1 taken out; test 27 added |

## The findings, as filed with the lead

1. A list by words shows three memories and names no way to the others, also once the three are marked stale.
   (`OUTSIDE-use-list-words-shows-three`)
2. A number typed alone behind `list` is read as a page, with no word that it was. (`OUTSIDE-use-list-number-is-a-page`)
3. A word is looked for in ids as well, so the count and the rows shown hold memories without the word.
   (`OUTSIDE-use-list-words-match-ids`)
4. A line of the rule file pasted with its dash or in quotes finds nothing, and the answer names other causes.
   (`OUTSIDE-use-list-pasted-line-finds-nothing`)
5. A person's `mark_stale` on a note of the agent's is gone with the agent's next revise, and `get` shows the note
   without the mark. (`OUTSIDE-use-stale-mark-gone-with-a-revise`, `-stale-mark-tests-and-a-tried-remedy`)
6. The section's last sentence does not hold for the agent's memory tool: a rejected memory's words are stored again.
   (`OUTSIDE-use-rule-file-last-sentence-rejected-words`; seat h383's fourth finding, at the tip)
7. A rule that the agent was asked to remember comes with no word on a disagreement with the rule file.
   (`OUTSIDE-use-remembered-rule-against-rule-file`)
8. Under a name, each change of a project's note costs the agent a refused call first, since no read says whose a
   memory is. (`OUTSIDE-use-forproject-costs-a-refused-call`)
9. Behind the `--` that the README and a mark's answer write, a number ends `opencode run --command
   eidnara-memory-mark` with OpenCode's "Unexpected error". (`OUTSIDE-use-opencode-run-number-behind-dashes`)

10. A mark sent again from another session or the other harness is written again and answered "Applied".
    (`OUTSIDE-use-mark-sent-again-is-written-again`, with the second prototype)

The prototype for 1 to 3: `OUTSIDE-use-list-by-words-prototype`.

## To run

```bash
export PATH=/opt/node/line-24/bin:$PATH          # Node 24 first; Bun 1.3.14
bun install --frozen-lockfile
cargo build --release -p daemon --bin eidnara-host --locked
cargo build --release -p daemon --example direct_host_fixture --features direct-host-fixture --locked
bun run --cwd packages/shm-native build:native && bun run --cwd packages/shm-native build:js
bun run --cwd packages/opencode-plugin build && bun run --cwd packages/pi-plugin build
cd packages/e2e-tests && bun test tests/rule-file-list-by-words-pi.test.ts tests/rule-file-section-opencode.test.ts \
  tests/stale-mark-and-the-agents-revise-pi.test.ts tests/note-against-the-rule-file-pi.test.ts
```

The rig's cells: `source outside/h395/rig/env.sh` with its `S` set to a scratch directory, `up <root>`, then `cell`,
`cmdcell`, `ask` and `seed` as `records/phase-*.txt` show them, and `down <root>`.
