OUTSIDE use: the same for an OpenCode session deleted while the plugin's entry is out of `opencode.json` ("Taking Eidnara out" and a later install), which a note written by the switched-off plugin cannot reach; and the deletion during a mismatched daemon is applied as it should be

## What I need

Nothing. This is an outside seat's finding for the lead. It bears on the helper's work that the lead's answer of 03:52 UTC names (the plugin writes the note of a deletion while it is off).

## What I have

Seat h498 (use, usability; O4.5). Same build and rig as in `OUTSIDE-use-opencode-session-deleted-while-off-stays` (`origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, OpenCode 1.19.6, person `o1`; records in `~/research/outside/h498/rec/o1.transcript` and `rec/peer-o1/t2-back.jsonl`).

**A second road to the same state, on which no plugin is loaded at all.** The README's "Taking Eidnara out", step 3: "For OpenCode, delete the entry that names `@eidnara/opencode` in `opencode.json(c)`", and step 4: "A later install finds what Eidnara stored and uses it again". Between the two a person deletes a session in OpenCode. No plugin hears it, switched off or not, so a note that the switched-off plugin writes does not exist on this road.

What I did (labels of the transcript):

1. On. `t1`, while the provider refused the capture call: "The invoice queue is qvx98zed." (it waits). Session `ses_d3099316fffetecAy75Nwd1CzL`.
2. `eidnara daemon stop`; the entry taken out (`take-the-plugin-entry-out`): `opencode.json` holds `$schema` and `model` alone.
3. `opencode session delete ses_d3099316fffetecAy75Nwd1CzL` (`oc-delete-t1-while-out`): `Session ses_d3099316fffetecAy75Nwd1CzL deleted`.
4. The entry put back as setup had written it (`put-the-plugin-entry-back`), and the first OpenCode (`t2-back`). Ahead of the typed "Hello." (03:59:22.294) the model's peer logged:

```
03:59:21.680 memory_capture  offered: user "The invoice queue is qvx98zed."   reply names it as one rule
03:59:22.294 conversation    <project-memory> holds … qvx98zed
```

5. Eidnara's Memory Store behind it (`tables-o1-98`, on a copy of `store.db`): `tags.source_bytes: 1 rows by session_id: ses_d3099316fffetecAy75Nwd1CzL=1`. The deleted session's row stands, and its waiting sentence is a memory: 1 of 1.

So the cure that reaches both roads is the comparison at a start (the store's sessions of the project against those that OpenCode still has, with the person asked as `/eidnara-forget` asks), or the drain held back for a session that OpenCode no longer has; the note alone cures the road over `"enabled": false`.

**A control that came out right: a mismatched version and a deletion together.** Person `o2` (`rec/o2.transcript`): the release `eidnara-2026.12.29` installed from the five tarballs of its GitHub release (sums checked by its `SHA256SUMS`), one memory (`qvx85zed`) and one waiting sentence (`qvx86zed`, session `ses_d309b045bffeu88mcFuskeeYNP`); then the tip's tarballs installed by the README's update steps without its step 3, so that the release's daemon still ran. OpenCode with the tip's plugin said at `/eidnara-status`: `Session status is unavailable: The daemon that runs is not confirmed as this install's. It can be from before an upgrade. Close every harness. …`, and one toast: `Eidnara memory capture: Capture incomplete. Some facts are not confirmed saved. See Eidnara logs.` In that state both sessions were deleted with `opencode session delete`; two notes stood under `eidnara/context/deletions`. Behind `eidnara daemon stop` and the next OpenCode: 0 rows of the two sessions in `store.db` (`tables-o2-qvx86zed`: `total rows that hold qvx86zed: 0`), behind the deletion the waiting sentence went to the model 0 times (`rec/peer-o2/m3-mismatch.jsonl`, `m4.jsonl` and `m5.jsonl`: no capture request holds it), the one memory stands once, and the notes are gone. Here a mismatched version and a source deletion left no duplicate effect and the deleted content stayed absent.
