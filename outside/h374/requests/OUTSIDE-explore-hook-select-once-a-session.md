OUTSIDE explore: what the hook's selection adds to a session's requests over ten turns, and the same with each record printed once a session

## What I need

Nothing. This is an outside seat's finding for the lead, and row 70 of its result table. It adds a cost to the finding
`OUTSIDE-explore-hook-select`.

## What I have

Seat h374 (explore, system; O5.2), host x86_64. Build: the head of `eid/eid-1/2167-gateway-serves-capture`
(`cd8a1ac191`); Claude Code 2.1.358, headless; a scripted model. Branch `eid-outside/eid-1/outside-h374-system`,
`outside/h374/` (`rig/hook.ts`, the switch `H374_SELECT_ONCE`; `records/hooklog/sel-10-each.jsonl`,
`sel-10-once.jsonl`; the requests' byte counts in `records/peer-logs-cited.tar.gz`).

**What I saw.** What a hook prints at a submit stays in the harness's history and is sent again with every later
request of the session. A selection that is made anew for each message therefore adds its block once a turn, also
where it is the same records. The hook keeps the keys that it gave a session (it needs them to give the records again
behind a fold), so it can leave out a record that the session already holds at the same revision.

**The run.** One session of ten turns, `claude -p` and nine times `claude -p --continue`, each message "Please push my
change to the branch h374main, turn N.", selection alone (`H374_SELECT=1`, limit 8), on the store of about 380
records; then the same with `H374_SELECT_ONCE=1`.

| Arm | Hook's standard output, turns 1 to 10, in bytes | Request to the model, turns 1 to 10, in bytes | Memory blocks in the tenth request |
| --- | --- | --- | --- |
| a block at every submit (`sel-10-each`) | 631 nine times, then 1,502 | 51,084 rising by 845 a turn to 57,844, then 59,566 | 10 |
| each record once a session (`sel-10-once`) | 631, then 0 eight times, then 1,114 | 51,084 rising by 147 a turn to 52,260, then 53,591 | 2 |

The tenth message's query holds the term `10`, which further records share, so both arms print more there; the second
arm prints only the records that are new to the session. At the tenth turn the request is 5,975 bytes smaller with
each record printed once, a tenth of the whole request and seven tenths of what the session had grown by since its
first turn.

**What I would change.** In a reference host for a hook: print a selected record once a session and again behind a
fold (`OUTSIDE-explore-hook-fold`), not at every submit. A record that is corrected meanwhile has another revision and
is printed anew; one that is erased stays in the history until the harness folds it, which the hook cannot change.

**Limits.** One run of each arm, one session length, one message repeated; byte counts are of the scripted model's
received request bodies. A real session's messages differ, so the share that repeats is smaller than here.
