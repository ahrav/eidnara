OUTSIDE use: a README sentence that a run contradicts: under a `principal` each, what the agent writes with `eidnara_memory` does not reach both

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Build: default branch at `74b2e19ffc`, made and packed by the README's Install block on this host (x86_64), Pi 1.10.0, a scripted model.

**The sentence that the run contradicts.** README, "Two people on one machine", third paragraph (landed by #2533): "With a `principal` each, what was captured under a name is given to sessions of that name alone; what was captured before the names were set, and what the agent writes with `eidnara_memory`, stays the project's and reaches both."

**The README's own sentence that says the opposite.** "Configuration": "What the agent creates with `eidnara_memory` in a session that names you is kept for you alone, unless its call says that it is for the project; one that it revises or merges stays with whom it was kept for; the tool's answer says which."

**What I did.** One login, one data home (`$S/sn`), one user file with `"principal": "{env:EIDNARA_WHO}"` (mira, otto), a Pi directory each, the same folder. Mira, in `pi --session-id standup-n1`: "Remember with the memory tool that the cache is named rookwood." (the scripted model calls `eidnara_memory` with `{"action":"create","category":"CONFIG_VALUES","content":"The cache of this project is named rookwood."}`). Otto, in a new session of the same folder: "Search your memory for: cache", then `/eidnara-memory-mark list`, then a `get` by the id of mira's memory.

**What I saw, word for word.**

- The tool's answer to mira: `{"action":"create","outcome":"applied","commitSeq":9,"knownAsOf":9,"objectId":"mem_68f6f0ea8f899ae2b7447db67f9bb68d","served":"search_only","note":"Kept for mira alone: no other person's session lists or finds it, and a search may not find it either; read it with get by its id. ...`
- Otto's search: `No results found for "cache" in the memories of /data/tsw/tmp/h393.sltjlF/work/harbor.`
- Otto's list: `2 memories of /data/tsw/tmp/h393.sltjlF/work/harbor, page 1 of 1.` / `This session reads as "otto": 2 of them are kept under that name, 0 for the project.` (his own two; `rookwood` on his list screen: 0 times).
- Otto's `get` of `mem_68f6f0ea8f899ae2b7447db67f9bb68d`: `{"action":"get","knownAsOf":21,"memories":[],"missingObjectIds":["mem_68f6f0ea8f899ae2b7447db67f9bb68d"]}`
- Mira's own search afterwards: `Found 1 result for "cache"` ... `The cache of this project is named rookwood.`

**Counts.** Roads by which the other named person was given the agent's memory: 0 of 3 (search, list, get by id). The section's sentence says it "reaches both".

**Reading.** For O2.3 the build does the safer thing and the Configuration section words it right. The section "Two people on one machine" promises a sharing that does not happen: a person who relies on it to hand a rule to a named colleague hands over nothing, and a person who reads it as a warning keeps private things out of the tool for no reason. The first half of the same sentence held in the run (otto's first request in a new session: 0 of mira's 25 words, 0 lines of a block).

**Where it stands.** README.md line 476 to 478 at `74b2e19ffc`; the true sentence at README.md line 1793 to 1795.

**What I would change.** In the section: "... what was captured before the names were set stays the project's and reaches both, and so does what the agent writes with `eidnara_memory` where its call says that it is for the project; what it writes otherwise in a session that names a person is kept for that person alone." One sentence, no code.

**Limits.** One run, Pi alone, a default call of the tool (no member that says "for the project"); the half "what was captured before the names were set" was not walked by this seat (h239 and h299 walked it before #2533).

Screens and tool answers: `~/research/outside/shots/n1-*.txt`, `~/research/outside/proxy-otto/tool-results.jsonl`, `~/research/outside/proxy-mira/tool-results.jsonl`.
