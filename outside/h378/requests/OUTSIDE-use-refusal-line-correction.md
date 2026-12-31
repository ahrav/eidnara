OUTSIDE use: correction to the refusal's line, and the terminal's own screens (result table, part 5)

## What I need

Nothing. This is an outside seat's correction of a finding of its own, for the lead, with the rows of the result table that the drawn terminal gave. It narrows `OUTSIDE-use-refusal-line-is-not-read` and one row each of `OUTSIDE-use-table-2` and `OUTSIDE-use-table-4`.

## What I have

Seat h378 (use, usability; O5.3). Build: `origin/main` at `7230f256684e4a1f01f15a846439f82458538857` by the README's Install steps, OpenCode 1.19.6, x86_64, scripted provider. New in these walks: OpenCode's terminal itself, `opencode attach <server> --dir <project> -s <session>` at a pseudo terminal of 150 columns and 50 rows, driven with keys and read as text (`walk/walk-k.ts`, two runs, `records/walk-k`, `walk-k-run2`; `walk/walk-k2.ts`, one run, `records/walk-k2`; the pseudo terminal is after seat h351's `walk-oc7.ts`).

### What I said, and what the terminal shows

In `OUTSIDE-use-refusal-line-is-not-read` I wrote that behind `Reject` OpenCode "asks 'Reject permission' / 'Tell OpenCode what to do differently' and takes a typed line", with the words taken from the binary's strings and the refusal posted as a client can post it (`{"reply":"reject","message":"..."}`). I had not drawn the screen. Drawn, it is so only for a subagent's call:

| whose call is refused | the screen at the question | the keys | the screen behind `Reject` | OpenCode's tool part | what memory holds |
|---|---|---|---|---|---|
| the agent's, in the person's own session (2 of 2 runs) | `△ Permission required` / `# Shell command` / `$ rm -f package-lock.json` / `Allow once  Allow always  Reject` / `ctrl+f fullscreen  ⇆ select  enter confirm` | Right, Right, Enter | the question is gone; no line is asked for | `The user rejected permission to use this specific tool call.` | the line that the person types next goes out as an ordinary message, and the list has it: `block: User stated: Always keep the platypus-1014 lockfile.` |
| a subagent's (`task` to `general`), asked in the same terminal (1 run) | the same, under `General Task — Tidy the project` | Right, Right, Enter, the line, Enter | `△ Reject permission` / `Tell OpenCode what to do differently` / `enter confirm  esc cancel` | in the subagent's session: `The user rejected permission to use this specific tool call with the following feedback: Always keep the platypus-1014 lockfile.` | 0 occurrences in the requests of the reader of memory; the list: "has no memory to list" |

**So the finding is narrower than I filed it.** At the terminal of OpenCode 1.19.6 a person in their own session is offered no line at a refused permission, types the instruction as a message, and memory reads it: there the README's line 14 is not contradicted, and the case does not arise. The typed line exists at the terminal for a subagent's refused call. There it is the person's instruction, it is a failed call's text in the subagent's session, and it is read for memory nowhere; the README does not say that words typed for a subagent are not read (the wire document says it of the `question` tool's answers). Walks D and G gave the main session a refusal with a line through `POST /permission/<id>/reply`, a road that the server has and that this terminal does not take; whether OpenCode's app or another client takes it I did not establish. Their figures (0 in memory, an `A:`/`TC:` line in the fold's transcript, dropped by `eidnara_reduce`) hold for such a client.

What this changes in the tables: in part 2, "The sentences of the documents", the first row should read: true of the `question` tool in 8 of 8 typed answers; of a line typed at a permission question, not reachable in the person's own session at the terminal, and not read where it is reachable (a subagent's call, 1 run). In part 2's cases, 2 and 4 stand for a client that sends the line and are not the terminal's main session. In part 2's limits, "the terminal was not drawn" no longer holds for the question and the permission question. My count of contradicted README sentences goes from one to none that a person at the terminal meets in their own session; the imprecise one (`show`'s "message") stands.

### The answer box, as the terminal draws it (walk K, 2 of 2 runs)

The screen when the agent asks: `→ Asked 1 question` / `What should I do before a merge?` / `1. Nothing` `Merge as it is` / `2. Ask` `Ask each time` / `3. Type your own answer` / `↑↓ select  enter submit  esc dismiss`. The keys Down, Down, Enter open the line `Type your own answer`; the typed sentence and Enter answer the question (0 questions open behind the keys; the part's `metadata.answers` is `[["Always rebase onto the wallaby-1013 branch first."]]`). Behind it the transcript shows `# Questions` / `What should I do before a merge?` / `Always rebase onto the wallaby-1013 branch first.` So the road of findings 1 to 3 is the terminal's own: three keys and a typed line.

### The drop, as the terminal draws it (walk K, 3 of 3 runs)

The agent then calls `eidnara_reduce` with the answer's tag, and eight turns under pressure follow, with the terminal attached throughout.

| what | run 1 | run 2 | run 3, with Eidnara's terminal plugin (`records/walk-k-tui`) |
|---|---|---|---|
| the tool's answer to the agent | `§17§ Queued: drop §10§. User text is not eligible for a drop.` | the same | the same |
| what the terminal draws of the call | `⚙ eidnara_reduce [drop=10]` | the same | the same |
| the turn at which the answer is out of the request | 7 | 7 | 7 |
| occurrences of "dropp", "Queued" and "Pending" on the screen in those eight turns | 0 ("dropp" alone was counted in this run) | 0 | 0 |
| occurrences of "Eidnara" on the screen in those eight turns | 0 | 0 | 0 |
| notices (toasts) of the session | 0 | 0 | 0 |

The person sees a tool call with a number in it. Nothing on the screen says that §10§ is their answer, that it is queued to leave, or that it has left; the transcript above goes on showing the answer. This is the person's side of `OUTSIDE-use-answer-dropped-as-tool-output`, now from a drawn screen and no longer from the server's events alone.

### Limits

Three runs of walk K (the third with the terminal plugin) and one of K2. The screen was read as the text that the pseudo terminal received, with its control sequences taken out, so words that the terminal overdraws in place can stand in it twice or with a letter missing (`Reject perission` in one screen); I quote the lines that read whole. In runs 1 and 2 the terminal had no plugin of Eidnara's. In run 3 it had Eidnara's terminal plugin, by the entry that `eidnara setup --harness opencode` writes into `tui.jsonc` (the `file://` URL of the installed `@eidnara/opencode`): at the attach its sidebar drew `Eidnara  v0.1.0` / `HistorySummarizer  unknown` / `HistorySegments  unknown` / `Memory` / `Memories  unknown`, and in the eight turns of the drop the screen drew none of the words above. What the sidebar's figures showed turn by turn I did not read out.
