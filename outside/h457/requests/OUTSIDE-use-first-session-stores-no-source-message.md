OUTSIDE use: with source capture on, messages typed while the daemon was starting were stored as no source, and the memories made of them cite nothing

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h457 (use, usability; statement O3.5). Build: the default branch at `a0b06f5f818c57633a6afdde93d02b7b5226b084`, installed by the README's Install block on x86_64; Pi 1.10.0; a scripted model on this host in a provider's place. Person `p1`: `eidnara setup --harness pi`, then `"source_capture": {"enabled": true}` written into the user file, then the first Pi session of that HOME, which started the daemon. Transcript: `~/research/outside/h457/rec/p1.transcript` (p01 to p04, p43) and `rec/p1-sessions/talk-a.jsonl`, on the branch `eid-outside/eid-1/outside-h457-usability` under `outside/h457/rec/`. One run.

**The README's sentence.** "`source_capture.enabled` stores the text of your messages, the results of tools and the project documents for later lookups".

**What I did.** Session talk-a in the project `shop`, three typed messages: "Hello.", "In this project we always run the linter with the qvx01zed profile before a merge.", "In this project we always run the formatter with the qvx02zed profile before a merge." Pi told once, at the first message: "This request went out without the project's memory: Eidnara's daemon is not up yet." The two sentences were read for memory and became two memories (`/eidnara-memory-mark list`: `mem_a9822a8dd9fe5c56154568ce7dd93de1`, `mem_c89f8e3cff70cb070343792497e0be4e`; `/eidnara-status`: "Capture is on"). Then a second session, talk-b, in a second project typed "Hello." and the first sentence again.

**What I saw.**

- p04, `scan.sh "$DATA" ... <SHA-256 of the second sentence>`: `43f28d2e0274d24cf308090a10c61588f93f4ac5454fa62fd6388a3a6ae4e3ba	none`. No file under `eidnara/context/kernel/artifacts/objects/` holds the second sentence as it was typed; `qvx02zed` stands in 2 files there, the memory's text ("User stated: ...") and the memory's record.
- The two memories' records, read as files (`objects/94/7270e2...2632` and `objects/e2/dc64bd...46be`): `"citation":"descriptor_not_found"`, `"session":"01a2cd24-9cbb-74de-a8b9-b356e324ddcf"`, `"speaker":"user"`. The record of the same sentence's memory from the second session (`objects/a8/c4c701...9eb9`): `"citation":"cited"`, `"citation_evidence":["srcev:271206dc..."]`.
- p43, the Kernel's evidence rows: the typed first sentence has 1 row (the second session's); `Hello.` has 4 rows, for the sessions talk-b, talk-c, talk-d and talk-e, and none for talk-a.
- On the second person (`p2`), where a session that typed nothing had started the daemon first (q01), the next session's three messages each had a row (q08).

So the first session of the installation stored 0 of its 3 typed messages as sources, all three typed within a second of its start, while every later session stored each of its messages, and nothing told the person that a message was not kept as a source (the notice speaks of the project's memory alone). Its memories were committed with the miss reason `descriptor_not_found`, which is the answer that the contract gives a publish behind a sweep; here no sweep had run.

**Why it matters for the statement O3.5.** The evidence contract's first part rests on a citation. A memory that commits uncited has no captured message that an erase, a session's delete or an expiry could end with it or keep for it, and no later lookup finds the typed text. The person cannot see the difference: both memories are listed alike, and the tool mode serves both without a label.

**Where it stands in the code.** I did not find the cause. The miss reason is the one that the standing test `cited_capture_evidence_survives_expiry_and_refuses_retirement` and ticket #2025's group 1 (b) name for a publish behind a sweep; the capture's own path is `crates/daemon/src/source_capture.rs`. The timing suggests the session's first request, which went out before the daemon was up.

**What I would change.** A message that is typed before the daemon is up is stored as a source once it is (it is read for memory then), or Pi's notice at that message says that it is not kept as a source; and `/eidnara-status` says for a session whether its messages are stored as sources.

**Limits.** One run, one harness, the first session of a fresh HOME. The scripted model answers at once, so the session's three messages were typed within about one second of its opening (17:27:38 to 17:27:39 UTC) and all went out while the daemon was starting: a person who types at a person's speed would lose the first message alone, or none. I did not repeat it with a wait between the messages, with a slow start or with OpenCode.

**A control that narrows it (person `p3`, added 18:23 UTC; `p3.transcript`, t01 and t02).** A third fresh HOME, the same setup, the first session again the one that starts the daemon: "Hello." typed at once (Pi told the same notice, "Eidnara's daemon is not up yet"), then a sentence that became a memory 20 s later and one that no memory came of 40 s later. The evidence rows then: `Hello.` 1 row, the two later messages 1 row each, all `ended=live`; the memory's record reads `"citation":"cited"`. So a message that is typed before the daemon is up is stored as a source at a later request of its session, and the three messages of `p1`'s first session stayed unstored because that session made no request after its first second. The case is therefore narrower than the title's first run suggests: a session whose every message goes out before the daemon is up and that ends without a further request, as a one-shot run (`pi -p`) behind a stopped daemon or on a fresh machine would. For such a session 0 of 3 messages were stored and 2 of 2 memories commit with `descriptor_not_found`; for a session that goes on, 3 of 3 were stored.
