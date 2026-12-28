OUTSIDE use: Pi says "The oldest message has waited 31 days; after seven it is not kept", and it is kept

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h187 (use, ergonomics), host x86_64, build of the default branch's tip `33c196b29` (daemon: the tree's `direct_host_fixture` of that commit; harness: real Pi 1.10.0 in RPC mode with the built `@eidnara/pi` extension; models: the e2e package's scripted peers on loopback; my proxy stood before the first start). No clock of the machine was changed: the ages are the queue's `created_at_ms` set back in stopped copies of the Memory Store (`~/research/outside/tools/age.ts`).

**The kind.** A typed message that waits for capture is the one kind, of the eight I walked, for which the product states a time. It states it in four places, and the four do not say the same thing:

| place | its words on this build |
|---|---|
| README, "What a fresh install does" (l.545-550) | "captured turns wait in the queue, where a later turn can drop one that waited over seven days, and over 30 days where that turn is in another project or in the other harness. So what you typed lies unread in your own store for up to that long, and longer where no turn follows" and "the seven days hold again only once it was in use for an hour" |
| `/eidnara-status`, no summarizer model named | "4 messages wait to be read for memory, the oldest since Dec 28, 2026, 10:17 AM. A long one counts as several. Memory extraction waits for a summarizer model. Messages that wait can expire after seven days; memories already saved are unaffected." |
| Pi's unasked notice (a warning at the open of a session, once per process, from four days on) | "Eidnara cannot make memories of what you say yet, because no model is set for that. The oldest message has waited 5 days; after seven it is not kept. If you want no memories, set memory.auto_capture to false in eidnara.jsonc. To have them, run `eidnara setup` and answer `Choose a summarizer model`." |
| the answer of `/eidnara-memory-mark drop-waiting` | "Capture makes no memory of them, also when a session of theirs is opened again within 30 days." |

The status gives a date and no day on which the message goes; the notice gives a count of days and a flat rule; the README gives the rule with its conditions.

**Run 1: a fresh install's state (no summarizer model named, in the harness's file or the daemon's).** Two messages typed in Pi (`h187unreadpi000`, `h187unreadpi001`); they wait unread (`attempts=0`). Stopped copies with the queue's stamps set back 5, 21 and 31 days; on each the daemon was started, a new Pi session of the same project was opened and one message typed. What Pi showed unasked, word for word:

```
5 days:  [warning] Eidnara cannot make memories of what you say yet, because no model is set for that. The oldest message has waited 5 days; after seven it is not kept. ...
21 days: [warning] ... The oldest message has waited 21 days; after seven it is not kept. ...
31 days: [warning] ... The oldest message has waited 31 days; after seven it is not kept. ...
```

and `/eidnara-status` in the same sessions: "6 messages wait to be read for memory, the oldest since Dec 7, 2026, 10:17 AM. ... Messages that wait can expire after seven days" (21 days) and "the oldest since Nov 27, 2026, 10:17 AM" (31 days). The store at that moment, behind the restart and behind that later turn of the same project and harness (`~/research/outside/evidence/unread-t01.scan.txt`):

```
== r14 (21 days)
pi|user|Name every scratch file of the zorv relay with the prefix h187unreadpi000_|0|||2026-12-07 10:17:58
pi|user|The brindle console listens on port 7001 under the name h187unreadpi001.|0|||2026-12-07 10:18:03
== r15 (31 days)
pi|user|Name every scratch file of the zorv relay with the prefix h187unreadpi000_|0|||2026-11-27 10:17:58
pi|user|The brindle console listens on port 7001 under the name h187unreadpi001.|0|||2026-11-27 10:18:03
```

So one sentence of the product tells the person that a message has waited 31 days and that after seven it is not kept, while the message stands in `memory_capture_jobs.text` and the status counts it.

**Run 1, the hour.** 61 minutes 40 seconds after that first later turn, in the same daemon's life (11:20:47 UTC), a second Pi session of the project typed two messages.

