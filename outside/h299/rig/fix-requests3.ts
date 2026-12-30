// Seat h299: the second prototype's figures in the filed requests: bun fix-requests3.ts
import { readFileSync, writeFileSync } from "node:fs";
const swap = (file: string, from: string, to: string): void => {
    const t = readFileSync(file, "utf8");
    if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 50)}`);
    writeFileSync(file, t.replace(from, to));
};
swap(
    "/home/tsw/requests/OUTSIDE-explore-waits-under-the-old-name.md",
    "2. The status of a session with a name also says how many messages of its project and harness wait under no name. The project's queue is nobody else's: what comes of it are the project's rows, which every name is served. (A count of another name's queue is another matter and I would not show it.)",
    "2. The status of a session with a name also says how many messages of its project and harness wait under no name. The project's queue is nobody else's: what comes of it are the project's rows, which every name is served. (A count of another name's queue is another matter and I would not show it.) **Prototyped** on the seat's branch, commit `c29a300b4` (4 files, the daemon's `session.status` gains `waiting_under_no_name`): in the same stories the status of the named session says `2 messages typed here with no name set (\"principal\" in your eidnara.jsonc) still wait to be read for memory, the oldest since Dec 30, 2026, 1:25 AM. A session with a name does not read them: a session with no name does, and what comes of them is kept for the project. Unread, each can be dropped once it has waited more than 30 days.` Status answers of a named session that say what waits under no name: 0 of 6 on the tip, 6 of 6 on the prototype (s01 in Pi and OpenCode, s14 in OpenCode, one run a build, 01:24 to 01:26 UTC); under `bob` with messages of `alice` waiting the sentence is absent in 4 of 4; under no name the old count stands. The request `OUTSIDE-explore-name-prototype` has its checks.",
);
swap(
    "/home/tsw/requests/OUTSIDE-explore-table-3.md",
    "### What is not established",
    "A second change (commit `c29a300b4`, 4 files) lets the status of a session with a name say what waits under no name: answers that say so 0 of 6 on the tip against 6 of 6 (stories 1 and 14); under another name's waiting messages it stays silent in 4 of 4, as it should.\n\n### What is not established",
);
swap(
    "/home/tsw/requests/OUTSIDE-explore-name-prototype.md",
    "**What a pass leaves open.**",
    "**The second prototype**, commit `c29a300b4` on the same branch (\"the status of a session with a name says what waits under no name\"; 4 files, 51 lines added and 1 taken out), for the finding `OUTSIDE-explore-waits-under-the-old-name`. `crates/daemon/src/memory_capture.rs` and `lib.rs`: `session.status` of a route that names a principal carries `waiting_under_no_name` (`count`, `oldest_at_ms`) for the queue of its project and harness that names none; `docs/host-wire-protocol.md` says so beside `waiting_messages`; `packages/opencode-plugin/src/shared/memory-capture.ts` words it in the memory paragraph of `/eidnara-status` of both harnesses. Measured on stories s01, s02 and s14 in Pi and OpenCode, one run a build (the prototype at 01:24 to 01:26 UTC, records `outside/h299/out-proto-a/`):\n\n| What was counted | Tip `a611e993f` | Prototype `c29a300b4` |\n|---|---|---|\n| status answers of a session under `alice` that say what waits under no name (2 or 4 messages waited there) | 0 of 6 | 6 of 6 |\n| the same sentence under `bob` while messages of `alice` wait (another name's queue must not show) | 0 of 4 | 0 of 4 |\n| the same sentence under no name (the old count stands there) | 0 of 4 | 0 of 4 |\n| the waiting rule read under `alice` | 0 of 3 | 0 of 3 (it tells; it does not read) |\n\nChecked on it: `cargo fmt`, `cargo clippy` for the two crates with no warning, `tsc` and `biome` for the OpenCode plugin, 790 of 790 tests of four files of the OpenCode plugin and 364 of 364 of two files of the Pi plugin. No test of the daemon was written for the new member.\n\n**What a pass leaves open.**",
);
console.log("fixed");
