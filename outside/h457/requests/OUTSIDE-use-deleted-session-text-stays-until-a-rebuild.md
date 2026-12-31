OUTSIDE use: with ranked search, what `/eidnara-forget` deleted of a Pi session stays on the disk until a rebuild that the section does not tell the person to make

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5, "deletion followed by a rebuild"). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64. Person `p1`: a HOME of its own, Pi 1.10.0 (`@earendil-works/pi-coding-agent`), `eidnara setup --harness pi`, `"source_capture": {"enabled": true}` in the user file, a scripted model in a provider's place (seat h303's rig, which answers as Amazon Bedrock behind a proxy on this host; no request left the machine), two projects `work/shop` and `work/depot`, ranked search set up with the repository's test-only admission records. Transcript: `~/research/outside/h457/rec/p1.transcript`, steps p02 to p29; the sessions' records `rec/p1-sessions/`; the screens of the two deletions `rec/pidelete-p1-c.screen.txt` and `rec/pidelete-p1-e.screen.txt`; all of it on the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/`.

**The README's sentences**, "Deleting what is stored of one Pi session", what it deletes: "Where source capture or memory review is turned on, the session's stored messages and outputs of tools go too, but for one that a memory cites. The file of such a text leaves the disk at one of the daemon's next maintenance passes, which run every 30 seconds, and with ranked search at the first passes behind the next rebuild of the search index. It stays for longer where another record has or cites the same text, and for as long as a memory review or a backup under way holds it."

**What I did.** A session in `shop` (talk-e) typed two messages: one that became a memory ("In this project we always run the release tag with the qvx05zed profile before a merge.") and one that no memory came of ("Please look at the tovrik file with me later today."). The scan before the delete (p16) found the second message whole in `eidnara/context/kernel/artifacts/objects/7f/2b07058a...5f0a` (the file's name is the SHA-256 of the message), 1 time in the Memory Store's `store.db` and 2 times in the search family's `search.sqlite-wal`. Then the session was deleted as the section words it: `/resume`, the session chosen, Ctrl+D, confirmed, then `/eidnara-forget` and `yes` (p17).

**What I saw.**

- The command's answer on the screen: "Eidnara: Deleted Session  Deleted: 1. /data/tsw/tmp/h457.uzp8jB/p1/.pi/agent/sessions/--data-tsw-tmp-h457.uzp8jB-p1-work-shop--/2026-12-31T17-32-29-918Z_01a2cd29-0f5d-7434-8984-53b3203da908.jsonl".
- p18, `scan.sh "$DATA" tovrik <the message's SHA-256>` at 5 s, 45 s, 90 s and 150 s behind that answer, the same four times: `tovrik` 1 time in `objects/7f/2b07...` and 4 times in `search-families/82ad4c46.../search/search.sqlite-wal`; the digest 4 times in `kernel.sqlite`, 16 in its log, 10 in the search file's log. `store.db` held it 0 times from the first scan on. Five maintenance passes had run.
- p19, `eidnara-host search status`, 150 s behind the answer: `"state":"current"`, `"cause":"Registration"`, `"rebuilds":{"completed":1,"recorded":1,"renewed":0}`: no rebuild had been made since the first build.
- p20, `eidnara-host search rebuild`, 3 min behind the answer: `{"attempt_id":"rebuild-search-projection-1","kind":"recorded","replayed":false}`; p21, status 1 s later: `current`, `rebuilds.completed` 2.
- p22, the scan 13 s behind the rebuild, and again at 40 s and 75 s: `tovrik	none`. The digest still 4 times in `kernel.sqlite`, 23 in its log, 2 in the new family's `search.sqlite-wal`.

So the sentence is right as worded: the text left at the first passes behind the next rebuild. What it leaves out is that the rebuild is the person's own act.

**Where the path stops.**