- 5 days (`r13`): nothing was dropped, as it should be; the notice came again with "5 days".
- 21 days (`r14`) and 31 days (`r15`): the session was first told "The oldest message has waited 21 days; after seven it is not kept." and, behind its first typed message, "Eidnara gave up on 4 messages or parts of long ones: saving memories from them failed nine times, or they waited for more than seven days. Capture saved no memory from them. Run `eidnara setup` to choose the model that reads them." The daemon's log: "memory-store: 4 captured turns waited more than seven days for extraction; their text is dropped". The four rows read `text=''`, `last_error='source_expired'`. `/eidnara-status` then: "6 messages wait to be read for memory, the oldest since Dec 28, 2026, 10:19 AM".
- The raw scan for the two typed sentences (`~/research/outside/evidence/r14-hour.scan.txt`, `r15-hour.scan.txt`): 2 copies in `store.db` while the daemon ran (the file's pages from before the drop; the write-ahead log had not been written back), 0 in the copy stopped by the daemon's own shutdown. With no summarizer model Eidnara stores no message of the session elsewhere (`tags`: 0 rows), so here the drop does take the text out, and the tip gets right what its log says. It does so at the first turn that follows another by 60 to 120 minutes in one daemon's life, and at no other moment: not at the daemon's start, not at the open of a session, not at the first turn behind a start.

**Run 2: a model is named and gives no answer (the README's second case), and the hour.** The fill's four waiting messages (`h187waitpi000`, `001` typed in Pi; `h187waitoc000`, `001` typed in OpenCode), on copies set back 21 days (`r3`) and 31 days (`r4`). On each the daemon was started and a new Pi session of the same project typed one message (09:52:37 UTC).

- Behind the restart and that first later turn: nothing was dropped at 21 days or at 31. `/eidnara-status`: "6 messages wait to be read for memory, the oldest since Dec 7, 2026, 9:44 AM" (`r3`), "the oldest since Nov 27, 2026, 9:44 AM" (`r4`). All eight queue rows of each root held their text. The first enqueue after a store's open only notes the time; the README's "can drop" covers it, the notice's "is not kept" does not.
- 61 minutes 40 seconds later, in the same daemon's life, a second Pi session of the project typed two messages (10:54:17 UTC). The daemon's log: "memory-store: 4 captured turns waited more than seven days for extraction; their text is dropped" (`r3`) and "8 captured turns ..." (`r4`). The rows: at 21 days the four of Pi read `text=''`, `last_error='source_expired'`, and the four of OpenCode keep their text (the other harness: 30 days); at 31 days all eight are emptied. The next Pi session that I opened on `r4` was told, unasked: "Eidnara gave up on 8 messages or parts of long ones: saving memories from them failed nine times, or they waited for more than seven days. 4 of 8 waited thirty days in another project or for the other harness. What still waits there is read once you open that project in that harness and send a message. Capture saved no memory from them. Run `eidnara setup` to choose the model that reads them." (A model was named in that session, and nothing "still waits there": the four of OpenCode had just been emptied.)
- The stopped copies behind that drop (`~/research/outside/evidence/r3-hour.scan.txt`, `r4-hour.scan.txt`): each of the four typed sentences stands in one live row of `tags.source_bytes`, the session's stored messages, at 21 and at 31 days:

```
r4, stopped:  h187waitpi000: jobs=0 tags=1 raw=1   h187waitpi001: jobs=0 tags=1 raw=1
              h187waitoc000: jobs=0 tags=1 raw=1   h187waitoc001: jobs=0 tags=1 raw=1
r3, stopped:  h187waitpi000: jobs=0 tags=1 raw=1   h187waitoc000: jobs=1 tags=1 raw=2   (and the same for 001)
```

So where Eidnara manages the context window, "what you typed lies unread in your own store for up to that long" holds for the queue's copy alone. The same words stay in the store as the session's messages for as long as the session's rows do: on Pi until the store is removed, on OpenCode until the session is deleted.

**What a person can count on, from these runs.** Of the three sentences the product shows, only the README's matches the store, and it takes all of its conditions to do so. A person who reads the notice or the status expects the text gone on the eighth day. It is gone from the queue only once two typed turns of that project and harness lie 60 to 120 minutes apart in one life of the daemon (and 30 days, not seven, where the turns are of another project or the other harness); and where Eidnara manages the context window the same sentence then still stands among the session's stored messages. Counts: 3 of 3 roots past seven days with no summarizer model (`r14`, `r15` and a third 31-day copy, `r17`) were told "has waited N days; after seven it is not kept" while the message stood in the queue; 5 of 5 roots past seven days (`r3`, `r4`, `r14`, `r15`, `r17`) kept every waiting row behind a restart and a first later turn (28 rows); behind the hour 20 of 24 old rows were emptied (the four of OpenCode at 21 days stay for their 30); and each of the 6 typed sentences whose rows were emptied in the two roots with a summarizer (2 in `r3`, 4 in `r4`) still stood in one row of `tags`.

**Where it stands in the code.** The notice is `noticeUnreadText`, `packages/opencode-plugin/src/shared/memory-capture.ts:331-359` (the text at l.355); the status sentence is `WAITING_MESSAGES_EXPIRE` (l.225) in the same file, whose own comment gives the true rule ("at a later turn of its own project and harness ... A turn elsewhere clears it after thirty"). The rule is in `crates/memory-store/src/memory_capture.rs`: the prune runs only inside an enqueue (`claim_capture_prune`, l.676; called from `enqueue_memory_capture_fragment`, l.795), never on the first enqueue after the store opens, only where the enqueue before it lies 60 to 120 minutes back (`CAPTURE_PRUNE_INTERVAL_MS`, l.86; `CAPTURE_EXPIRY_MAX_STEP_MS`, l.90), and the seven days count only where the queue was asked for work over a stretch at least an hour old (`own_unprepared_max_age_ms`, l.748); else 30 days.

`docs/DECISIONS.md` D108 records the rule with its hour and says "README says both numbers"; under its known limits it names that the hour begins anew behind each start of the daemon. The notice and the status were not brought along with it.

**What I would change.** The notice and the status should say what the store does, in the README's own terms: for example "The oldest message has waited 21 days. Eidnara drops what has waited more than seven days once it has been in use here for an hour" and, at 30 days, that a turn anywhere drops it. Or the product should do what the notice says and drop, at the open of a session, what has waited more than seven days. The status line could carry the day itself in place of the date alone.

**OpenCode says the same sentence (added 12:00 UTC).** The same fill typed in OpenCode 1.19.6 with no summarizer model named (`r19`), the queue's stamps set back 21 days (`r20`), the daemon started, a new OpenCode session of the project with one typed message (11:26:57 UTC). No terminal was connected to the server, so the notice went to the plugin's log, as the README says it does: "[2026-12-28T11:26:58.326Z] [eidnara] Eidnara cannot make memories of what you say yet, because no model is set for that. The oldest message has waited 21 days; after seven it is not kept. ..." `/eidnara-status` there: "6 messages wait to be read for memory, the oldest since Dec 7, 2026, 11:26 AM. ... Messages that wait can expire after seven days". Both typed messages stood in `memory_capture_jobs.text` behind that turn (`~/research/outside/evidence/r20-opencode-plugin-log.txt`).

Behind a second OpenCode turn 60 minutes 11 seconds later in the same daemon's life (12:27:08 UTC) the four old rows were emptied (`source_expired`; the daemon's log: "4 captured turns waited more than seven days for extraction; their text is dropped"), the plugin's log held "Eidnara gave up on 4 messages or parts of long ones ...", and the stopped copy held 0 raw copies of the two sentences (`evidence/r20-hour.scan.txt`).

**What the step's budget cut.** Two runs were under way when the campaign's clock gave the step's end as 12:32 UTC, and I ended them unfinished: a 31-day copy (`r17`) whose second turn was to come 2 hours 5 minutes behind the first, where the code (`CAPTURE_EXPIRY_MAX_STEP_MS`, l.90) drops nothing and the daemon logs "the clock moved N minutes since the last prune of captured turns; this one expires none" (not run: a person who types once in the morning and once in the afternoon would, by that code, never have a waiting message dropped); and a 31-day copy with `memory.auto_capture: false` in the session's file (`r21`), where `/eidnara-status` said "4 messages wait to be read for memory, the oldest since Nov 27, 2026, 10:17 AM" and its second turn was not typed.

**What this leaves unestablished.** One project, two messages a harness; Pi through its RPC mode and OpenCode through its server, not their terminals; the fixture host and not the installed daemon; ages by stamps set back in a stopped copy.
