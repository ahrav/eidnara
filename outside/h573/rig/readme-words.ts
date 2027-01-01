// Seat h573: the words that the findings propose for README.md, applied to a checkout of e3c773141c. bun readme-words.ts <README.md>
// Each replacement must match exactly once; a miss ends with 1 and writes nothing.
import { readFileSync, writeFileSync } from "node:fs";
const file = process.argv[2] as string;
let text = readFileSync(file, "utf8");
const swaps: Array<[string, string]> = [
    [
        "Its bytes can lie on the disk for some weeks more, as those of a deleted session can. Turning the switch off removes none: to remove them, empty the list while it and `memory.enabled` are on, start the harness anew, send a message in a new session of the project that names no person, and turn it off once that message is answered.",
        "Its bytes stay on the disk for 14 days behind that end, and leave at the first maintenance pass of a running daemon after them; with ranked search its text also stays in the search files until the next rebuild of the search index, which a start of the daemon or `eidnara-host search rebuild` brings, and the 14 days count from then. No command takes them sooner but [deleting all](#removing-what-eidnara-stored), and no command shows which files are kept: a kept file is one file under `eidnara/context/kernel/artifacts/objects` in the data home, in the folder named by the first two hex digits of the file's SHA-256 and named by the other 62, as `sha256sum` prints them. Turning the switch off removes none: to remove them, empty the list while it and `memory.enabled` are on, start the harness anew, send a message in a new session that names no person, in each project that had a session while the switch was on, and turn it off once those messages are answered. A project whose folder is gone needs a folder at its path again for that session; an empty one is enough.",
    ],
    [
        "stores the text of your messages, the results of tools and the project documents for later lookups, and",
        "stores the text of your messages, the results of tools and the project documents for later lookups (the agent's search is none of them for a project document: it reads the memories and the session's summaries), and",
    ],
    [
        "capture or memory review was turned on, and the record of which memories each session was shown. A source message of a",
        "capture or memory review was turned on, the kept copies of the project's listed files, which end as [Configuration](#configuration) says of `project_docs.files`, and the record of which memories each session was shown. A source message of a",
    ],
];
for (const [from, to] of swaps) {
    if (text.split(from).length !== 2) {
        console.error(`not exactly once: ${from.slice(0, 60)}`);
        process.exit(1);
    }
    text = text.replace(from, to);
}
writeFileSync(file, text);
console.log(`${swaps.length} replacements written`);
