// Seat h299: what was checked on the branch's head, in the prototype's request: bun fix-requests10.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-name-prototype.md";
let t = readFileSync(file, "utf8");
const from = "**What a pass leaves open.**";
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(
    from,
    "**Checked on the tree with both prototypes** (02:06 to 02:12 UTC, logs under `outside/h299/out-proto-a/proto-final-*.log`): `cargo test -p daemon --lib principal_capture_tests` 39 passed; `cargo test -p memory-store --lib memory_capture` 82 passed; the whole test script of the OpenCode plugin 7,028 passed, 2 skipped, 0 failed in 237 files; that of the Pi plugin 1,595 passed, 0 failed in 57 files. GitHub ran no check on the branch's head (0 check runs), since it has no pull request.\n\n**What a pass leaves open.**",
);
writeFileSync(file, t);
console.log("fixed", t.length);
