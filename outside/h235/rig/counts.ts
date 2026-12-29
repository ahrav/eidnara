// Seat h235: the counts of table 3 from the scripted model's records: bun counts.ts <peer dir>:<label>...
import { existsSync, readFileSync } from "node:fs";
const OWN = /vexorquint(short|head|large|middle|tail|fail|throw|readshort|restart|fork|sub)\b/i;
const QUOTED = /vexorquint(model|person|note|memo|subq)\b/i;
type Block = { text?: string; toolUse?: unknown; toolResult?: { content?: Array<{ text?: string }> } };
for (const spec of process.argv.slice(2)) {
    const [dir, label] = spec.split(":") as [string, string];
    const file = `${dir}/logs/${label}.jsonl`;
    if (!existsSync(file)) continue;
    const n: Record<string, number> = {};
    const add = (key: string): void => {
        n[key] = (n[key] ?? 0) + 1;
    };
    for (const line of readFileSync(file, "utf8").split("\n")) {
        if (!line) continue;
        const r = JSON.parse(line) as { caller: string; body?: { system?: Array<{ text?: string }>; messages?: Array<{ role: string; content?: Block[] }> } };
        const system = (r.body?.system ?? []).map((b) => b.text ?? "").join("\n");
        const caller = system.startsWith("You check whether the stored statements") ? "session_review" : r.caller;
        if (caller === "refused-host") continue;
        add(`${caller}: requests`);
        const texts = (r.body?.messages ?? []).flatMap((m) => (m.content ?? []).filter((b) => typeof b.text === "string").map((b) => b.text as string));
        const blocks = texts.filter((t) => /<session-history>|<project-memory>|<eidnara-search-hint|SUMMARY-H235/.test(t)).join("\n");
        const all = texts.join("\n");
        if (caller === "conversation") {
            if (OWN.test(blocks)) add("conversation: a result's own word in Eidnara's blocks");
            if (/vexorquintmodel/i.test(blocks)) add("conversation: the model's word in Eidnara's blocks");
            if (/vexorquintperson/i.test(blocks)) add("conversation: the person's word in Eidnara's blocks");
        } else {
            if (OWN.test(all)) add(`${caller}: holds a result's own word`);
            if (QUOTED.test(all)) add(`${caller}: holds a quoted word`);
        }
    }
    console.log(`${label}: ${Object.entries(n).map(([k, v]) => `${k}=${v}`).join("; ")}`);
}
