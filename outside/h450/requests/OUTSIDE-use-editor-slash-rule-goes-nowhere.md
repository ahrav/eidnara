OUTSIDE use: in an editor a typed rule that opens with a slash goes nowhere, and nothing says so

## What I need

Nothing. This is an outside seat's finding for the lead. It is a small one: the cause lies in OpenCode 1.19.6, and what the product can do is a sentence in the README.

## What I have

Seat h450 (use, usability; O5.2), host x86_64, build of the default branch's tip `0c8b9e4804b92669dc511758c4ad47831fb3e77d`, OpenCode 1.19.6, a scripted model. Cell `extra1` (and once more in the cells `cmd1`, `cmd2-proto` and `door1`).

**What I did.** In one editor's session (`opencode acp`), behind a stored rule, three sentences typed as a person types a rule about a path, each a `session/prompt` with one text block:

```
/tmp files are never committed, always remove them behind a run with the tool tamarisk.
/etc/hosts is never edited by a script here, always ask the person named wolfsbane first.
/src/generated is never edited by hand, always run the generator named orlaith.
```

Then the same three through `opencode serve` (`POST /session/<id>/message`).

**What I saw.** Through the editor, 3 of 3: the answer to `session/prompt` was `{"stopReason":"end_turn","_meta":{}}` with one `usage_update` and 0 bytes of text; the scripted model was sent 0 requests for the conversation and 0 requests for extraction. The message is not in the session: the request that OpenCode's own `/compact` sent for the whole conversation directly behind the three (11,890 bytes, 1 message) holds the word of the rule typed before them and none of the three words. Through `opencode serve`, 3 of 3: one request to the model each (53,034, 53,222 and 53,400 bytes, holding the sentence), and the extraction was asked about each sentence (`tamarisk`, `wolfsbane`, `orlaith`). In the cell `door1` the same rule with an ordinary word ahead of the path ("In /tmp no file is ever committed, ...") went to the model and to the extraction through the editor, 1 of 1.

So at the editor's door automatic capture does not see such a message at all, where at every other door of OpenCode it sees it; the person gets an ended turn with no answer and no word of a cause.

**Where it stands.** OpenCode 1.19.6, `packages/opencode/src/acp/service.ts` (tag `v1.19.6`): `detectSlashCommand` joins the text parts and takes every message that opens with `/` for a command; where the first word names no command of the directory and is not `compact`, `prompt` sends nothing and answers `promptResponse(undefined, ...)`, an ended turn. No hook of a plugin runs, so Eidnara's plugin cannot see the message or tell of it.

**The README's sentence.** Line 2102, under `memory.auto_capture`: "An editor's message that opens with a slash becomes one command line, with what you attach in it: what you type ahead of the attachment is taken, and what you type behind it is left out with it." That holds where the first word names a command (cell `door1`, C5: of `/init Never edit the changelog on the branch named brindlemoor.` with a file attached and a sentence behind it, the extraction was asked about `brindlemoor` and about neither the file's sentence nor the one behind it). It does not say what becomes of a message whose first word names none. The README's cure for a rule that stays out of the block ("state the rule in a message of its own, as a plain sentence that starts with an ordinary word", lines 45 to 46) names the form that also gets through here, for another reason.

**What I would change.** One sentence behind line 2102: in an editor, a message that opens with a slash and names no command is dropped by OpenCode 1.19.6 with no word, and neither the agent nor memory gets it; begin the sentence with a word. Nothing in the plugin.

**Where the records stand.** `outside/h450/out/extra1.json` (rows of the walk `slash`, by door) and `outside/h450/out/door1.json` (rows S1, S2, C5) on the branch `eid-outside/eid-1/outside-h450-usability`. Limits: three sentences once each, one more sentence in three other cells; OpenCode 1.19.6 alone; the client is the seat's own, and an editor of its own may keep a slash for itself before it sends anything.
