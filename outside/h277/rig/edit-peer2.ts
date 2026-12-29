// The scripted extractor follows one more sentence of the capture prompt: "Within the new messages, keep the latest
// adopted version of a corrected fact". Where two user messages of one request state the same topic, only the last
// one in the request's order gives a memory. (Found with two Pi windows, whose messages can share one request; with
// Pi beside OpenCode each window's message came in a request of its own.)
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/peer.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    `    const existing = parsed.existing_memories ?? [];\n    const used = new Set<string>();\n    return JSON.stringify({\n        version: 1,\n        decisions: (parsed.messages ?? []).map((source) => {`,
    `    const existing = parsed.existing_memories ?? [];\n    const used = new Set<string>();\n    // the last user message of this request that states each topic\n    const lastFor = new Map<string, string>();\n    for (const source of parsed.messages ?? []) {\n        if (source.role !== "user") continue;\n        for (const quote of sentences(source.text)) {\n            const fact = factOf(quote);\n            if (fact && fact.form !== "obs" && !quote.includes("?") && !quote.includes("{")) lastFor.set(fact.topic, source.id);\n        }\n    }\n    return JSON.stringify({\n        version: 1,\n        decisions: (parsed.messages ?? []).map((source) => {`,
);
swap(
    `                if (source.role === "user" && fact.form !== "obs") {\n                    // The same value already held as the user's statement: nothing to emit.`,
    `                if (source.role === "user" && fact.form !== "obs") {\n                    if (lastFor.get(fact.topic) !== source.id) continue;\n                    // The same value already held as the user's statement: nothing to emit.`,
);
writeFileSync(file, t);
console.log("changed");
