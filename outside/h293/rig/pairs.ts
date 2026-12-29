// Seat h293: every kept request of the conversation is read for a tool call without its result in the next message, a
// result without its call in the message before, and an empty message, as Amazon
// Bedrock's converse refuses them: bun pairs.ts <peer dir glob prefix> ...
import { existsSync, readdirSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h293.fyB2Cg";
type Block = { text?: string; toolUse?: { toolUseId: string }; toolResult?: { toolUseId: string }; cachePoint?: unknown };
let files = 0;
let bad = 0;
const byCell: Record<string, { files: number; bad: number; first?: string }> = {};
for (const lane of readdirSync(S).filter((d) => d.startsWith("peer-"))) {
    const bodies = `${S}/${lane}/bodies`;
    if (!existsSync(bodies)) continue;
    for (const cell of readdirSync(bodies)) {
        for (const file of readdirSync(`${bodies}/${cell}`).filter((f) => f.endsWith("-conversation.json"))) {
            const body = JSON.parse(readFileSync(`${bodies}/${cell}/${file}`, "utf8")) as { messages?: Array<{ role: string; content?: Block[] }> };
            const messages = body.messages ?? [];
            const faults: string[] = [];
            messages.forEach((m, i) => {
                const content = (m.content ?? []).filter((b) => !b.cachePoint);
                if (content.length === 0) faults.push(`message ${i} is empty`);
                // Two messages of one role in a row stand in every Pi request of the tip (m0, m1 and the first typed message), so they are no mark of the edit and are not counted.
                const uses = content.filter((b) => b.toolUse).map((b) => b.toolUse?.toolUseId);
                const next = (messages[i + 1]?.content ?? []).filter((b) => b.toolResult).map((b) => b.toolResult?.toolUseId);
                if (m.role === "assistant" && uses.length > 0 && i + 1 < messages.length) for (const id of uses) if (!next.includes(id)) faults.push(`call ${id} of message ${i} has no result`);
                const results = content.filter((b) => b.toolResult).map((b) => b.toolResult?.toolUseId);
                const before = (messages[i - 1]?.content ?? []).filter((b) => b.toolUse).map((b) => b.toolUse?.toolUseId);
                for (const id of results) if (!before.includes(id)) faults.push(`result ${id} of message ${i} has no call`);
            });
            files += 1;
            byCell[cell] ??= { files: 0, bad: 0 };
            (byCell[cell] as { files: number }).files += 1;
            if (faults.length > 0) {
                bad += 1;
                (byCell[cell] as { bad: number; first?: string }).bad += 1;
                (byCell[cell] as { first?: string }).first ??= `${file}: ${faults.slice(0, 3).join("; ")}`;
            }
        }
    }
}
console.log(`${files} requests read, ${bad} with a fault`);
for (const [cell, v] of Object.entries(byCell).sort()) if (v.bad > 0 || process.argv[2] === "all") console.log(`${cell}: ${v.files} requests, ${v.bad} with a fault${v.first ? ` (first: ${v.first})` : ""}`);
