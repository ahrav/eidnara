OUTSIDE use: five rejected approaches were gone from every surface after 90 days, and no document, answer or notice names that time

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h210 (use, usability), bet "I have not touched this project for three months"; build `61e637ee4` installed by the README's steps, Pi 1.10.0, OpenCode 1.19.6, x86_64; the run and its clock are described in `OUTSIDE-use-gone-paths-given-as-current`.

**What I laid.** On the day the product's clock read 19 September 2026 (100 days before my return) the agent recorded five rejected approaches with `eidnara_memory` (`action=create, category=REJECTED_APPROACH`, with `antiMemory` and no `expiresAt`): three in OpenCode, two in Pi. Each answer read: `"outcome":"applied" … "served":"search_only","note":"Stored for search. It has no line of its own in <project-memory>; the user's own statement of the rule, typed as a plain sentence, is what later sessions are given while memory capture and the block are on."` No word of an end.

**Day −100, the same day.** Typed in Pi: `Search your memory for: rejected approach tide solver slow`. The tool's answer opened with the two that match:

```
[1] [anti-memory warning] score=0.80 id=mem_9cf45293e6a8d9aa7050e1d1a55ec9c9 match=lexical status=labeled (kept for search; no line of its own in <project-memory>)
⚠ Previously rejected: cache solver results in a global dictionary. Reason: heights went stale after a table reload. Verify before proceeding: confirm the rejection no longer applies to the tide solver is slow. (see mem_9cf45293e6a8d9aa7050e1d1a55ec9c9)
[2] [anti-memory warning] score=0.40 id=mem_38a7aa0fc94ce3db217a21be63d508ce …
```

`/eidnara-status` on day −92: `Counts: 0 history_segments · memories 65, 5 by search alone`.

**Day 0, 28 December (the five are 100 days old).**

| surface | typed | answer, word for word |
|---|---|---|
| the agent's search, Pi | `Search your memory for: rejected approach tide solver slow` | `Found 10 results …`, ten `[memory] … category=PROJECT_RULES` rows, 0 warnings |
| the agent's search, Pi | `Search your memory for: global dictionary stale heights` | `Found 2 results …`, 0 warnings |
| the list by id, Pi | `/eidnara-memory-mark list mem_9cf45293e6a8d9aa7050e1d1a55ec9c9` | `No memory of …/saltmarsh has "mem_9cf45293e6a8d9aa7050e1d1a55ec9c9". A rejected memory is not listed, and one that a correction replaced can be missing as well.` |
| the agent's read by id, Pi | (scripted call) `eidnara_memory {"action":"get","objectIds":["mem_9cf4…"]}` | `{"action":"get","knownAsOf":410,"memories":[],"missingObjectIds":["mem_9cf45293e6a8d9aa7050e1d1a55ec9c9"]}` |
| the status, Pi | `/eidnara-status` | `Counts: 0 history_segments · memories 90` (no "by search alone" until a later tool failure made it `1`) |
| the doctor, the daemon's status, the daemon's log | `eidnara doctor --harness pi`, `eidnara daemon status` | nothing about them |

5 of 5 gone from 5 surfaces, 0 words that anything lapsed. The list's sentence even misleads here: "A rejected memory is not listed" reads, to the person who holds the id of a rejected approach, as the rule for this kind and not as "it ran out". The agent that asks about the slow solver today gets rules and no warning, so the approach that was tried and rejected in September is open again.

**The time is stated to the model alone.** `ANTI_MEMORY_DEFAULT_TTL_MS = 90 * 24 * 60 * 60 * 1_000` (`packages/opencode-plugin/src/shared/kernel-client/anti-memory.ts:19`), and the tool's schema tells the model "omitted writes default to 90 days out" (`packages/pi-plugin/src/tools/eidnara-memory.ts:45`). `grep -c -i 'ninety\|90 days\|90-day'` gives 0 for `README.md`, 0 for `packages/cli/README.md`, 0 for `docs/portable-contract.md` (which says only that Find leaves out one "whose summary has expired"). The README's section on scope and lifetime says of a rule with a time limit that it "is kept with those words and no expiry"; it says nothing of this kind, the one memory that does expire. The rows are still in the Kernel store; nothing serves them and I found no way to bring one back or to renew it.

**What I would change.** (1) The tool's answer names the day: `Kept for search until 2026-12-18.` (2) The list by id and `get` say what happened: `mem_9cf4… was a rejected approach that lapsed on 2026-12-18` in place of "No memory" and `missingObjectIds`. (3) The status counts them (`5 rejected approaches lapsed since your last session`), once, at the first session behind the lapse. (4) One README sentence in "Scope and lifetime" with the 90 days and what to do to keep one (state it as a rule, or have the agent write it again).

**Limits.** One run, five records, all with the default end; I did not write one with `expiresAt` set. The ranked search route was not available in this install (`the fused search route is unavailable (no_manifest); results come from the legacy snapshot scan`), on both days alike.

Files on `eid-outside/eid-1/outside-h210-usability` under `research-outside/h210-three-months/`: `proxy/tool-results.jsonl` (the five creates and the search of day −100), `runs/t2-pi-search-rejected.txt`, `runs/t2-pi-search-rejected2.txt`, `runs/t2-pi-list-rejected-id.txt`, `runs/t2-pi-get-expired.txt`, `shots/d92-p5-status.txt`, `shots/t1-pi-old-status.txt`.
