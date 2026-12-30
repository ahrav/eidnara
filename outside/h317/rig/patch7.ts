// One-time edit of the seat's host: a line for a gateway that has ended is answered by the host itself, at once.
// (In the second walk the gateway ended with `daemon_lost` behind an `end`, the daemon having been stopped and started
// meanwhile, and the host wrote its next Find to a process that was gone and waited: the harness's own bound of 60 s
// ended the call. The fault was the seat's host's.)
import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/teamhost.mjs`;
let s = readFileSync(f, "utf8");
const a = "    new Promise((resolve) => {\n        const request_id = `${operation[0]}-${++ids}`;";
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, "    new Promise((resolve) => {\n        if (g.child.exitCode !== null || g.child.signalCode !== null) return resolve({ outcome: \"unavailable\", host_note: \"the gateway ended\" });\n        const request_id = `${operation[0]}-${++ids}`;");
writeFileSync(f, s);
