OUTSIDE explore: table 2 of 4: every default that sets a size, a count or a time, and what is on with no key in the schema

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h290 (explore, system), build of the default branch's tip `64398ec5b` on x86_64 (`uname -m`). The build, the day, the runs, their commands, their spread and their limits stand at the head of `OUTSIDE-explore-table-1.md`; "nothing moves" means that every figure of the variant's runs lies inside the range of the default's runs (8 in OpenCode, 6 in Pi). Bytes are of every request sent to any model over the day; all tasks are 4 of 4 right unless a row says otherwise.

**Sizes, counts and times that the product reads.**

| Default | The documents' figure | OpenCode: halved (or as named) against the default | Pi | Reading |
|---|---|---|---|---|
| `memory.injection_budget_tokens` 4000 | DECISIONS D1: "from 76.0 to 80.1 at the default budget ... and from 65.0 to 76.6 at a 1,350-token budget"; D2: "the fullest held 2,256 of 4,000 tokens"; ROADMAP: checked "at 4,000 and at 1,350 tokens". None above 4,000 | the day (6 statements): 2000 and 500 move nothing, the block is 941 bytes at all three. A day that fills it (150 statements, 11 asked): 500: 1 of 11; 2000: 4; 4000: 7; 8000 and 20000: 11 | the day: block 2,644 bytes at 4000, 1,966 at 2000, 1,061 at 500 (the list of named files shrinks), bytes -0.2% and -1.0%. The day that fills it: as OpenCode | agrees in direction; no figure where it is full against a larger one; `OUTSIDE-explore-budget-where-the-block-is-full.md` |
| `execute_threshold_percentage` 65 | none found (the README gives its arithmetic: "some 19,500 tokens of a window of 200,000") | 32.5: bytes -14.7%; 13 summarizer calls against 6; daemon's processor time +59%; under a cache's prices +26% | 32.5: -18.7%; 11 against 4; +60%; under a cache's prices +44% | no figure; the comparison ranks it the wrong way round; `OUTSIDE-explore-threshold-and-cache.md` |
| `memory.auto_search.score_threshold` 0.6 and `min_prompt_chars` 20 | none found | 0.3, and 10: the same 11 hints; nothing moves | the same 8 hints; nothing moves | changed nothing |
| `protected_tags` 20 (default in code, none in the schema) | none (D116 names it: "twice as many as `protected_tags` says and so 40 by default") | 10: nothing moves | nothing moves | changed nothing |
| `clear_reasoning_age` 50 | none found | 25: nothing moves | nothing moves | not exercised: the scripted model writes no reasoning |
| `history_budget_percentage` 0.15 | the README's arithmetic alone | 0.075: nothing moves; the day's `<session-history>` is 8,091 bytes | nothing moves; 5,202 bytes | not binding on the day |
| `cache_ttl` "5m" | none found | "150s": nothing moves. With one wait of 320 s: "5m" and "1h" send the same 8,063,918 bytes of history | nothing moves; with the wait the same 5,650,019 | changed nothing, also behind a wait longer than it |
| `history_summarizer.context_limit_tokens` 128000 (default in code) | none found | 64000: nothing moves (6 calls of about 90,000 bytes either way) | nothing moves | not binding on the day |
| `project_docs.files` two files (default in code) | none of a benefit; README and D82 give its caps. D19's figure (0.726 against 0.587) is of another element, the list of changed documents inside the memory block | none: the block of my two files, 5,249 bytes, leaves every request; -2.3% | -5.0% | cost and could not earn: no task of the day asks for a document |
| `prompt_surface.default` "full" | none found | "light": -2.2% (2,260 bytes of system prompt and 3,421 of tool text a request) | -3.1% (3,421 of tool text) | cost and could not earn |
| `toast_duration_ms` 5000 | none found | 2500: nothing moves | nothing moves | not exercised: a toast needs a terminal |
| `context_researcher.timeout_ms` 30000 | none found | 15000: nothing moves | nothing moves | not exercised: it runs on `/eidnara-aug` alone |
| `history_summarizer_timeout_ms` 300000, `commit_cluster_trigger.min_clusters` 3, `sqlite.cache_size_mb` 64, `sqlite.mmap_size_mb` 0, `memory.retrieval_count_promotion_threshold` 3, `memory.git_commit_indexing.since_days` 365 and `.max_commits` 2000 | the schema: "Accepted without effect" | variant `inert`: nothing moves | nothing moves | agrees |

