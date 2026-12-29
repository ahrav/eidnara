// The scripted extractor follows the capture prompt's third exception: a user's sentence that repeats a stored statement
// whose entry has `contested: true` is emitted with `duplicate_of` set to that entry, "so the user's confirmation settles
// the contest". (The first run of the cell contest-settle-settle ran without it, so the repeating hand did nothing there.)
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/peer.ts";
let t = readFileSync(file, "utf8");
const from = `                    if (about.some((e) => e.user_statement === true && factOf(existingText(e))?.value === fact.value)) continue;`;
if (!t.includes(from)) throw new Error("not found");
t = t.replace(from, `                    const held = about.find((e) => e.user_statement === true && factOf(existingText(e))?.value === fact.value);\n                    if (held && held.contested === true) {\n                        memories.push({ category: fact.form === "plan" ? "CONSTRAINTS" : "PROJECT_RULES", content: quote, quote, lifetime: fact.form === "plan" ? "current_work" : "lasting", speaker: "user", duplicate_of: held.id });\n                        continue;\n                    }\n                    if (held) continue;`);
writeFileSync(file, t);
console.log("changed");
