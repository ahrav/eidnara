OUTSIDE use: a record that `memory_write` wrote under a free category cannot be corrected by Pi's or OpenCode's memory tool until the agent guesses a category; the refusal names seven, the README six, and two of the seven are refused next

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h507 (use, usability; statement O5.1), build of the default branch at `c3e239dc3e`, installed by the README's Install block, daemon started with `eidnara daemon start`, x86_64 Linux, 1 January 2027, cells run 05:17 to 05:19 UTC. Records: `~/research/outside/records/c04-tool-put-seen-in-pi.txt` and `c05-pi-revises-tool-record.txt` (on the branch `eid-outside/eid-1/outside-h507-usability` under `outside/h507/records/` at the seat's end).

**The walk.** A harness with tool access alone records a fact in the project by the README's second launch. The schema of `memory_write` says of `category`: "A word for the kind of record, such as \"ARCHITECTURE\", 1 to 256 bytes and not blank", and the README's own seeding line writes `"category":"FACT"`; I took `FACT`:

```
tool put (EW1)  arguments {"source":"memory","write_id":"eeeeeeeeeeeeeeeeeeeeeeeeeeee0001","put":{"content":{"category":"FACT","summary":"The staging database is wiped every Monday at nine.","rationale":"the operations calendar"}}}
                -> {"key":"mem_4412d97b9527ff3866f0e27ce3b2cc06","outcome":"written","request_id":"call-1","revision":1}
```

Pi and OpenCode find it (list, search, `get` and `show` in Pi, list, search and `get` in OpenCode: 7 of 7 reads show it; the search and the `get` print `category=FACT`). Then the person asks the agent in Pi to correct the hour. The calls of `eidnara_memory`, in the order an agent reaches them from the answers alone:

```
1. revise {objectId, content, reason}                       -> MemoryInputError: unknown claim category: FACT (expected one of PROJECT_RULES, ARCHITECTURE, CONSTRAINTS, CONFIG_VALUES, NAMING, FINDING, REJECTED_APPROACH)
2. revise {..., category: "FACT"}                           -> the same message
3. revise {..., category: "FINDING"}                        -> MemoryInputError: a FINDING needs 'evidence'. Say what showed it: a command and its output, a file and its line, or a test.
4. revise {..., category: "REJECTED_APPROACH"}              -> MemoryInputError: revise anti-memory requires category REJECTED_APPROACH, antiMemory payload, and no content
5. revise {..., category: "ARCHITECTURE"}                   -> {"action":"revise","outcome":"applied",...,"objectId":"mem_e36a2d79ab69e84d64e53f09171628ce"}
5 again, same call id                                        -> "outcome":"already applied"      count behind: 2, as before
```

The tool-only harness then reads `changed` to revision 2 and the record under `"category":"ARCHITECTURE"`: the correction took effect once, and the retried one took no second effect. The statement holds here in its effect. What does not hold is the path:

- Call 1 sends no category and is refused for one: the message names the stored record's category as if the call had sent it, and does not say that a `revise` of such a record must state a category of the plugin's own.
- The message offers seven names. The README says of this case (section "The gateway's tool mode", bullet "What a call of `memory_write` leaves"): "The plugins' `revise` of a record whose category is none of theirs wants one of six names: the seven of their list without `REJECTED_APPROACH`." The run agrees with the README and not with the message: `REJECTED_APPROACH` is refused (call 4), and `FINDING` is refused as well unless the call adds `evidence` (call 3), which neither the message nor that README sentence says.
- The correction can only be made by giving the fact another kind than its writer gave it: `FACT` becomes `ARCHITECTURE`, and the tool-only harness, which wrote `FACT`, reads its own record back under a name it did not write. A search in Pi prints `category=FACT` for the record before the revise, so the list that refuses `FACT` is not the list that the product itself shows.

An agent that takes a name such as `ARCHITECTURE` from the message at once spends the one refused call; one that picks `FINDING` (a fact that was found) or `REJECTED_APPROACH` spends one or two more. Counted here: 4 refused calls before the applied one, 0 of them with a second effect.

**Limit.** The calls were made by the seat's driver over the plugin's own `executeEidnaraMemory` (after seat h383's `tool.ts`), with the arguments that the tool's schema gives a model; no model chose them. One run.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-memory/write-shape.ts:32`: `unknown claim category: ${category} (expected one of ${WRITABLE_MEMORY_CATEGORIES.join(", ")})`; the schema of `memory_write` in `crates/portable-gateway/src/tools.rs` (category as free text); README, the bullet named above.

**What I would change.** One of two, for the lead to rule. (a) The smaller: where a `revise` states no category and the record's own is none of the plugin's, the message says so and names what works: "this memory was written under the category FACT, which this tool does not write; state one of PROJECT_RULES, ARCHITECTURE, CONSTRAINTS, CONFIG_VALUES, NAMING, or FINDING with `evidence`, in `category`". (b) The one that keeps the writer's word: a `revise` that states no category keeps the record's category as it stands, whatever it is, as the contract's `correct` does with the source kind; the plugin then refuses a foreign category only where the call itself states one.
