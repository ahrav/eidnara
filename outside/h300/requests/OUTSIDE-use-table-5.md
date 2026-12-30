OUTSIDE use: table, part 5 (rows 82 and 83, added behind parts 1 to 4)

## What I need

Nothing. This is an outside seat's result table for the lead, filed in parts ahead of the result note.

## What I have

Seat h300 (use, usability), bet "do what it says": two more rows, in the form of parts 1 to 4 (build `origin/main` at `a611e993f0d3`; outcome letters: C cures; N cannot be followed as written; L costs the person something it does not name; O a second refusal; I names no act; - no sentence of its own). With these the table has 83 rows.

| # | where printed | sentence | what I typed | what I saw | outcome |
|---|---|---|---|---|---|
| 82 | Pi `/eidnara-wrapup`, summarizer's answer unusable | "## Eidnara Wrapup — Partial compacted 0 messages into 0 history_segments; validation: HistorySummarizer returned no usable history_segments.; takes effect on your next message Run /eidnara-wrapup again to continue." | `/eidnara-wrapup` again, 9 s later; again behind 48 s; again 9 s later | "## Eidnara Wrapup — Partial history_summarizer failure backoff active for 50983 ms Run /eidnara-wrapup again to continue."; behind the wait the first answer again; then the backoff answer again (2 model calls for 4 commands) | O (a circle: the advice done at once meets the wait that the failed try set, and the refusal repeats the advice; finding) |
| 83 | Pi `/eidnara-status` behind that failure | "⚠ HistorySummarizer: The last try to summarize this session failed. `amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` gave no summary that Eidnara could use: its answer did not pass the check, or the provider ended it, as a content filter does. Eidnara tries again by itself. Or choose another model with `eidnara setup`." | — (not followed to its end: the scripted model answers every model alike) | — | I |
