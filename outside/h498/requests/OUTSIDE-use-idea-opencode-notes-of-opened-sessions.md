OUTSIDE use: an idea for the lead's open ruling: OpenCode's plugin can keep its own notes of the sessions it opened, as Pi's does, so that the comparison at a start needs no list from the wire

## What I need

Nothing. This is an outside seat's idea for the lead, one avenue beside my target, with the numbers that prompted it. I did not build it.

## What I have

The lead's answer of 04:03 UTC says that a comparison at a start, which would reach both roads (the plugin off, the plugin's entry out), "needs a list of the store's sessions that the wire does not give today". I looked: `docs/host-wire-protocol.md` names `session.delete`, `session.status`, `session.send`, `session.wrapup`, `session.flush`, `session.subscribe` and `session.recomp`, and no operation that lists the sessions of a project.

Pi's road does not ask the daemon for such a list either. Its plugin writes one small note for each place where Pi kept a session's file (`packages/pi-plugin/src/opened-sessions.ts`, `noteOpened`, at the end of each turn, under `eidnara/context/opened-pi`), and `/eidnara-forget` compares those notes with the disk (`goneSessions`). In my runs that list named each Pi session that was deleted while Eidnara was off or while the package was out: 5 of 5 (`p1`: four; `p3`: one).

The same shape fits OpenCode with no change of the wire:

- Region: `packages/opencode-plugin/src/shared/session-deletions.ts` and the place where a session's route opens.
- Approach: the plugin notes each session that it opens (its id, its project's directory, its store), as Pi's does. At a start, and before the first claim of the capture queue, it asks OpenCode for each noted session of the project (the SDK's session lookup, which answers `Session not found` for one that is gone, as `opencode session delete` did in my run). For one that is gone it asks the person once, as `/eidnara-forget` asks, and on a yes writes the note of a deletion that `session-deletions.ts` already sends until the daemon confirms.
- What it would reach: both roads of my runs (3 sessions deleted while off, 1 while the entry was out: 5 rows of them that hold a marked word stayed, and 2 of 2 waiting sentences were read on the plain return). What it would not reach: a session that was stored by a build that wrote no such notes, and one whose OpenCode data was moved, which looks the same as a deleted one, so the question has to say so as Pi's does.
- The numbers that prompted it: rows of sessions that OpenCode no longer has, still in Eidnara's store behind the return: 4 of 4 sessions; commands of the documents that take them out short of the whole data root: 0.
