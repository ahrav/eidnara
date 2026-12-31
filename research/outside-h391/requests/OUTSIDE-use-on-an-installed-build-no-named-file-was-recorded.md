OUTSIDE use: on an installed build no named file was recorded: the list needs a summarizer model that is called at its provider's own address, and the README's sentence names neither

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h391 (use, usability; for the source's statement O3.2). This is the one part of the walk in which I sat wholly in a person's seat: an installation made by the README's steps from the default branch's tip `74b2e19ffc` on this host (x86_64): `bun install --frozen-lockfile`, `cargo build --release -p daemon --bin eidnara-host --locked` (1 min 49 s), `bun run --cwd packages/shm-native build:native`, `bun run build`, `bun run inputs:fetch`, `bun run payload:release` (payload-manifest digest `5d9ae90a40d1…`), five `npm pack`, the README's `package.json` in a directory of its own, `npm install`. Pi 1.10.0 in RPC mode loaded the installed `@eidnara/pi` and nothing else; no file named a daemon, so the plugin started the installed daemon itself under the seat's own home and data root ("Daemon status: running (healthy)" within five seconds of the first Pi's start, both runs). The model was the seat's scripted one at an address of this host, and every other address was closed to Pi and to the daemon by a proxy at a port where nothing listens. The README's `pi install`, `eidnara doctor --harness pi --force` and `eidnara setup --harness pi` were not run (setup needs a terminal): the rig writes Pi's settings and the user file.

    cd packages/e2e-tests
    TMPDIR=<a scratch directory> H391_INSTALLED=<the install directory> H391_NO_SUMMARIZER=1 H391_NAME=installed-no-summarizer bun test ../../research/outside-h391/rig/smoke.test.ts --timeout 600000

**What I did.** The smallest walk: in a first session "Please look at docs/guide.md and tell me what it covers.", the agent's `read docs/guide.md` (its result was the file's text), a second message, three seconds, the session closed; then a new session with "What should I know before I start?".

**What I saw** (`records/installed-no-summarizer/`, `records/installed-moved-address/`, the second without `H391_NO_SUMMARIZER`; in each the store held 0 records of a named file behind the first session, `recorded.json`), in two states of the user file:

| The user file | What the person was told | Named files given to the second session | `/eidnara-status`, its part on memory |
| --- | --- | --- | --- |
| no summarizer model named (what `eidnara doctor` writes: "The file it writes names no setting") | nothing in the first session | 0 of 1; no block | "**Memory:** Memory extraction waits for a summarizer model. Run `eidnara setup` and answer `Choose a summarizer model`. Restart for a new session. A message that waits can be dropped once it has waited more than seven days […]" |
| `history_summarizer.model` named, and Pi's `models.json` sends that provider's calls to the seat's address | two notices at the first message of each session (below) | 0 of 1; no block | "Memories: 0" |

The two notices, word for word: "For its model calls, Eidnara's daemon runs Pi 1.10.0, 1.11.0 or 1.12.0 under Node.js 24.24.0 alone and has no copy, so it cannot fold history or sort memories for this session. This installation brings none (the entrypoint is not the pinned node_modules/@earendil-works/pi-coding-agent/dist/bundle/cli.js). Run `eidnara setup --harness pi`, which can fetch both. […]" and "Your configuration sends the calls to anthropic to 127.0.0.1:41159, and Eidnara's daemon does not use that address, so this session saves no memories by itself. In `eidnara setup --harness pi` answer `No summarizer`, and Pi compacts by itself unless you turned that off in its own settings. Or name only models of providers that you call at their own address, which get the text."

On the repository's fixture daemon, where a session's consent to capture stands as the repository's own end-to-end tests have it, the same walk gave the line in 3 of 3 runs (`records/smoke/`, `records/keep-capture-0/`, `records/ways/`, case 01).

**What a person cannot learn from the documents.** The README's sentence on the list (first item of "What it does") has one condition, "In a Pi session working in the project's root". The run shows two more, each with its own words elsewhere and neither tied to the list:

1. A summarizer model must be named. The README says of that state "Until that model is set, a session stores no memory: captured turns wait, and the status names `eidnara setup`", and the status says that a message waits. Both read as: nothing is lost, it is read later. For what you typed that holds. For the files it does not: the recorder writes a file's record at the request that shows its use and at no later time (`crates/daemon/src/named_files.rs`, `observe_named_files` and `keep_named_files`: a pass's window, and `consent.word()` at that moment), so the files that a person names in the days before `eidnara setup` are never on the list. I showed the like of it with the switch: a file named while `memory.auto_capture` was `false` was not recorded, and was not given when the switch was back (`records/switches/switches.json`, 1 of 1). On the installed build I could show the first half alone (0 of 1 recorded in each state), since no provider can be called from this cell.
2. The provider must be called at its own address. A person behind a company's gateway gets the second notice, which speaks of memories; the list of files goes with them, and no word says so.

Neither is wrong as a rule: the file list is kept under the same consent as what you type, which `docs/host-wire-protocol.md`, section 7.9, states ("whose configuration permits memory capture"), and which the project's own record holds: `docs/DECISIONS.md`, D51, "The same consents stand in front of the named files, the failed commands and the sources that a review reads", and D38, "No writer of memory takes a message that was said earlier or that names no time: capture, the failed commands, the named files, and the session review". The gap is that the person's document names a feature without the switch it hangs on, and that "captured turns wait" promises more than the list keeps.

**What I would change.** One sentence in the README's first item, behind "64 a session": "This needs what capture needs: a summarizer model that is set and called at its provider's own address, and `memory.auto_capture` left on; a file named while one of these is missing is not recorded later." No code.

**For the statement.** O3.2's second half, the host's check before each use, was not reachable on an installed build in this cell at all; every count of mine for it is from the fixture daemon. That is the largest limit of this seat's result, and I name it in the result's first lines.

**Limits.** One installation, one host, one run a state of the file (and one earlier run of each, whose records the later ones replaced, with the same outcome); no provider at its own address, so the state "all conditions met on an installed build" was not run. The first notice names an entry point: the rig starts Pi 1.10.0 from the repository's pinned package by its `dist/cli.js`, which is no path the README gives a person.
