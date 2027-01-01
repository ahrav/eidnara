OUTSIDE use: for OpenCode today, the documents' own commands keep the waiting text of a session deleted while off from the model, at the price of every waiting message of the project; its stored row stays

## What I need

Nothing. This is an outside seat's finding for the lead: a way that works today, for the sentences that the helper's page gives "Turning Eidnara off" and "Taking Eidnara out".

## What I have

Seat h498 (use, usability; O4.5). Same build and rig as `OUTSIDE-use-opencode-session-deleted-while-off-stays` (`origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, OpenCode 1.19.6, person `o1`). Records: `~/research/outside/h498/rec/o1.transcript`, labels `w1` to `w5-after`, and the branch `eid-outside/eid-1/outside-h498-usability` under `outside/h498/`.

In Pi the documents' way round is `memory.auto_capture` off, `/eidnara-forget`, `memory.auto_capture` on. OpenCode has no `/eidnara-forget`. The nearest that its documents give is `/eidnara-memory-mark drop-waiting` under the same switch. I walked it:

1. On, while the provider refused the capture call: `w1`, "The cold archive is qvx88zed." (session `ses_d308c27f8ffeCiIiDGYTTtTuBn`, to be deleted), and `w2`, "The hot cache is qvx89zed." (kept).
2. Off by `"enabled": false`; `opencode session delete ses_d308c27f8ffeCiIiDGYTTtTuBn`: `Session ses_d308c27f8ffeCiIiDGYTTtTuBn deleted`.
3. On again with `"auto_capture": false` inside `memory`, written in the same edit (`turn-on-with-capture-off-o1`). The first OpenCode (`w3-drop`): no capture request went out. `/eidnara-status`: `Automatic capture is off: it takes nothing from what you say in this session now. … 8 earlier messages are still stored for it, the oldest since Jan 1, 2027, 4:13 AM. … To drop them, run: /eidnara-memory-mark drop-waiting`.
4. `/eidnara-memory-mark drop-waiting` answered with a question and a line to type: `Drop 8 messages of this project in OpenCode ("…/o1/work/shop") that wait to be read for memory? … Nothing was dropped. To drop them, run: /eidnara-memory-mark drop-waiting up-to-47-b63e440a4db157ac --yes`. That line (`w4-drop-yes`): `Eidnara Memory: Dropped  8 messages of this project in OpenCode ("…/o1/work/shop") dropped. … Capture makes no memory of them, also when a session of theirs is opened again within 30 days.`
5. `auto_capture` taken out again, the next OpenCode (`w5-after`): the capture requests offered the new message alone; `/eidnara-memory-mark list qvx8`: `No memory of …/work/shop has "qvx8".`

Counts: the deleted session's waiting sentence sent to the model: 0 of 1 (against 1 of 1 on the plain way and 1 of 1 with the entry taken out). The price: the kept session's waiting sentence is dropped with it, 0 of 1 read, since the drop takes every waiting message of the project in that harness; a person who wants it has to say it again. What the way does not do: the deleted session's stored row stands as before (`tables-o1-qvx88zed`: `tags.source_bytes: 1 rows by session_id: ses_d308c27f8ffeCiIiDGYTTtTuBn=1`), and the drop's own answer still says "their words also stay in that session's stored history in Eidnara's store until you delete the session in OpenCode", which for this session no longer can be done.

Steps that it costs beside a plain return: two edits of the user's file, one OpenCode opened for the command, and the command typed twice (the question, then its line with `--yes`).

So the README can name, for OpenCode and for both roads (off, and the plugin's entry out): before the first OpenCode behind the return, write `"auto_capture": false`, drop what waits, and take the line out again; and that the row of the deleted session stays until the store is removed or the product learns to compare.
