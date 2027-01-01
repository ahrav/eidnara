// The lead's form of the cure (note of 06:59 UTC on 1 January), applied to the tip's tools.rs by seat h509:
//   bun apply.ts <in> <out>
// 1. `structuredContent` is taken out of the result. 2. `isError` stays as on the default branch. 3. The sentence of
// `record_protected` is the lead's, word for word.
import { readFileSync, writeFileSync } from "node:fs";
const [from, to] = process.argv.slice(2) as [string, string];
let text = readFileSync(from, "utf8");
const swap = (a: string, b: string): void => { if (!text.includes(a)) throw new Error(`not found: ${a.slice(0, 60)}`); text = text.replace(a, b); };
swap('    result["structuredContent"] = answer;\n', "");
swap(
    '        "record_protected" => "Not retryable: this change is not allowed for the requested pair.",\n',
    '        "record_protected" => {\n            "Not retryable: this change is not allowed for the requested pair. Nothing was written. As a rule such a \\\n             record rests on the user\'s own statement or approval, or was captured from a session, and this tool does \\\n             not correct or retire it. Tell the user so, and the ways that are open: state the new rule as a plain \\\n             sentence in a Pi or OpenCode session of this project, which normally replaces the old one, or mark the \\\n             old one stale there. A `put` of the new fact is found by search and does not take the rule\'s place."\n        }\n',
);
writeFileSync(to, text);
