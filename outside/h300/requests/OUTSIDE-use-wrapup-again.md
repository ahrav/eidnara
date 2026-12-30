OUTSIDE use: "Run /eidnara-wrapup again to continue." meets the backoff of the try before and answers with the same sentence

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0 in RPC mode, a scripted Bedrock peer whose summarizer answer holds no segment (`<output><history_segments></history_segments>…`), as a model's unusable answer does. Two sessions of 14 typed messages each; 6 runs of the command in all.

**The circle**, with the time of each answer:

```
01:48:14 > /eidnara-wrapup
## Eidnara Wrapup — Partial
compacted 0 messages into 0 history_segments; validation: HistorySummarizer returned no usable history_segments.; takes effect on your next message Run /eidnara-wrapup again to continue.

01:48:23 > /eidnara-wrapup                       (what the sentence says, 9 s later)
## Eidnara Wrapup — Partial
history_summarizer failure backoff active for 50983 ms Run /eidnara-wrapup again to continue.

(48 s of waiting, which no sentence asked for)
01:49:20 > /eidnara-wrapup
## Eidnara Wrapup — Partial
compacted 0 messages into 0 history_segments; validation: HistorySummarizer returned no usable history_segments.; takes effect on your next message Run /eidnara-wrapup again to continue.

01:49:30 > /eidnara-wrapup
## Eidnara Wrapup — Partial
history_summarizer failure backoff active for 50983 ms Run /eidnara-wrapup again to continue.
```

The scripted provider's log holds 2 summarizer requests for the 4 commands: the second and the fourth command reached no model. So the advice, followed at once, is refused by the wait that the failure before it set, and the refusal gives the same advice; a person can go round as long as they type faster than once a minute. What helps is to wait about a minute, and the sentence says that in milliseconds and with no verb. Whether the next try then succeeds is the model's matter; here it could not.

The status of the same session does better: "⚠ HistorySummarizer: The last try to summarize this session failed. `amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0` gave no summary that Eidnara could use: its answer did not pass the check, or the provider ended it, as a content filter does. Eidnara tries again by itself. Or choose another model with `eidnara setup`." (I did not follow that one to its end: the scripted model answers every model alike.)

Beside the circle, the first answer runs four things together with no stop between them: "…no usable history_segments.; takes effect on your next message Run /eidnara-wrapup again to continue." Nothing took effect, since 0 messages were compacted.

**Where.** `packages/opencode-plugin/src/hooks/context/command-handler.ts` near line 288 (the retryable stop: "… Run /eidnara-wrapup again to continue.") and Pi's `packages/pi-plugin/src/commands/daemon-session-routes.ts` near line 82; the detail is the daemon's text.

**What I would change.** The sentences that would have been true. First answer: "No messages were compacted: the summarizer's answer had no usable segment. Eidnara waits a minute before it asks the model again; run /eidnara-wrapup after that, or see /eidnara-status for why." Second answer: "The summarizer failed 9 s ago, and Eidnara asks it again in 51 s. Nothing was sent. Run /eidnara-wrapup after that."

Records: `~/research/outside/out/c15-08-wrap.txt`, `c15-09-wrap2.txt`, the sessions' events `wrap.jsonl` and `wrap2.jsonl` in `records.tar.gz`, and the peer's log `c15-wrap2.jsonl`.
