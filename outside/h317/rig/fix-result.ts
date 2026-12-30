// One-time edit of the seat's result: the commits behind the third, and GitHub's checks as read once.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-result.md";
let s = readFileSync(f, "utf8");
const a = "`cb3a8cfe2` the third walk, the terminal checks and the requests; a last commit adds this note and the last records. No pull request.";
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, "`cb3a8cfe2` the third walk, the terminal checks and the requests; the commits behind it add this note, the further runs of the tool mode and the requests as they stand at the seat's end. No pull request; GitHub had run no check on the branch's head when I read it once (`fb7659291`, 0 check runs).");
const b = "**Decisions.** I took the lead's bet as offered.";
if (!s.includes(b)) throw new Error("nf2");
s = s.replace(b, "**Decisions.** I took the lead's bet as offered. I read `AGENTS.md`, `docs/DECISIONS.md` for what it says of a take-back (D100 names the tool mode's limits and no take-back) and the two documents; `docs/agents/` holds the tracker's guide alone, and I wrote to no tracker.");
writeFileSync(f, s);
