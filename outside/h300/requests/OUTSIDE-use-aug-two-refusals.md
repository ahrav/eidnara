OUTSIDE use: /eidnara-aug refuses twice in the same words for two settings, and names one at a time

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer. One run of each step in RPC mode. The user's file is the one that `eidnara setup` writes when the person answers No to "Enable context_researcher for /eidnara-aug?" (the default): `"context_researcher": { "disable": true }`.

```
> /eidnara-aug which branch do we deploy from
/eidnara-aug: ContextResearcher is off, since `context_researcher.disable` is true in the settings it was started with. To use /eidnara-aug, change that in eidnara.jsonc and restart your harness.
```

I changed that (`"disable": false`) and started Pi again.

```
> /eidnara-aug which branch do we deploy from
/eidnara-aug: ContextResearcher is off, since no `context_researcher.model` is set in the settings it was started with. To use /eidnara-aug, change that in eidnara.jsonc and restart your harness.
```

I set `"model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"` (the sentence gives no form for the value) and started Pi a third time: "🔍 Preparing augmentation… 2-10s depending on your context_researcher provider.", the researcher's model was called once, and the prompt went out with its `<context_researcher-augmentation>` block.

So the advice cures at the third start, behind 2 edits and 2 restarts where 1 of each would do: the first refusal knew of one cause and the file had two. In Pi's print mode the same command prints nothing at all (the finding `OUTSIDE-use-print-mode-status.md`).

**Where.** `packages/opencode-plugin/src/config/agent-disable.ts` near line 21.

**What I would change.** The sentence that would have been true at the first refusal: "ContextResearcher is off: `context_researcher.disable` is true and no `context_researcher.model` is set. To use /eidnara-aug, set `disable` to false and `model` to a model of your harness's list in eidnara.jsonc, or run `eidnara setup` and answer yes to `Enable context_researcher`, then restart your harness."

Records: `~/research/outside/out/c6-06-disable.txt`, `c6-08-aug.txt`, `c6-09-aug2.txt`.
