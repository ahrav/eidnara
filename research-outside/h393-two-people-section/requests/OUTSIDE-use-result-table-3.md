OUTSIDE use: result table, part 3: the fold, the notice at the open, and one control of the prototypes

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h393 (use, ergonomics; O2.3). Parts 1 and 2 are `OUTSIDE-use-result-table-1` and `OUTSIDE-use-result-table-2`. Same host (x86_64), same rig, the same two people under one login. The installed build in these rows is the seat's branch: `80d8ac18a3` for the fold, `b04bacf556` for the notice and the control.

### One more case in which O2.3 was not met

| # | arrangement | what one did to the other | count | documents |
|---|---|---|---|---|
| 6 | one store, no name, a Pi directory each, equal id, the first person's session folded (N0f) | his first message removed her folded history; her next request carried all of it again | 6 of 6 summaries removed; her next request 127,832 bytes against 3,511; 1 further fold; 0 of her words sent for him; notices 0 | S8 is silent on this case; request `OUTSIDE-use-equal-session-id-no-name-undoes-the-first-ones-fold`; seat h239 filed the effect on 29 December |

### A third prototype: the plugin says so at the open (commit `b04bacf556`)

The plugin's notes under `opened-pi` already name each Pi session file of an id. `otherFilesOf` (packages/pi-plugin/src/opened-sessions.ts) gives the files of the id that the same reader noted in the project and that are there; a `session_start` handler names the first one in a warning. It tells the person. It does not keep the two sessions apart.

Run N0g (one data home, no name, a Pi directory each, both `pi --session-id standup-notice`), word for word, on the second person's screen at the open, ahead of any message:

` Warning: Eidnara: another Pi session file in this folder has this session's id,`
` /data/tsw/tmp/h393.sltjlF/pi/mira/sessions/--data-tsw-tmp-h393.sltjlF-work-harbor--/2026-12-31T03-45-09-590Z_standup-notice.jsonl. Eidnara keeps a`
` session by its id, so the two are one session to it: each agent reads and writes the other's session notes, and a summary of one is undone by the`
` other. Start this session under another id.`

| open | tip (runs N0b, N0c, N0f) | with the notice (run N0g) |
|---|---|---|
| the second person's session of the equal id | 0 lines of any notice, 3 runs | the warning above, with the first one's file |
| the first person's session (no other file of the id yet) | 0 | 0 |
| a session of an id that Pi made | 0 | 0 |
| the first person's own session, opened again (the second typed nothing, so his Pi made no file) | not run | 0 |

Checks: two new tests in `eidnara-forget.test.ts` (the file's tests: 22 pass); `bun test` of `packages/pi-plugin`: 1765 pass, 0 fail; typecheck and lint clean. Each open once.

### One control of the prototypes

With no name set, on the build with the prototypes, a file that mira's message named was still listed in otto's next session (`docs/umberfall-runbook.md (the agent used it in 1 earlier session, ...)`): where nobody sets a name the list is the project's as before, as the section says of two such people that they are one user. One run.

### The branch

`eid-outside/eid-1/outside-h393-ergonomics`, cut from the default branch at `74b2e19ffc`: five prototype commits (`75f5df834f` the forget list, `8d09f10fbd` the README's four sentences, `629471a219` and `80d8ac18a3` the named file's scope, `b04bacf556` the notice) and the research files under `research-outside/h393-two-people-section/`. No pull request.
