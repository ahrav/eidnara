// One-time edit of two of the seat's requests: the project's decision D100, which names two of the things seen.
import { readFileSync, writeFileSync } from "node:fs";
const edit = (name: string, a: string, b: string): void => {
    const f = `/home/tsw/requests/${name}`;
    let s = readFileSync(f, "utf8");
    if (!s.includes(a)) throw new Error(`${name}: nf`);
    writeFileSync(f, s.replace(a, b));
};
edit("OUTSIDE-use-pi-session-reads-on-behind-taking-out.md", "**Where it stands.** The relaunch is Pi's", "**What the project's records say.** `docs/DECISIONS.md`, D100, among the tool mode's known limits: \"A server whose daemon is gone stays up until a Find or a Read asks something of the daemon. It answers that one `unavailable` and ends, and the harness has to start it again.\" So that a harness starts the server again is expected; what no record and no sentence draws from it is that the same start undoes the taking out of a person.\n\n**Where it stands.** The relaunch is Pi's");
edit("OUTSIDE-use-take-back-has-no-place.md", "**Where it stands.** `crates/portable-gateway/src/lib.rs:811`", "**What the project's records say.** `docs/DECISIONS.md`, D100, names the launch in the process's arguments as a known limit (\"another local user can read the workspace, the principal, the session and the directory from the process list\"). In this walk that limit was the one who takes back's only list. No decision I found names a take-back; I searched the file for `revok`, `membership`, `reach`, `end`, `grant` and `tool mode`.\n\n**Where it stands.** `crates/portable-gateway/src/lib.rs:811`");
console.log("ok");
