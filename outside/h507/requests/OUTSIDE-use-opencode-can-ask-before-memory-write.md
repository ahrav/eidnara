OUTSIDE use: the README says that under OpenCode a server whose launch lists `write` writes unasked and names no way to be asked; OpenCode's own `permission` rule for the tool's published name puts the question before each `memory_write`

## What I need

Nothing. This is an outside seat's finding for the lead: a sentence that the README lacks, with its run.

## What I have

Seat h507 (use, usability; statement O5.1). One run of three cells, 07:20 UTC on 1 January 2027, x86_64 Linux: a real OpenCode 1.19.6 (the repository's `RustTestHarness`, fixture daemon, scripted provider in the model's place) with the real tool mode registered as a local MCP server named `tm` (`target/release/eidnara-host gateway --tools`, the README's second launch), the person's answers given through OpenCode's own permission API. Record `e2e-opencode-asks-before-a-write-run1.txt`, test `rig/h507-opencode-asks-before-a-write.test.ts` (under `outside/h507/` on `eid-outside/eid-1/outside-h507-usability`). In each cell the model calls `tm_memory_write` with a put, then with a second put, then `tm_memory_find`.

| `permission` in OpenCode's configuration | first put, the person answers "once" | second put, the person answers "reject" | Find | records behind |
| --- | --- | --- | --- | --- |
| `{ "tm_memory_write": "ask" }` | asked `tm_memory_write: *`; `{"request_id":"call-1","outcome":"written","key":"mem_1b83...","revision":1}` | asked `tm_memory_write: *`; the call ends with status `error`, no answer of the server | not asked; 1 result | 1 |
| `{ "tm_*": "ask" }` | asked; `written` | asked; `error` | asked `tm_memory_find: *`; 1 result | 1 |
| none | not asked; `written` | not asked; `written` | not asked; 2 results | 2 |

**What the README says.** In "The gateway's tool mode", the bullet "A headless run and `memory_write`": "Gemini CLI 0.74.1 and OpenCode 1.19.6 ran it with the settings that let Find and Read run. So under a harness of the last kind a server whose launch lists `write` writes unasked." The third row bears it out, now with `memory_write` itself. The only way on that the section gives a person who does not want that is "for a server that only reads, leave `write` out of `operations`". For the plugin's own tool the README does name the rule, in "What the measurements say": "In OpenCode 1.19.6 a `permission` rule for `eidnara_memory` holds for the agent's writes: `\"ask\"` puts OpenCode's question before each create, revise, archive and merge". It has no such sentence for the tool mode's tool, whose published name in OpenCode is the server's name, an underscore and `memory_write`.

**What I would change.** One sentence behind the bullet's last: "In OpenCode 1.19.6 a `permission` rule for the tool under its published name, the server's name, `_` and `memory_write`, as in `\"tm_memory_write\": \"ask\"` for a server registered as `tm`, puts OpenCode's question before each call; a rejected call writes nothing. The question names the tool and not the words." And the same caution as for the plugin's tool where it holds: what `opencode run` without `--auto` does with the question was not run here.

**Limit.** One run a rule; the question was answered through OpenCode's server API and not in its terminal; `opencode run`, an "always" answer and a rule of a subagent were not run. That a rejected call "writes nothing" rests on the Find of the same session (1 result where the cell without a rule has 2).
