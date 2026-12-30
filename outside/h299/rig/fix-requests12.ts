// Seat h299: two sentences on when Pi reads the name, in the third finding and in the prototype's request: bun fix-requests12.ts
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`anchor not found in ${file}: ${from.slice(0, 60)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
edit("/home/tsw/requests/OUTSIDE-explore-no-reader-names-the-name.md", [
    [
        "Pi does read the file anew for a new session inside the running process (`s16-pi e2`: `onDisk: alice`), which no document says.",
        "Pi reads the file anew for a new session inside the running process (`s16-pi e2`: `onDisk: alice`), as \"before you start a session\" allows, and OpenCode does not; no document says the difference.",
    ],
]);
edit("/home/tsw/requests/OUTSIDE-explore-name-prototype.md", [
    [
        "- \"under this name\" reads oddly where the name was taken out and the person has none now (s15).",
        "- \"under this name\" reads oddly where the name was taken out and the person has none now (s15), and \"as this process read it when it started\" is not exact for Pi, which reads the name anew for a new session inside a running process (story 16).",
    ],
]);
console.log("fixed");
