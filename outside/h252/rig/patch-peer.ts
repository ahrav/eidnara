// The changes of seat h252 to its copy of h229's scripted model: five rules by topic in place of the one fact.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h252.y1G6YZ/rig/peer.ts";
let t = readFileSync(file, "utf8");
const must = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replaceAll(from, to);
};
must("SUMMARY-H229", "SUMMARY-H252");
must("tooluse_h229_", "tooluse_h252_");
must(
    "const FACT = /deploy\\w*\\s+from|^no[:,]\\s*from the \\w+ branch/i;",
    'const FACT = /\\b(always|never)\\b/i;\nconst TOPICS = ["deploy", "prefix", "vendor", "linter", "changelog"];\nconst topicOf = (text: string): string | undefined => TOPICS.find((w) => text.toLowerCase().includes(w));',
);
must(
    "const branchOf = (text: string): string | undefined => /\\b(release|main)\\b/i.exec(text)?.[1]?.toLowerCase();",
    "const branchOf = (text: string): string | undefined => `${topicOf(text) ?? \"\"}:${/\\b(release|main|zq17|zq99|quillcheck|news\\.md)\\b/i.exec(text)?.[1]?.toLowerCase() ?? \"\"}`;",
);
must("const about = existing.filter((e) => FACT.test(existingText(e)));", "const about = existing.filter((e) => FACT.test(existingText(e)) && topicOf(existingText(e)) === topicOf(quote));");
must("content: /^no[:,]/i.test(quote) ? `The team deploys from the ${branch} branch, not from the release branch.` : quote,", "content: quote,");
must("return FACT.test(t) && branchOf(t) !== branchOf(quote);", "return FACT.test(t) && topicOf(t) === topicOf(quote) && branchOf(t) !== branchOf(quote);");
writeFileSync(file, t);
console.log("patched");
