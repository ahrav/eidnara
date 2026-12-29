OUTSIDE use: the agent's revise takes a person's stale or disputed mark off a note, with the same words, and no answer says so

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h277 (use, ergonomics), bet "two hands on one memory". Build: `origin/main` at `ad82686441a682788aedb43cf2cfabff772b0bde`, built and installed by the README's Install block alone; Pi 1.12.0, OpenCode 1.19.6, Node.js 24.24.0, Bun 1.3.14, host x86_64; the model is the seat's script (it calls the tool a typed line names and reads the tool's answer back), so the records show what the product does and says, not what a real model would choose.

**What I saw.** One person marks a note of the agent's memory tool stale (or disputes a finding, with a file as evidence) in the OpenCode window. In the Pi window the agent revises the same note through `eidnara_memory`. Where the mark lands first, both are answered as applied, and afterwards the note stands as an ordinary live note under a new id: the list has lost the word `stale`, the host's Find and Read have lost the label `outdated` (or `disputed`) and say `inferred`, and the next session's search serves it with no caution. The person's mark is gone, with the evidence it cited. It is no race: the same happens when the revise comes 3 seconds later and repeats the note's words unchanged.

Counts (cells of `rig/race.ts`, 14 shifted runs and one run with `eidnara daemon restart` between the two answers):

- `note-mark-revise` (OpenCode `/eidnara-memory-mark mark_stale <id> --yes` beside Pi `eidnara_memory revise`): 11 of 15 runs both answered applied and the note stood live and unmarked (offsets of the revise behind the mark: 15, -15, 40, -40, 100, 250, 600, 5, -5, 1500 ms, and the restart run); 4 runs the revise landed first and the mark answered `Not Applied`, naming the newest id and the command for it (a good answer).
- `finding-dispute-revise` (OpenCode `/eidnara-memory-mark mark_disputed <id> --path README.md@<oid> --yes` beside Pi `eidnara_memory revise` of a FINDING): 12 of 15 runs both answered applied and the finding stood with the label `inferred`.

**The run that shows it without a second hand** (`rig/probe-base.ts m`, records `out/probes/probe-base-m.json`), word for word:

```
17:23:14.372 the person's mark_stale: Eidnara Memory: Applied
  mark_stale: it no longer holds. It leaves the block and the ranked search, and stays listed. [...]
  Disposition active -> stale, by mark_stale on mem_fbfa7fc8fe851f495481d8a01fec2903
17:23:14.643 list mnostsa: - mem_fbfa7fc8fe851f495481d8a01fec2903
  stale, not in block: For mnostsa we use amber.
17:23:14.751 get (the agent's tool): {"action":"get","knownAsOf":86,"memories":[{"objectId":"mem_fbfa7fc8fe851f495481d8a01fec2903","category":"ARCHITECTURE","content":"For mnostsa we use amber.","labeled":true,"sensitivity":"normal","knownAsOf":86}],"missingObjectIds":[]}
17:23:14.836 host Find: {"key":"mem_fbfa7fc8fe851f495481d8a01fec2903","label":"outdated","revision":1}
17:23:18.115 the agent's revise, same words, 3 s behind the mark: {"action":"revise","outcome":"applied","commitSeq":92,"knownAsOf":92,"objectId":"mem_4e36f0477f267dd16c73c2638044449e","served":"search_only","note":"Stored for search. [...]","objects":["mem_4e36f0477f267dd16c73c2638044449e","mem_fbfa7fc8fe851f495481d8a01fec2903"]}
17:23:18.382 list mnostsa: - mem_4e36f0477f267dd16c73c2638044449e
  not in block (written with the memory tool; a search finds it): For mnostsa we use amber.
17:23:18.552 host Find: {"key":"mem_fbfa7fc8fe851f495481d8a01fec2903","label":"inferred","revision":2}
17:23:18.676 host Read by the first id: summary "For mnostsa we use amber.", provenance.label "inferred"
```

The disputed finding goes the same way: `Disposition active -> disputed, by mark_disputed on mem_d8819a69e8d3bddb716cbf3ff269e8d8 Receipt #126.`, host Find `"label":"disputed"`; then the agent's revise with the same words and the same evidence answers `"outcome":"applied"`, and the host's Find and Read give `"label":"inferred"`.

Three things stand behind it, each of which a person or an agent meets alone as well:

1. **The tool's `get` has no word for a mark.** The `get` above is of a note that the list calls `stale` and the host labels `outdated`; its answer carries `labeled`, `sensitivity` and the text, and nothing of the disposition. An agent that reads before it writes, as the tool's own errors ask ("Re-read ... with eidnara_memory get, then retry"), cannot learn that the person retired the note. The same holds for a disputed finding.
2. **`revise` (and `merge`) answer `applied` over a marked note and say nothing of the mark.** The successor is a new object with the disposition `active`. The tool does carry one property of the predecessor over a rewrite: `strictestSensitivity(predecessors)` (`packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`, about lines 326 to 330, used at 925 and 1017), so that "a sensitive predecessor's content never reaches automatic surfaces". The person's mark is not carried.
3. **The list has no word for a disputed note.** After `mark_disputed` the mark's answer says "It leaves the block and stays listed", and `/eidnara-memory-mark list` shows the finding as `not in block (written with the memory tool; a search finds it)`, the same line as before the mark; only the host's label and the search differ. So the person who disputed cannot see on the list that the dispute stands, nor that it went.

**What each was told.** The person: `Eidnara Memory: Applied ... Disposition active -> stale ... To have it back, state the rule again. A rule stored again has a new id. Receipt #N.` The agent: `{"action":"revise","outcome":"applied",...}`. Nobody is told later: no notice at the next turn of either window (`openWindowsNextTurn` of both cells: `[]`), none in a new session of either harness. The next morning the person finds the note by its words in the list, under an id they never marked, with no `stale`; `/eidnara-memory-mark show <the id they marked>` says `mem_X is an earlier version of mem_Y; this answer is for the newest` and nothing of the mark.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: the `get` row (about line 88) and the `revise` and `merge` envelopes (`supersede_decision`, about lines 898 and 985); the Pi tool goes through the same executor (`packages/pi-plugin/src/tools/eidnara-memory.ts`). The README's rule "The tool cannot revise, archive or merge a rule of yours that capture had approved for the block, or another memory that rests on an approval" covers the user's approval and not the user's demotion.

**What I would change.** (a) `get` names the disposition of each memory it serves (`stale`, `disputed`), as the list and the host's label do. (b) A `revise` or `merge` whose target is stale or disputed either is refused with the mark named and the user's way on (as the refusal for a user's own rule reads today), or carries the disposition to the successor and says so in its answer; the first is the smaller change and keeps "the tool can only lower a memory's standing" true for `revise` as it is for `dispute`. (c) The list has a word for `disputed`, as it has for `stale` and `contested`.

**Limits.** One build, one host, a scripted model; 15 runs a cell and one sequential run of each variant. A `merge` goes the same way (`rig/probe-merge.ts g`, `out/probes/probe-merge-g.json`): two notes, the first marked stale (host Find: `"label":"outdated"`) or disputed (`"label":"disputed"`), the agent's merge of both 3 s later answers `"outcome":"applied"`, and the survivor is listed as `not in block (written with the memory tool; a search finds it)` and read with `"label":"inferred"`. So does the host's seeding `correct` over a record that the person marked stale (cell `seed-mark-correct`: 8 of 15 runs both answered as done and the record stood with `inferred`). Not tried: a mark under ranked search (the install has none: `the fused search route is unavailable (no_manifest)`).

Records: branch `eid-outside/eid-1/outside-h277-ergonomics`, `outside/h277/out/cells/note-mark-revise.json`, `finding-dispute-revise.json`, `out/probes/probe-base-m.json`; the same under `~/research/outside/h277/`.
