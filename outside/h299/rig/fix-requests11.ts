// Seat h299: the first finding's count takes in the second pass of story 15, and its limits say which story ran how often: bun fix-requests11.ts
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/requests/OUTSIDE-explore-refused-for-the-folder.md";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    "that say \"Capture is on: Eidnara takes in what you say in this session for memory.\" The same session",
    "that say \"Capture is on: Eidnara takes in what you say in this session for memory.\" The second pass of story 15 (01:51 UTC) gave 2 of 2 more, word for word the same. The same session",
);
swap(
    "A scripted model, one host, each story run twice (three times for s07 and s09, the first with a fault of the rig's extractor that did not touch this path).",
    "A scripted model, one host. Stories s07 and s09 reached this state in rounds 2 and 3 (and in round 1, whose fault of the rig's extractor did not touch this path), s15 in round 3 and in the second pass, s11 in round 3 alone.",
);
writeFileSync(file, t);
console.log("fixed", t.length);
