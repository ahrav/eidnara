OUTSIDE explore: behind #2234 the command ledger still answers one workspace's tool call from another's: A was told "Saved session note #5.", the number of B's deleted note, and A's note was not stored

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h287 (explore, system), host x86_64, build `tip` = default branch at 205b64e83 (it holds #2234), release; the same on the draft of #2269 at e0b02f8f9. Seat h265 reported the replay of one folder's command in another at dd127a156, which is before #2234 (`outside/h265-twin/results/p1-ledger-replay.txt` on its branch, and its prototype "a session's replayable commands end with the session"). This is the same fault met again in the frame walk on the tip, so that it is known to stand behind #2234, and with what it does to the answer to A.

What I saw (walk o1, step write; nothing of B is called). B's Pi session `gone` had written a note (`Saved session note #5.`) and B had then deleted that session (`{"deleted_rows":14,"ok":true}`); the note's row left. A then opened a Pi session of its own, in its own folder, under the id `gone`, and its first tool call wrote a note. The scripted sessions number their calls, so A's call carried the call id `call-gone-1`, as B's had:

```
A's session gone, the note call:        "Saved session note #5."
notes at the snapshot behind the step:   1 to 4 (B's), 6, 7, 8 (A's sessions acme-day-1, the OpenCode one, acme-day-2): no row 5, no note of A's session gone
changefeed, domain notes:                5|insert|gone|<B's folder>, 5|tombstone|gone|<B's folder>, then 6, 7, 8: no insert for A's call
facade_mutation_ledger at that snapshot: gone|eidnara_note|write|call-gone-1|{"content":[{"text":"Saved session note #5.","type":"text"}],"isError":false}|1798577638393
                                         (written in B's session, 205 s before A's; A's call added no row)
```

So A's own session was answered from B's row: it was told that a note is saved under a number that was B's, and nothing of A's was stored. With call ids of its own the same session of A is answered `Saved session note #6.` and the row stands (`results/f1-deleted-session-id.txt`).

Where it stands: the ledger's key is `(identity_scope, tool, action, command_id)` with the session id as `identity_scope` and no folder in it (`facade_mutation_ledger` in the Memory Store, `crates/memory-store/src/lib.rs`), and B's `session.delete` leaves B's rows there. #2234 keeps a session id from opening another folder's session; it did not put the folder into this key, and here B's session no longer existed.

What I would change: the folder (the project's digest) in the ledger's key, and the ledger's rows of a session ended by its delete, which is h265's prototype. What a pass leaves unestablished: the two sessions must agree in their id and in a call id; my scripted sessions do by construction (`call-<session>-<n>`), OpenCode's scripted calls too (`toolu_scripted_3` in two sessions here, under two session ids), and a harness that draws its call ids at random meets it only where a transcript is sent again under another folder. One walk on each build.
