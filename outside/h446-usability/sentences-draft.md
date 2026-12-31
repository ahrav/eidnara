# The sentences a ticket could add to the documents, as a draft (seat h446)

Each clause below is what the seat's cells showed on the default branch's tip `0c8b9e4804`; the cells stand in
`table.md` and `runs/`. Where a ticket changes one of the behaviors, its clause changes with it. Nothing here is
applied to a published document on this branch.

## README, Configuration, a new row under `history_summarizer.model`

| Key | Default | Effect |
|---|---|---|
| `history_summarizer.fallback_models` | unset | further models for Eidnara's own work, one name or a list, asked in this order where the one before refuses a call or gives an answer that cannot be used. A history fold asks the next one in the same run. The reading of your messages for memory asks the next one at the next try of the same message, which is made when you type again or open the harness, and each new message starts at the first model; of a longer list it asks the first three alone. The sorting of statements asks the first model alone. A model that does not answer within its time limit is not followed by the next one. Your own file alone can set this key and `history_summarizer.model`; `eidnara setup` writes the first model and leaves this key as it is. |

Cells: fold `pi-F-noaccess`, `pi-F-throttle`, `pi-F-garble`, `pi-F-noaccess-list4`, `pi-F-stall` and their OpenCode
twins; reading `pi-X-*`, `pi-L-noaccess`, `pi-L-noaccess-list4`, `pi-N-noaccess`; sorting the `sortonly` cells; the
project's file `pi-F-noaccess-projectlist`, `pi-F-noaccess-projectmodel`.

## README, "Model calls Eidnara adds"

- Row "Standing or remark sorting", column Model: "the first model of the summarizer chain" in place of "the same".
- Behind "`/eidnara-status` shows the summary calls counted ...": "It names no model: with more than one model in
  your configuration, your provider's records say which of them was called."
- Behind "The summary's own call is the daemon's: it goes on ... until it is answered or its time limit ends": "The
  limit is five minutes a request and eleven minutes a run."
- Row "`/eidnara-aug`": "those that `context_researcher` names, the next one where the one before refuses the call;
  `context_researcher.timeout_ms` is the time of the whole command, and OpenCode's own repeats of a throttled
  request count against it."

Cells: `pi-S-noaccess-sortonly` and its three twins; `pi-L-noaccess` (14 calls counted, 22 requests, two models);
`pi-F-stall`, `oc-F-stall` (300 s, 300 s, the rest of 660 s); `pi-A-stall`, `oc-A-stall`, `oc-A-throttle`,
`oc-A-fault`, `pi-A-noaccess-list4`.

## README, Configuration, `history_summarizer.model` and `memory.auto_capture`

- "the effective chain is used for history folding and extraction, and its first model for sorting".
- "extraction of the user's statements with the summarizer chain, and their sorting with its first model".

## `assets/eidnara.schema.json` (from `packages/opencode-plugin/src/config/schema/`)

- `history_summarizer.model`, `history_summarizer.fallback_models`: begin with "USER-LEVEL ONLY.", as the block's
  `disable`, `module_model`, `module_fallback_models` and `context_limit_tokens` do.
- `history_summarizer.fallback_models`: "Further models, asked in order where the one before refuses a call or
  answers without a usable result; a fold asks the next in the same run, the reading of messages at the message's
  next try and the first three alone, the sorting none of them; a model that runs into its time limit is not
  followed by the next."
- `context_researcher.fallback_models`: "Further models, asked in order where the one before refuses the call; not
  asked where the one before runs into `timeout_ms`."
- `context_researcher.timeout_ms`: "... for the whole `/eidnara-aug` command, whatever the number of models".

## The notice and the status (words, not documents)

- Pi's warning for a model that Pi does not list: the footer's words, "Pi has no model <name>", in place of "the
  model's provider gave no answer" (`pi-X-unknown`).
- For a 403 where the conversation's calls under the same key are answered: the provider's sentence in place of
  "the provider refused the key" (`pi-X-noaccess`).
- In the memory paragraph of `/eidnara-status`, where messages wait behind a refusal: the model that was asked, and
  "the next model of your list, <name>, reads them when you type again" (`pi-X-noaccess-idle660`).
