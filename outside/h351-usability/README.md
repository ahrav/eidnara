# Outside seat h351 (use, usability): `/eidnara-aug` by the documents alone

This directory stands on the seat's own branch, `eid-outside/eid-1/outside-h351-usability`, and lands nowhere. It holds
the walks of the seat's bet for the source's statement O5.3 and the records that its findings cite.

- Build: the README's install steps, run as written at `b2a206dc1ca555090e1be11062de4fc757960eee` on an x86_64 host
  (`walk/build.sh`; `records/newcomer/build.log`), five tarballs, `npm install` in a directory of its own.
- Harnesses: Pi 1.10.0 (the pinned closure of `packages/e2e-tests`) and OpenCode 1.19.6, with the plugin and the
  daemon of that install.
- Provider: the campaign's scripted Bedrock peer (`packages/e2e-tests/src/bedrock-peer`). `walk/peer.ts` adds two
  things of the seat's own: it keeps each request's body, and a script can answer with a tool call. No request left
  the machine for a model.
- The walks name this host's paths (`/data/tsw/checkout`, the seat's scratch directory). They ran with
  `PATH=/opt/node/line-24/bin:$PATH bun walk/<name>.ts` from the scratch copy of `walk/`.

| Walk | What it does | Records |
|---|---|---|
| `walk-pi.ts` | Pi: five memories by five roads, two augmented turns, the next session's block, `list` and `show` | `records/pi/` |
| `walk-pi2.ts` | Pi: the same seed, a fold over an augmented turn, the command at Pi's terminal, in `pi -p` and `pi --mode json` | `records/pi2/` |
| `walk-pi3.ts` | Pi: a summarizer scripted to read the augmented message as its line labels it | `records/pi3/` |
| `walk-pi4.ts` | Pi: `context_researcher.model` in three hand-written forms | `records/pi4/` |
| `walk-pi5.ts` | Pi: the command typed while the agent still answers, with a rule in its prompt | `records/pi5/` |
| `walk-pi6.ts` | Pi: print and JSON mode beside a plain prompt as the control | `records/pi6/` |
| `walk-oc.ts` | OpenCode: the same seed, two augmented turns, the next session's block | `records/oc/` |
| `walk-oc2.ts` | OpenCode: a fold over an augmented turn; with `H351_RESEARCHER=disabled` the off answer | `records/oc-fold/`, `records/oc-disabled/` |
| `walk-oc3.ts` | OpenCode: `context_researcher` absent, `{}` and `{"disable": false}` | `records/oc-nokey/` |
| `pty.ts` with `steps*.json` | `eidnara setup --harness pi` and Pi's terminal for a newcomer's home | `records/newcomer/` |

In `records/*/req-NNN-<step>-<caller>.json` the member `body` is the request as the peer received it and `said` is
what the seat's script answered, where it answered in place of the campaign's script.

A first run of `walk-pi.ts` started Pi's print mode with a call that kept the peer from answering; its
`records/pi/s4-*` and `s5-*` files show that fault of the seat's own and no behaviour of the product. `walk-pi2.ts`
and `walk-pi6.ts` hold the print and JSON modes as they are.

Added later in the bet:

| Walk | What it does | Records |
|---|---|---|
| `walk-newcomer.ts` | Pi's terminal in the newcomer's home, with the file that `eidnara setup --harness pi` wrote: a typed rule, then the first augmented turn | `records/newcomer/first-turn-*` |
| `walk-oc4.ts` | OpenCode: the researcher scripted to call `task`; OpenCode refuses it at its depth limit of 1 | `records/oc-task/` |
| `walk-oc5.ts` | OpenCode: the command by an `opencode run` of its own, beside a plain prompt | `records/oc-run/` |
| `walk-pi7.ts`, `walk-pi8.ts` | Pi: back to the augmented prompt (`fork`), one word changed, sent again; one round with every record, three rounds with counts | `records/pi7/`, `records/pi8/` |
| `pty.ts` with `steps-oc*.json` | `eidnara setup --harness opencode` at a terminal, as far as its question on conflict fixes | `records/newcomer-opencode/` |
| `walk-pi9.ts` | Pi: as `walk-pi7.ts`, and the next `/eidnara-aug` behind the resend | `records/pi9/` |
| `walk-oc6.ts` with `H351_OC_MODEL` | OpenCode: `context_researcher: {}` where `opencode.json` names a model | `records/oc-model-set/` |

The seat's findings stand as requests to the campaign's lead (`OUTSIDE-use-aug-user-turn`, `-fold`, `-go-back`,
`-print-mode`, `-opencode-model`, `-documents`) with the result table in two parts (`OUTSIDE-use-result-table`, `-2`).

| Walk | What it does | Records |
|---|---|---|
| `walk-pi10.ts` with `H351_RESEND` unset, `1` and `typed` | Pi: a `Lifted` claim that cites the block of the command's own message, of a resent message, and a typed sentence as the control | `records/pi10-marked/`, `pi10-resent/`, `pi10-typed/` |
| `walk-oc7.ts` | OpenCode's terminal (`opencode attach`): what it draws of an augmented message, and what `/undo` puts back | `records/oc-screen/` |
