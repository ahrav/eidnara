// Seat h299: "What I need" of four requests holds the one sentence of the form; what stood behind it opens "What I have": bun fix-requests14.ts
import { readFileSync, writeFileSync } from "node:fs";
const need = "Nothing. This is an outside seat's finding for the lead.";
const move = (file: string, tail: string, lead: string): void => {
    let t = readFileSync(file, "utf8");
    const from = `${need.slice(0, -1)}${tail}\n\n## What I have\n\n`;
    if (!t.includes(from)) throw new Error(`anchor not found in ${file}`);
    t = t.replace(from, `${need}\n\n## What I have\n\n${lead}\n\n`);
    writeFileSync(file, t);
};
move("/home/tsw/requests/OUTSIDE-explore-table-1.md", ": the result table of the bet, in three parts, filed ahead of the result note.", "This is the result table of the bet, in three parts, filed ahead of the result note.");
move("/home/tsw/requests/OUTSIDE-explore-table-2.md", ": the second part of the result table of the bet. Part 1 says how it was run and gives the reference and the legend.", "This is the second part of the result table of the bet. Part 1 says how it was run and gives the reference and the legend.");
move("/home/tsw/requests/OUTSIDE-explore-table-3.md", ": the third part of the result table of the bet.", "This is the third part of the result table of the bet.");
move("/home/tsw/requests/OUTSIDE-explore-name-prototype.md", ": the measured comparison behind the findings `OUTSIDE-explore-refused-for-the-folder` and `OUTSIDE-explore-no-reader-names-the-name`. It opens no pull request.", "This is the measured comparison behind the findings `OUTSIDE-explore-refused-for-the-folder`, `OUTSIDE-explore-no-reader-names-the-name` and `OUTSIDE-explore-waits-under-the-old-name`. It opens no pull request.");
console.log("moved");
