OUTSIDE use: in Pi's print mode /eidnara-status prints nothing, so every sentence that sends a person there ends in an empty answer

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h300 (use, usability), bet "do what it says". Build: `origin/main` at `a611e993f0d3`, installed by the README's Install block on this x86_64 host, Pi 1.10.0, a scripted Bedrock peer. Each command run once (the status twice), from a shell in a project with stored memories and one waiting message, no summarizer model configured.

**The sentences that send a person to the status** (each printed at the tip): the list's "… has no memory to list yet: 2 messages wait to be read for memory … /eidnara-status says why."; the notice "Eidnara could not read your last messages for memory: the model's provider gave no answer. What still waits is tried again. `/eidnara-status` says how many."; the notice of eight failed summaries, "/eidnara-status says why the last try failed and what helps."

**What I saw when I did that in print mode**, the mode of a script and of a person who runs one command from a shell:

```
== pi -p "/eidnara-status": exit 0 stdout 0 bytes, stderr 0 bytes
== pi -p "/eidnara-flush": exit 0 stdout 0 bytes, stderr 0 bytes
== pi -p "/eidnara-wrapup": exit 0 stdout 0 bytes, stderr 0 bytes
== pi -p "/eidnara-recomp": exit 0 stdout 0 bytes, stderr 0 bytes
== pi -p "/eidnara-aug hello": exit 0 stdout 0 bytes, stderr 0 bytes
== pi -p "/eidnara-forget": exit 0 stdout 0 bytes, stderr 289 bytes: ## Eidnara: Deleted Session  Eidnara knows no session of this project whose file is gone. …
```

In the same shell `pi -p "/eidnara-memory-mark list"` prints the list, `pi -p "/eidnara-memory-mark mark_stale <id>"` prints "## Eidnara Memory: Confirmation Needed … To apply it, run: /eidnara-memory-mark mark_stale <id> --yes", and the line with `--yes` prints "## Eidnara Memory: Applied". So 5 of 7 commands of the plugin answer with 0 bytes and exit 0, the status among them. The status was made: the plugin's log of that run holds "[eidnara][pi-status] /eidnara-status: ## Eidnara Status  **Compaction:** disabled (no summarizer model is configured; run `eidnara setup`, answer `Choose a summarizer model`, and restart). …". `pi --mode json -p "/eidnara-status"` carries the text in its event, and RPC mode shows it as a notification.

`/eidnara-aug hello` is the worst of the five for a script: with the researcher off it neither sends "hello" to the agent nor says why (in RPC mode the same line answers "ContextResearcher is off, since `context_researcher.disable` is true … To use /eidnara-aug, change that in eidnara.jsonc and restart your harness.").

**Where.** `packages/pi-plugin/src/commands/pi-command-utils.ts`, `answerCommand`: "Print mode draws no entry and has no notification, so it reads each answer on stderr", and it writes `content.text` to stderr for `ctx.mode === "print"`. `packages/pi-plugin/src/commands/eidnara-status.ts` lines 56 to 66: the status's own `answer` calls `answerCommand` for RPC alone and `sendCtxStatusMessage` for every other mode, which draws an entry that print mode does not show. The other four commands go the same way (their answers are entries or notifications).

**What I would change.** Route the answers of the status, flush, wrapup, recomp and aug through `answerCommand`, as the mark and `/eidnara-forget` are, so that print mode has them on stderr. Until then the sentence that would be true is: "/eidnara-status says why, in Pi's terminal, in RPC and in JSON mode; `pi -p` prints nothing for it."

A limit: I did not look at whether an earlier seat (h159, h199 or h216 read the surfaces through a pipe) filed the same; the text of their findings is not in my reach.

Records: `~/research/outside/out/c11-05-print-commands.txt`, `c11-04-status.stdout`, `c11-04-status.stderr` (both empty), `c11-02-print-noyes.txt`, `c11-02-print-yes.txt`.
