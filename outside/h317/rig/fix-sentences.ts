// One-time edit of the seat's request on the sentences: two further sentences of End that a run met, and those not run.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-sentences-held-against-the-runs.md";
let s = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => { if (!s.includes(a)) throw new Error(`nf: ${a.slice(0, 60)}`); s = s.replace(a, b); };
rep("\n\n**`README.md`**", "\n| 13a | End: \"The provider releases what the ended source held behind the answer, and the next line can wait for that release. Where the provider cannot release an ended source within its own bound, it may end the gateway; the client rule on the end of the output then holds.\" | Stands, seen once: with the daemon stopped and started between, the `end` of fay's binding answered `ended` (05:56:11.023), and the gateway then logged `{\"event\":\"daemon_lost\"}` and ended with status 1 (05:56:11.024; `host/host-fay-pi.log`). The seat's host did not keep the client rule and wrote its next Find to a process that was gone; the harness's own bound of 60 seconds ended that call. The fault was the host's, and I mended it. |\n| 13b | End: \"A host that cannot wait ends the gateway's process, which ends the binding at once\" | Stands for the process: a tool-mode server ended by `kill -TERM` answered nothing more. In Pi a new process with a new binding followed at the next call (row 15). |\n\n**`README.md`**");
rep("each held against the runs: eighteen stand, one is a host's duty, one misleads, ten questions have no sentence", "each held against the runs: twenty stand, one is a host's duty, one misleads, ten questions have no sentence");
rep("A sentence on a grant that stands elsewhere in the two documents is not in the table.", "A sentence on a grant that stands elsewhere in the two documents is not in the table. Read and not run: End's sentence on a build of release 1 (\"refuses the line with `malformed_request`\"; the pinned build was not installed), \"closing the gateway's input does not\", \"No `end` ends `host_records` alone\", and Reach's refusals and its sentence on one alias whose memory is lost.");
writeFileSync(f, s);
const r = "/home/tsw/requests/OUTSIDE-use-result.md";
let t = readFileSync(r, "utf8");
const a = "(6) Of twenty sentences of the two documents on grants, memberships and their end, eighteen stand, one is a host's duty, one misleads";
if (!t.includes(a)) throw new Error("nf result");
t = t.replace(a, "(6) Of twenty-two sentences of the two documents on grants, memberships and their end, twenty stand, one is a host's duty, one misleads");
writeFileSync(r, t);
console.log("ok");