**What is on, or set, with no key in the schema.**

| Default | The documents' figure | My day | Reading |
|---|---|---|---|
| `EIDNARA_LOG_LEVEL` unset, which is `debug` (the plugins' log; `packages/opencode-plugin/src/shared/logger.ts`) | none; the README names the logs' place and no level (`grep -c EIDNARA_LOG_LEVEL README.md` prints 0; DECISIONS names the variable once, in D124) | `warn` or `off`: 0 bytes of log against 316,349 (OpenCode) and 229,552 (Pi) for the day, 1,696 and 1,154 lines; turn times inside the default's range; the log held none of the day's stated values | the product reads a setting that the README does not name; costs disk alone |
| the sorting of statements as standing or remark (no key: DECISIONS D2) | D2: "it averaged 0.95 calls and about 0.002 USD per fed session"; D1: "+4.0 points (95% interval +2.2 to +5.9)" | the day: 0 calls at the default, 1 at a budget of 500. The day that fills the block: 96 calls, one a new statement once the block is three quarters full | not contradicted: another arrival of statements; the scripted model cannot answer the call (budget finding) |
| the list of changed documents in the memory block (no key: D19) | D19: "followed 0.726 against the reference's 0.587" | not exercised: the day commits no document | has its figure |
| Pi's list of named files in the memory block (no key; README: "In a Pi session working in the project's root, the daemon also records the project files that a user message named") | none found, and no word why OpenCode has none | Pi: 7 files, 1,572 bytes of a block of 2,607; at a budget of 2000 the list holds 1 file, at 500 none. OpenCode: none | on in one harness alone; cost and could not earn |
| the user-profile block's budget of 4,000 tokens (`DEFAULT_USER_PROFILE_BUDGET_TOKENS`, `crates/daemon/src/config.rs`: "No configuration key sets it") | none found | no `<user-profile>` block in any request of the 144 runs; the collection that would fill it is off with no key ("No configuration key sets it, so collection stays off") | a size for a block that nothing fills |
| the instruction that each of the product's own calls carries (no key) | none for a summary call: the README prices the extraction ("about 0.05 USD per user turn") and the sorting | a summarizer call carries 72,689 bytes of its own instruction (73,999 to 74,226 as sent), about four fifths of each such call of the day; a capture call 11,045 bytes (11,140 to 11,564 as sent), nine tenths of it (`day.ts --dump`) | the fixed price of each fold and of each typed message; no figure for the fold |
| the tool mode's `--deadline-ms` 5,000 and `--scan-bound` 131,072 | none in the four documents; the contract states both | not run by me; the seats h09, h10, h47 and h100 timed a Find at the bound | no figure in a document |

**Two defaults that are off, with the largest figures the documents hold** (not run by me):

| Default | The documents' figure |
|---|---|
| `memory.pasted_text.enabled` false | D16: "The key on answered 0.874 against 0.708 at the default context budget ... the largest held-out gain the campaign measured. The default stays off by this entry's reason", which is the user's consent to a word-for-word copy |
| `memory.statement_reading.enabled` false | D11: "with the readings off ... (mean 0.738); with them on ... (mean 0.662)", by a rule written before the result was read |

So the two keys with an on-against-off figure of their own are both off: one for a loss and one in spite of a gain. Every key that is on has either the product's whole figure, taken in Pi, or none.
