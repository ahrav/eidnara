// Seat h299: two sentences of the filed requests set to the measured figures: bun fix-requests.ts
import { readFileSync, writeFileSync } from "node:fs";
const swap = (file: string, from: string, to: string): void => {
    const t = readFileSync(file, "utf8");
    if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 50)}`);
    writeFileSync(file, t.replace(from, to));
};
swap(
    "/home/tsw/requests/OUTSIDE-explore-table-3.md",
    "Measured on the same four stories in both harnesses, tip against prototype: notices that name the right cause 0 of 8 against 8 of 8; status answers behind the refusal that say the session is not captured 0 of 16 against 16 of 16; status answers that name the name in force 0 against all.",
    "Measured on the same four stories in both harnesses (8 runs a build, 01:07 to 01:10 UTC for the prototype), tip against prototype: notices that name the name as the cause 0 of 8 against 8 of 8 (the folder: 8 of 8 against 0); Pi's footer `refused, session of another name` 0 of 4 against 4 of 4; answers of `/eidnara-status` behind the refused rule that say the session is not captured 0 of 8 against 8 of 8 (ahead of the first message of the reopened session neither build knows it yet: 0 of 8 both); answers of `/eidnara-status` that name the name in force 0 of 52 against 52 of 52; rules stored in the refused session 0 of 8 in both, as the README's rule has it.",
);
swap(
    "/home/tsw/requests/OUTSIDE-explore-refused-for-the-folder.md",
    "12 of 12 in all; 12 typed rules, 0 stored, 0 notices that name the name, 24 of 24 status answers behind the refusal that say \"Capture is on: Eidnara takes in what you say in this session\".",
    "12 of 12 in all; 12 typed rules, 0 stored, 0 notices that name the name, and 24 of 24 answers of `/eidnara-status` in those reopened sessions (12 ahead of the typed rule, 12 behind it) that say \"Capture is on: Eidnara takes in what you say in this session for memory.\"",
);
console.log("fixed");
