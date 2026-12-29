OUTSIDE explore: in OpenCode with a model that reasons, a tool's output goes out once without its tag and then with it, so the cache writes every output twice

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h293 (explore, system), found in the bet "the edit without the summary" when the scripted agent was made to reason. It stands on the tip with the fold on as well as on the prototype, and it is one of the lead's "a prompt cache that is lost": here by the mark, before any drop.

**The run.** The day of `OUTSIDE-explore-table-requests-1` (25 turns, two tool outputs of 6,560 tokens a turn, no pause), with the file `reasons` in the scripted provider's directory: the agent then answers each "STEP n" with a reasoning block (Bedrock's `reasoningContent` with a signature) and its tool calls, and no text beside them, as a model with thinking on does. Cells `oc-T-on-N-reasons` (origin/main 619d64fd7, the fold on), `oc-B-offce-N-reasons` (the prototype, the edit alone), `oc-T-offc-N-reasons` (the tip, the fold off: no tags), and the same three in Pi; `bash matrix-reasons.sh`, tables `out/oc-reasons.md` and `out/pi-reasons.md` on the branch `eid-outside/eid-1/outside-h293-system`.

**What I saw.** Tokens of each turn's two requests, with the prefix shared with the request before (c) and the rest (u), and the tool results that carry a tag:

| Cell | turn 3 | turn 4 |
| --- | --- | --- |
| OpenCode, tip, fold on | 39,665 c26,323 u13,282 tagged 5; 53,057 c39,605 u13,394 tagged 5 | 53,093 c39,749 u13,285 tagged 8; 66,489 c53,033 u13,397 tagged 8 |
| OpenCode, prototype, the edit alone | 39,666 c26,325 u13,282 tagged 5; 53,059 c39,606 u13,394 tagged 5 | 53,094 c39,750 u13,285 tagged 8; 66,490 c53,035 u13,397 tagged 8 |
| OpenCode, tip, fold off (no tags) | 38,550 c38,461 u30; 51,888 c38,490 u13,339 | 51,917 c51,828 u30; 65,256 c51,857 u13,340 |
| Pi, tip, fold on | 31,366 c31,258 u33 tagged 5; 44,777 c31,290 u13,412 tagged 8 | 44,808 c44,701 u33 tagged 8; 58,222 c44,732 u13,415 tagged 11 |

In OpenCode with tags, the first request of every turn shares 13,300 tokens less with the request before it than it should: 20 of the day's 26 turns open so in the prototype's cell, 1 in the cell without tags. The second request of a turn, sent with the new tool results, shows no tag on them (tagged 5 before and behind); the tags are there one request later. Two requests of `oc-B-offce-N-reasons` side by side (`cmp` of the bodies without their cache points, first difference at byte 212,872 of 265,882): the earlier has `"toolResult":{"toolUseId":"tooluse_h293_9","content":[{"text":"row 00000 of step 4 part a: ledger value 4 …`, the later `…"content":[{"text":"§18§ row 00000 of step 4 part a: ledger value 4 …`. Everything behind that byte is new to the cache, which is the turn's two outputs.

Over the day: uncached 632.8k tokens in the prototype's cell against 356.1k without tags, for an edit that dropped no output there (a step of reasoning and tool calls alone keeps its output); priced with an ideal cache 1,198.4k against 901.4k, +33 percent. With the fold on at the tip the same 13,300 tokens a turn stand inside 1,318.9k uncached. Pi does not have it (u33 at each turn's first request), and OpenCode without reasoning does not have it either (`oc-A-offce-N`: u33, tagged 11 at once).

**Where it stands in the code (619d64fd7).** `latest_assistant_message_mutation_exempt_mid` (`crates/daemon/src/transform.rs:14286`): for the OpenCode and the Claude Code profile, in the middle of a turn, the newest assistant message is exempt from every change where its first block is reasoning. In OpenCode a tool's result is a part of the assistant's message, so the exempt message holds the fresh results, and `tag_mint_inputs_from` mints no tag for a block of it (`:9472`). At the next pass the message is no longer the newest, the tags are written, and the bytes that the provider cached a request earlier are other bytes. The exemption is there for the reasoning block, which a provider checks by its signature; the tool results beside it need none.

**What I would change.** Write the tag of a result that stands in the exempt message either at once (the exemption kept to the reasoning block and the calls) or never until the message's bytes change for another reason. A test: two passes of an OpenCode window with a reasoning step, the second with one more message, and the served bytes of the first pass's results are a prefix of the second's.

**Limits.** A scripted model and an ideal prefix cache of mine (the prefix a request shares with the one before it); a real provider caches to the harness's cache points, of which OpenCode set one on the last message, so the miss is real where the last message's results are the ones that change. One run a cell; Claude Code's profile was not run. Tokens are bytes/4.