1. The section names no command. A person who has typed `yes` and read "Deleted: 1" has no next step in it, and the deleted message stays readable in two files with `grep -a`. The command stands in another section, for another case (an erase's `pending`). No sentence says when a rebuild comes by itself; on this build I saw one behind each start of the daemon (cause `CatchUpHoldLost`) and none otherwise. A person whose daemon stays up keeps the text for that long.
2. Nothing the person can read says that a rebuild is owed: `/eidnara-forget` answered the same words as on a standard installation, and `search status` reads `current` with `blocked: null` before and behind.
3. The control on a standard installation (person `p2`, the same build, source capture on, no admission records; `p2.transcript`, q04 to q07): a session with one message that no memory came of ("Please look at the snarvik file with me later today."), deleted the same way, the same answer "Deleted: 1". The scan 5 s, 45 s and 90 s behind the answer: `snarvik	none` each time (before the delete: 1 time in `objects/cd/bcf1edba...09a0`, 5 times in `store.db-wal`); the message's SHA-256 21 times in the Kernel's log. So the sentence's first half holds there within 5 s, and with ranked search the file stood through five passes and was gone 13 s behind one command.

**What held (for the statement O3.5).**

- The cited message of a deleted session: session talk-c (`shop`) was deleted the same way (p10, "Deleted: 1"); its two messages were each cited by a memory and both stayed, as the README says (p11). The erase of one of those memories by the README's road (p24: `pending` with `search_projection`, `search rebuild`, status `current`, `done`) ended the cited message with it: p25, `qvx04zed	none`; the message's SHA-256 4 times in `kernel.sqlite` and once in the rebuilt family's `search.sqlite-wal` (the request `OUTSIDE-use-digest-in-the-rebuilt-search-file-behind-done.md`). "Once the erase prints `done` it can no longer be read": met.
- Identical bytes under two grants, with citations on both sides: the same sentence typed in `shop` (talk-c) and in `depot` (talk-d) stood as one file, `objects/60/deea7f65...f2dd`, under two evidence rows. Behind the delete of `shop`'s session and the erase of `shop`'s memory to `done` (p26), the file, `depot`'s citation record and `depot`'s memory stood; `depot`'s Find and Read answered `content` (p28) and `shop`'s answered no result and `missing` (p29). Met.

**Where it stands in the code.** `crates/daemon/src/memory_reviewer/lifecycle.rs:31-35` (`ENDED_BY`: a session's retirement is asked of the collector again at each pass) and `:430-465` (`kernel_slice`); the search family's hold on what its snapshot holds is what a rebuild releases (`docs/search-projection.md`, "Rebuilds of a Current family"); README lines 1636 to 1640.

**What I would change.** Either the daemon records a rebuild itself behind a session's delete where a family holds one of its texts (as an erase's `pending` asks the person to), or the section says: "With ranked search, run `eidnara-host search rebuild` behind the answer; the text leaves the disk within a minute of it", and `/eidnara-forget` says so in its answer where a search family stands.

**Limits.** One run of each; one harness (Pi); the scripted model's extractor keeps a marked sentence whole; the waits were 150 s and 75 s, on an idle machine.

**Added 18:36 UTC: a second run (person `p4`, another HOME with ranked search set up; `p4.transcript`, u07 to u13).** A session with one message that no memory came of ("Please look at the vostrel file with me later today."), deleted the same way, the same answer "Deleted: 1. <file>". The scan 5 s, 60 s and 120 s behind the answer, the same three times: `vostrel` 1 time in its object, 3 times in the search family's `search.sqlite`, 5 in its log, 3 in the seed under `eidnara/lifecycle/generations/`. `eidnara-host search rebuild` (`{"attempt_id":"rebuild-search-projection-2","kind":"recorded","replayed":false}`); the scan 15 s later: `vostrel	none`. So 2 of 2 runs with ranked search kept the text until the person's rebuild, and 1 of 1 on a standard installation lost it within 5 s.
