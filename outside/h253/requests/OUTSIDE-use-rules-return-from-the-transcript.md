OUTSIDE use: a rule typed while Eidnara is out of the harness is stored once it is back, and a rule deleted with the whole store returns by itself

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h253 (use, ergonomics), x86_64, build of `origin/main` at `41b0d4e7b56d7a339232f9f8d60012d9511bbec8`, Pi 1.12.0 and OpenCode 1.19.6, a scripted model whose extractor names every sentence with a made-up word as a rule. Persons p4 (Pi) and o4 (OpenCode), one run each. No code changed. Rig `rig/outrule.ts`, `rig/wiped.ts`, `rig/wiped2.ts`; records `out/outrule-*.json`, `out/wiped*-*.json`.

Eidnara offers for memory what the harness's transcript holds of the last 48 hours (`packages/opencode-plugin/src/shared/memory-capture.ts` line 119, `CAPTURE_MAX_AGE_MS = 48 * 60 * 60 * 1000`), back to the last change of the user file. Taking the plugin out, or deleting the store, changes no user file. So:

**Run 1: typed while Eidnara was out.** A session with Eidnara on; the plugin taken out (`pi remove`; the two entries deleted in OpenCode); the session opened again and one rule typed, "In this project we always run the leak scan with the zarquon77 profile before a merge."; Eidnara put back by the README's steps (`pi install`, `doctor --force`, `setup`; for OpenCode `setup`). Setup said "eidnara.jsonc holds your answers already and stays as it is", and the file's time did not move. Then the same session opened and "One more step." typed.

- Pi: 1 capture request, with the rule in it; `/eidnara-memory-mark list zarquon77`: "block: User stated: In this project we always run the leak scan with the zarquon77 profile before…"; the next new session's first request had it in the memory block.
- OpenCode: the same three.
- The control, `"enabled": false` in the user file in the place of taking it out (zarquon78), then `true`: 0 captures with the rule and "No memory of … has "zarquon78"", in both harnesses. That is what the README promises for the switch ("What you type while it is off is not read into memory when you turn Eidnara on again").

A person reads that sentence at the head of the chapter whose next section is "Taking Eidnara out". That section says of a later install only that it "finds what Eidnara stored and uses it again". The more thorough way of being without Eidnara keeps less out of memory than the switch.

**Run 2: deleted with everything.** A rule typed with Eidnara on and stored (zarquon79). Then README "Removing what Eidnara stored": `eidnara daemon stop`, `status` says `stopped (not_running)`, the four places deleted, the settings left ("The settings are apart"). A new session: "has no memory to list". Then the old session opened and "One more step." typed: 1 capture request with the rule, the list shows the memory again under the same id as before the delete (Pi `mem_bcee2e7e01ce824006f590c096e043b1`, OpenCode `mem_94b2c09a6c033124378b5822b0da1799`), and the next new session was given it. 2 of 2 harnesses. The section says "There is no way back" and "While the plugin is on, the next session begins to store again"; it does not say that an old session brings back what was just deleted.

**Where it does not happen.** With the user file changed after the rule was typed, the same delete held (`out/wiped-p4.json`, `out/wiped-o4.json`: 0 of 2 returned), and so it did for the persons who also deleted the settings and ran setup anew (p3, o3: 0 of the 10 rules that the old session holds were offered again).

**What I would change.** The documents alone. In "Removing what Eidnara stored": to keep what you delete from being read again, change your user file behind the delete (saving it anew with `memory.auto_capture` off and on is enough by the rule in "Configuration"), or do not go on within 48 hours with a session from before. In "Taking Eidnara out" step 4: what you typed in the last 48 hours while Eidnara was out is read when you go on with that session, unless you change the file before you put it back. README lines 1379 to 1381 and 1614 to 1616 say it for two narrower cases already.

**Limits.** One run a cell. The scripted extractor always names the sentence; a real model can leave it. Whether a mere save without a changed value counts as a change was not run: the control changed a value.
