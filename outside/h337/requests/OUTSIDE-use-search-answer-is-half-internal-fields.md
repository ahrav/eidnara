OUTSIDE use: more than half of a search answer is the stored line of internal fields under each of the user's rules

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h337 (use, ergonomics), seen beside the bet "the correction that missed" where the walk read what the next session of each harness is given. Build: `origin/main` at d16cd9156, installed by the README's Install block on an x86_64 host, Pi 1.10.0 and OpenCode 1.19.6, a standard installation (no ranked search); records on the branch `eid-outside/eid-1/outside-h337-ergonomics` under `outside/h337/`.

**What I saw.** Behind each of thirty corrections a new Pi session and a new OpenCode session asked one question, and the agent called `eidnara_search` with it. The whole answer, as the provider was sent it (`peer-logs`, read by `rig/searchfull.ts` into `out/search-<telling>.json`), begins like this for "Which port does the payments service listen on?":

```
Found 10 results for "Which port does the payments service listen on?":

[1] [memory] score=0.75 id=mem_d10809aa7a54ca3cc5fb150f7abbda90 category=PROJECT_RULES match=lexical
  User stated: No: the payments service listens on port 9443.
  {"anchor":"anchored","citation":"source_capture_off","lifetime":"lasting","message":"msg_2c6e02cbe001yzBhazlqv7wrY5","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"No: the payments service listens on port 9443.","session":"ses_d3920a89effeKmCM964HIoJjM4","source":"memory_capture","speaker":"user"}

[2] [memory] score=0.63 id=mem_7f57b4be0c5481830f98513b74293e15 category=PROJECT_RULES match=lexical
  User stated: The search service listens on port 9200.
  {"anchor":"anchored","citation":"source_capture_off","lifetime":"lasting","message":"msg_2c6df594f0012J1RrulAcQn4tI","model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0","quote":"The search service listens on port 9200.","session":"ses_d3920a89effeKmCM964HIoJjM4","source":"memory_capture","speaker":"user"}
```

Under every rule of the user's stands capture's own record of the row: the anchor, the citation state, the lifetime, a message id, the model that read the message, the sentence once more, a session id, the source and the speaker. In the 60 search answers of one telling (careful reader, telling a; telling d the same to the byte):

- 576 results, 494 of them with such a line (the other 82 are memories the agent wrote, which have none);
- 285,160 bytes of answers, 166,430 of them in those lines: 58 percent, 337 bytes a line on average, against 43 to 158 bytes for the line that holds the rule.

So an agent that looks a rule up to answer or to correct it reads the rule twice and seven fields it can do nothing with (it has no tool that takes a message id, a session id or a citation state), and a person who is read the answer sees the same. An answer is 4,753 bytes on average, 2,774 of them in those lines. The eager reader's tellings give 286,528 and 167,310 bytes.

**Where it stands.** `packages/opencode-plugin/src/tools/eidnara-search/kernel-memory-search.ts:511-516`: the content of a hit is `${summary}\n${rationale}` wherever the row has a rationale that is no finding's evidence, with the reason that "a hit can match in the rationale alone, or in what a capture's record says there". The same file already knows capture's record apart from an agent's reason: the text that terms are looked for in takes, of a capture row's record, "the `lead` and `quote` alone" (`:211-225`), and `holdsCaptureRecord` (`:312-327`) tells such a row.

**What I would change.** The smallest thing: where the rationale is capture's record, render of it what the search matched in, the `lead` where it has one, and leave the record's other fields to `/eidnara-memory-mark show ID`, which prints the session, the message and the quoted sentence for a person. A rationale that an agent wrote stays as it is.

**Limits.** Counted on one project of forty memories and sixty questions of one walk, on a standard installation where every search reads the stored rows; the share on an installation with ranked search was not measured. Whether a model answers worse for the extra bytes was not measured; the count is of bytes alone.
