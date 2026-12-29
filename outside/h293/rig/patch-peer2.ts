import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("peer.ts", "utf8");
const a = `    const whole = JSON.stringify([body.toolConfig ?? null, body.system ?? null, body.messages ?? []]);`;
if (!t.includes(a)) throw new Error("not found");
t = t.replace(
    a,
    `    // A cache point is a mark of the harness and no content: it moves with the newest message, so it is left out of the comparison.
    const noPoints = (blocks: unknown): unknown => (Array.isArray(blocks) ? blocks.filter((b) => !(b && typeof b === "object" && "cachePoint" in (b as object))) : blocks);
    const whole = JSON.stringify([
        body.toolConfig ? { ...body.toolConfig, tools: noPoints(body.toolConfig.tools) } : null,
        noPoints(body.system) ?? null,
        (body.messages ?? []).map((m) => ({ role: m.role, content: noPoints(m.content) })),
    ]);`,
);
writeFileSync("peer.ts", t);
console.log("peer patched 2");
