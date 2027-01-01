OUTSIDE use: behind memory's return, an archive's restore, a daemon's start and a version's return, the first Find names the pair of a record that was deleted meanwhile (7 of 7 cells); the deletion is the host's to owe, and of an operator's surfaces the daemon's log alone says that the cause ended

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h536 (use, ergonomics), for the last clause of the source's statement O4.5 ("deleted content stays absent once the integration is enabled again"). Build and rig as in `OUTSIDE-use-late-retire`: the default branch at `309d646ecdf9702a415cdeee5d98edc3dca507e3`, a release build behind the README's Install block (the eight locked inputs from the release `eidnara-2026.12.29`), host x86_64, source `host_references` through `eidnara-host gateway`, one record `docs/plan-7@7` with the fields `["harbor plan","team north"]`, query `harbor`, no model.

**What I did.** In each cell the host hands the record in while everything is on (`refer` order 1 -> `written`), the integration is then off in one way, the host's record is deleted meanwhile and the host sends its `retire`, the integration comes back, and a reader's Find arrives before the host's next try. The host does what the row `denied` and the section "Records the host owns" say.

| Cell | How it was off | The `retire` meanwhile | First Find behind the return | Then |
| --- | --- | --- | --- | --- |
| M1 | `{ "memory": { "enabled": false } }` in the user's file; a binding made while off | `denied`; on a later binding, still off, `denied` | `[{"source":"host_references","key":"docs/plan-7","revision":7}]`, `complete`, `stale` | `retire` -> `written`; Find -> `[]` |
| M3 | the same; the binding made while off runs on after memory is on again | `denied`; three more on that binding after the return: `denied`, `denied`, `denied` | on that binding `[]`, `complete`, `stale`; on a new binding the pair | `retire` on the new binding -> `written` |
| M4 | `{ "enabled": false }`, the README's "Turning Eidnara off" | `denied`; a `refer` of a new record `denied` too | the pair | `retire` -> `written`; the owed `refer` -> `written` |
| TM1 | a `refer` under deadline_ms 2 answered `unavailable` (it had taken effect), then memory off | the same `refer` again -> `denied`; `retire` -> `denied` | the pair, of a hand-in that the host was told `unavailable` and then `denied` | `refer` -> `written`; `retire` -> `written` |
| A1 | `eidnara-host workspace archive --workspace <id> --operator op-1` | `denied` on the binding made before the archive and on one made under it | the pair, on the binding made before the archive | `retire` -> `written` |
| R2 | `eidnara-host stop`; the daemon down | `unavailable`, and the gateway exits 1; a new Bind -> `daemon_unreachable` | the pair | `retire` -> `written` |
| V1 | the host binds under version 1 (Bind's answer lists no `host_references`) | `denied`; a Find of the source reports `denied` | the pair, under version 2 again | `retire` -> `written` |

In 7 of 7 cells the gateway's first answer behind the return names the pair of a record that no longer exists, with `complete` and `stale`. The reader is kept from it by the host's own fetch alone, which the contract asks for ("A host shows a reader no result of a `reference` source before its own fetch of the record has passed for that reader"). The store ends level in 7 of 7 and no act took effect twice. No sentence of the contract is contradicted: it says at "When memory is off, and the deadline" that "a record whose `retire` was denied can be found and read there until the host sends the `retire` again". So for `host_references` the clause of O4.5 is met at the reader and not at the gateway's answer, and it rests on a list that the host keeps.

**What each surface said while it was off (M1, word for word).**

- Bind's answer: equal in every member but `request_id` and `handle` to the one made while memory was on; its capabilities list `{"source":"host_references","operations":["find","write"],"retention":"reference"}` both times.
- The write's answer: `{"request_id":"w-5","outcome":"denied"}`.
- The gateway's log: `{"event":"answered","request_id":"w-5","outcome":"denied","form":"retire","duration_us":120,"wait_us":15}`.
- `eidnara-host status`: `"state":"running","reason":"healthy"`, with no member on memory.
- The daemon's log, `<data root>/.eidnara-coordination/eidnara.log`: `2027-01-01T11:18:49Z daemon: the user's configuration file /data/tsw/tmp/h536.GxtyE5/c/config/eidnara/eidnara.jsonc was read whole and turns memory off`, and at the return `... was read whole and leaves memory on`.
- The archive's own commands (A1): `the workspace is archived; its memory is kept and its people are served as with memory off, but a mark of theirs is refused as well; workspace restore ends it`, and at the return `the workspace is open again; the memory that it holds is served as before the archive`.

One `retire` was `denied` for five causes in cell D1 (Bind's `operations` without `write`; the source ended by an `end`; a binding made while memory was off; a binding of version 1; an archived workspace): five answers `{"outcome":"denied"}` and five log lines of one shape, `{"event":"answered","request_id":…,"outcome":"denied","form":"retire","duration_us":…,"wait_us":…}`. The host knows three of the five from its own Bind and its own `end`; the row `denied` (one table cell of 2,968 characters, line 1321) asks a different act for the other two ("is still owed ... when it learns of the end in another way or at times of its own choosing"). The outside seat h506 prototyped a `cause` on that log line at 05:56 UTC today (`eid-outside/eid-1/outside-h506-ergonomics`); at this tip the line has none.

**Two things a host's engineer would not expect from the word "off".**

- M2: a gateway bound before the switch keeps its memory for its life, as Bind's section says. A `refer` sent on it while the user's file turns memory off is answered `written` and is found there; a gateway bound meanwhile answers `denied` and finds nothing. A host that keeps one gateway for days never meets the user's switch.
- M3: the other way round, a gateway bound while memory was off stays `denied` after the return (3 of 3). The row's "on a later binding" means a new gateway process, and nothing in an answer says that the present one will never take the write.

**Where it stands.** `crates/portable-gateway/src/write.rs` lines 176 to 179 (`memory_is_on`, asked ahead of every write, answers `denied` for a `refer` and a `retire` alike); `docs/portable-contract.md` lines 1130 to 1144 and the rows at 1321 and 1322; README lines 1476 to 1479, the one paragraph of the README on a host's references, which speaks of a store "put back from an earlier copy or made anew" and of no switch, archive or stop.

**What I would change, smallest first.**

1. One sentence in the README's paragraph at line 1476, for the operator: "A `retire` that a host sent while memory was off, while the workspace was archived or while no daemon ran was not taken; behind the return a Find names that record again until the host has sent the `retire` once more, so keep the host that owes it running across the return." It tells the person who turns the switch what the return brings back; today the restore says "served as before the archive" and the switch says nothing.
2. In the row `denied`, behind "when it learns of the end in another way": the ways that a build of the default branch gives, namely the daemon's log line above for the switch and `eidnara-host workspace show` for an archive, and that a binding made while memory was off never takes the write (M3).
3. Not small, and the lead's to rule: whether a `retire` of `host_references` should be taken on a binding that reaches no memory because the user's file turns memory off. It adds no text and takes one out, and with it M1, M3, M4 and TM1 would read "absent" at the gateway's answer. Under an archive it would change what a restore brings back, so A1 stays as it is; R2 and V1 cannot be helped by the provider. I built none of it.

**What these runs do not show.** One run a cell. A workspace that no statement maps, so no project's own file was tried. The daemon's log line for the switch is the build's of this checkout; the pinned build of release 1 serves no references.
