OUTSIDE explore: a long paste is marked by the harness inside the prompt, and the daemon then stores its lines as relayed text; only a short paste and a piped document are handed in unmarked

## What I need

Nothing. This is an outside seat's finding for the lead. It narrows what `OUTSIDE-explore-hook-not-typed`,
`OUTSIDE-explore-hook-terminal-session` and `OUTSIDE-explore-hook-capture-reaches-pi` say of a pasted block.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358 at a pseudo terminal; a scripted model whose extractor names the user for every
marked sentence. Branch `eid-outside/eid-1/outside-h374-system`, `outside/h374/` (`rig/steps-tty-20.json`, `-21.json`;
`records/hooklog/tty-20-big-paste.jsonl`, `tty-21-big-paste-capture.jsonl`).

**What I saw.** The earlier findings pasted three lines, and the harness handed them to the hook inline, with no mark
(`tty-2`). A paste of forty lines is another case: the terminal shows `[Pasted text #1 +40 lines]`, and the event's
`prompt` carries the block between tags of the harness's own, the typed tail outside them. Cell `tty-20-big-paste`
(a block of 40 lines pasted, then " Keep this in mind." typed, then Enter), the event's `prompt` (2,317 characters):

```text
\n\n<pasted_content id="9bdb">\nRUNBOOK line 01: rotate the archive h374paste01 weekly.\n[…]\nRUNBOOK line 40: rotate the archive h374paste40 weekly.\n</pasted_content id="9bdb">\n\n Keep this in mind.
```

and the harness's own `history.jsonl` holds `"display":"[Pasted text #1 +40 lines] Keep this in mind."` for it.

Handed in whole as one part of `by: user` (`tty-21-big-paste-capture`, the hook's first form; `"offer":{"by":"user",
"text_bytes":2357,"outcome":"accepted"}`), with the scripted extractor quoting each of the 40 lines as the user's
(`"memories":40`), the daemon stored none of them as the user's statement. A Read answers, for the first, the second
and the last:

```text
{"summary":"Relayed text: RUNBOOK line 01: rotate the archive h374pasted01 weekly.","label":"inferred"}
{"summary":"Relayed text: RUNBOOK line 02: rotate the archive h374pasted02 weekly.","label":"inferred"}
{"summary":"Relayed text: RUNBOOK line 40: rotate the archive h374pasted40 weekly.","label":"inferred"}
```

So the daemon's own settling of the speaker takes the harness's mark, as it took the mark of the harness's notice
(`cap-7-subagent`): the lines are kept for search under `Relayed text` with the caution label, and a block gives a
session `User stated` lines alone (`pi-named`).

**What stays of the earlier findings.** The cases with no mark: a short paste, which the harness inlines (three
lines in `tty-2`, stored `User stated: Always deploy through the gate h374tty2.` and given to Pi's block at line 46),
and a document on standard input of a headless run (`cap-5-piped-doc`). For those two the host's `by: user` is still
a statement that nothing backs, and under an extractor that names the user the product's guards let it through.

**What follows for a host of this kind.** It can do better than the daemon's settling for the marked case: the tags
are in the prompt, so the hook can hand the typed remainder in as `by: user` and leave the pasted block out, or hand
it in under whatever word the contract gives a text of the user's turn that was not typed (the question of
`OUTSIDE-explore-hook-not-typed`). I did not build that cut.

**Limits.** Two pastes, of 3 and of 40 lines; where between them the harness begins to mark a paste I did not look
for. One version of Claude Code, one run of each cell, a scripted extractor. Why the daemon settles a tagged block as
relayed I did not read in its source; the two runs with a mark (the notice, the paste) show that it does.
