// Seat h299: the finding on what waits names the two recorded decisions it stands beside: bun fix-requests9.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-waits-under-the-old-name.md";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    "**Where it stands.**",
    "**Beside the recorded decisions.** D108 of `docs/DECISIONS.md` keeps a message that waits in another project for 30 days and names as a known limit that \"No notice comes ahead of the 30 days\"; D134 has the status name what capture gave up on for a week behind the loss, one count \"for all projects, harnesses and principals\". So the person is told once the message is gone, under any name, and not while it can still be read. For another project that is small, since the person reads it by going back there; for a name that was set, changed or taken out, nobody goes back unless a surface says that something waits there.\n\n**Where it stands.**",
);
swap(
    "the 7 and the 30 days were read in the README and not waited for; whether the person is told when such a message is dropped at last was not run.",
    "the 7 and the 30 days were read in the README and in D108 and not waited for, and the notice of D134 behind a drop was not run.",
);
writeFileSync(file, t);
console.log("fixed", t.length);
