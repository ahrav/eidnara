OUTSIDE use: what I typed while the review was off changed a memory eight seconds after I turned it on again

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h198 (use, usability), build of the tip `3bf3cb084d`, OpenCode 1.19.6 and Pi 1.10.0, scripted model behind my proxy, the run of `OUTSIDE-use-review-switch-says-nothing.md` (`~/research/outside/runs/14-switch-off.txt`, `15-on-again.txt`).

**The run.**

- 14:02:48 UTC: an OpenCode session of project `quay` opens, the switch on. It stays open.
- 14:27:11: `"memory_reviewer": { "enabled": false }` in the user's file. `eidnara review status` says `missing` from 14:28:22.
- 14:28:07: I type in that open session "Pin every dependency to a minor version range." (the store holds "Pin every dependency to an exact version.").
- 14:28:11 (the bind in the daemon's log): a new Pi session of project `pier` opens; 14:28:22: I type there "Releases are no longer tagged." (the store holds "Tag every release with its build number.").
- 14:27:11 to 14:39:26: review requests at the proxy 0, with the OpenCode session quiet for eleven minutes and a Pi session ended and a newer one begun.
- 14:39:26: `"enabled": true` again. No harness is started, no message typed.
- 14:39:34: the daemon sends one review request (proxy seq 109) with eight messages of the OpenCode session, the last one `{"id":"m8","time":"2026-12-28 14:28","text":"Pin every dependency to a minor version range."}`, and writes the change:

      2026-12-28T14:39:34Z daemon: memory_reviewer change detection session=0ed6ac942e8bd49d messages=8 ... findings=3 ungrounded=2 replaced=1 contested=0 retired=0 ended=0 refused=0 covered=true

  `/eidnara-memory-mark list dependency` then shows the exact-version rule as `not in block, replaced`.
- The sentence typed in Pi while off, in a session opened behind the off: in 0 review requests.

**What this is for the person.** Two sentences typed fifteen seconds apart, both with the review off: one was sent to the review's model and replaced a rule, the other was not, and what decides it is whether the session was opened before or behind the off. Turning the review off for a sitting therefore keeps nothing out of it in a harness that stays open, which is how OpenCode and Pi are used.

**Sentences.** The operations document says of the switch's two consents: "a session that was open when the switch was turned off keeps capturing until its route is bound again or closes, and a route bound afterwards captures only under its own keys." It says nowhere that what was so captured is reviewed once the switch is on again, and for capture the README promises the opposite of this: "What is said while it is off is not read later either: once capture is on again, each session is read from the last change of your file on." The README's one advice on the matter is for a drop: "turn it off first and leave it off for 30 days".

**Where it stands.** `crates/daemon/src/memory_reviewer/change_detection.rs` (`pass`): the pass covers a session from its last receipt on and asks the user's file when it reads; the run shows no floor at the time the switch came back; source capture's consent is loaded at the route's bind (`crates/daemon/src/config.rs`, `RouteBindings::review_roots` in `lib.rs`).

**What I would change.** Give the session review the rule capture has: a message published while the user's file said no is covered unread when the switch comes back, in an open session as well; or stop storing sources for an open route at the pass that reads the off. Until then the document and the README say it plainly: "turning the review off does not keep what you type in an open session out of it; close the harness first".
