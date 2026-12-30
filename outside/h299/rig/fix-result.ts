// Seat h299: the result note says what was checked on the prototypes at the end: bun fix-result.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-result.md";
let t = readFileSync(file, "utf8");
const from = "the prototypes passed `cargo fmt`, `clippy` for the two crates, the changed test of the daemon and the plugins' tests named in their request, and not the repository's whole set of checks.";
if (!t.includes(from)) throw new Error("anchor not found");
t = t.replace(
    from,
    "the prototypes passed `cargo fmt`, `clippy` for the two crates, the daemon's 39 tests of capture under a name, the memory store's 82 tests of capture and the whole test scripts of both plugins (7,028 and 1,595 passed, 0 failed), and not the rest of the repository's checks.",
);
t = t.replace("taken as dealt; 00:08 to 02:10 UTC on 30 December, ended ahead of the four hours with the table whole; host x86_64)", "taken as dealt; 00:08 to 02:15 UTC on 30 December, ended ahead of the four hours with the table whole; host x86_64)");
writeFileSync(file, t);
console.log("fixed", t.length, t.includes("02:15"));
