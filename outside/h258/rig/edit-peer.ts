// Seat h258: two changes to seat h253's scripted model. A correction is a sentence of the user's that names a thing the
// project already keeps a rule for, with another made-up word: the extractor answers `replaces` for it, and the reader of
// statements answers a change of that same rule (and of no other rule).
import { readFileSync, writeFileSync } from "node:fs";
const file = "/home/tsw/research/outside/rig/peer.ts";
let text = readFileSync(file, "utf8");
const once = (from: string, to: string): void => {
    if (!text.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    text = text.replace(from, to);
};
once(
    `const branchOf = (text: string): string | undefined =>`,
    `const thingOf = (text: string): string | undefined => /run the (.+?) with the/i.exec(text)?.[1]?.toLowerCase();\nconst branchOf = (text: string): string | undefined =>`,
);
once(
    `                    const same = about.find((e) => branchOf(existingText(e)) === branch);\n                    if (same) memory.duplicate_of = same.id;`,
    `                    const same = about.find((e) => branchOf(existingText(e)) === branch);\n                    const thing = thingOf(quote);\n                    const old = thing === undefined ? undefined : about.find((e) => thingOf(existingText(e)) === thing && branchOf(existingText(e)) !== branch && e.can_replace !== false && !used.has(e.id));\n                    if (same) memory.duplicate_of = same.id;\n                    else if (old && /correction|no longer|instead/i.test(quote)) {\n                        memory.replaces = old.id;\n                        used.add(old.id);\n                    }`,
);
once(
    `            return FACT.test(t) && branchOf(t) !== branchOf(quote);`,
    `            return FACT.test(t) && branchOf(t) !== branchOf(quote) && thingOf(t) !== undefined && thingOf(t) === thingOf(quote);`,
);
writeFileSync(file, text);
console.log("edited");
