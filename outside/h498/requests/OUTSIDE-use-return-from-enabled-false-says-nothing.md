OUTSIDE use: the return from `"enabled": false` is told on no surface: what was typed while off is passed over without a word, in Pi and in OpenCode, while the return from capture alone is told

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h498 (use, usability; for the source's statement O4.5: each interruption leaves an explicit gap). Build: `origin/main` at `f8c23f1c8b2cf32543630809d4ba10b9f052c248`, installed by the README's Install block on x86_64, Pi 1.10.0 and OpenCode 1.19.6 over a scripted model on this host. Records: `~/research/outside/h498/rec/p1.transcript`, `rec/o1.transcript`, `rec/peer-p1/`, and the same on the branch `eid-outside/eid-1/outside-h498-usability` under `outside/h498/`.

**What a person meets.** The README's own road for an evening without Eidnara is "Turning Eidnara off", step 2: `"enabled": false`. The product keeps its word on that road: nothing typed while off was read into memory (3 of 3 sentences in Pi, 1 of 1 in OpenCode, 0 memories). But the gap itself is said nowhere. The person typed rules to an agent that answered each of them, turned Eidnara on again, and no surface says that those rules are not in memory.

Pi, person `p1` (labels of the transcript):

1. While off: "The on-call phone is qvx31zed." in a session from before (`a2-off`), and "The cache prefix is qvx41zed.", "The feature flag store is qvx42zed." in a new one (`e1-off`). While off the person also typed `/eidnara-status` to look: Pi has no such command then, so the line went to the model as a message, and the answer on the screen was the model's `Noted.` (`a2-off`: `{"role":"user","content":[{"type":"text","text":"/eidnara-status"}]…`).
2. On again by an edit of the file (`turn-on-by-edit`). `eidnara doctor --harness pi`: `Summary: PASS 8 / WARN 0 / FAIL 0`, and no line on the time that it was off.
3. The first session behind the return (`f1`): `"toldAtOpen":[]`. `/eidnara-status`: `**Memory:** Capture is on: Eidnara takes in what you say in this session for memory.`
4. The session from before, opened again (`a3`). Pi told one thing, word for word: `Eidnara's tools were off in this session and are on again: eidnara_search, eidnara_memory, eidnara_note, eidnara_reduce. To keep one off, open the session with `--tools -<name>` each time.` The capture request that followed offered `"Hello once more."` and its answer alone; the sentence with `qvx31zed` stands in the session's own text, which the model is sent, and in no memory.
5. The session born while off, opened again (`e2`): `"toldAtOpen":[]`; the capture request offered the new message alone. `/eidnara-memory-mark list --all` a little later (`m1`) lists 9 memories, none of `qvx31zed`, `qvx41zed`, `qvx42zed`.

OpenCode, person `o1` (`y1-off`, `y2-on`): "The thumbnail service is qvx96zed." typed while off; on again; the same session went on. `"toldAtOpen":[]`, `"toldInAll":[]` (no toast), `/eidnara-memory-mark list qvx96`: `No memory of …/work/shop has "qvx96".`

**The same return is told where capture alone was off.** In the same Pi, behind `"memory": { "auto_capture": false }` and its removal (`j1`), Pi said at the opening, word for word: `Eidnara takes what you say into memory again. It was off, and your configuration file (most likely /…/.config/eidnara/eidnara.jsonc) turns it off no longer. Capture passes over what you said while it was off. If you want it off, set memory.auto_capture to false in that file.` That sentence is the explicit gap that O4.5 asks for. It is missing on the road that the README names first.

**The documents say so, in one place.** README, Configuration: "Where Eidnara did not see it off, no notice tells of that", and "A harness that you start with `"enabled": false` counts the same way: once you take the line out, Eidnara reads from that change of your file on, and nothing that was said before it." "Turning Eidnara off" itself has "What you type while it is off is not read into memory when you turn Eidnara on again" and no word that nothing will say so. So no sentence is contradicted; the statement's "explicit gap" is not met on this road.

**Where it stands.** `packages/pi-plugin/src/index.ts`, line 761: with `enabled` off the plugin returns before it registers anything, so the daemon makes no look and keeps no mark. `crates/daemon/src/memory_capture/switch.rs` (`ReadFrom` and its `takes`, lines 73 to 95): without a mark, a message is passed over because it was said before the last change of the user's file (`changed_ms`); the module's own comment lists "a no that no look has met" under "What this cannot see". The notice is built in `packages/opencode-plugin/src/shared/memory-capture.ts`, line 1394, and is sent only behind a no that a look met.

**What I would change.** Where an offer of a session's messages passes over one or more of them for the file's last change alone, let the answer say how many, and let the harness tell it once a session in the words it already has: that N earlier messages of this session were said before the settings changed at that time and are not read for memory. That covers the return from `"enabled": false`, a harness started under a no, and "any other change of your file", which the README says counts the same way and which is as silent today. While off, one line on Pi's screen at the start would do as much for the moment itself: the plugin logs `plugin DISABLED via config (enabled: false) — skipping registration` to its file alone.

Counts: sentences typed while off: 4 (Pi 3, OpenCode 1). Read into memory behind the return: 0. Surfaces that named the gap: 0 of 7 looked at (the notices at three Pi openings and one OpenCode start, `/eidnara-status`, `eidnara doctor`, the list). The same return from capture alone: 1 notice.
