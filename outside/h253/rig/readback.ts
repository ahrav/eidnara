// Seat h253: what memory capture was sent behind each way once Eidnara was back. bun readback.ts
import { existsSync, readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h253.cpI0yr";
const OUT = ["Let us go on with the shop importer.", "And now the next step of the importer.", "Hello again.", "One step further."];
for (const [p, w] of [["p1", 1], ["p2", 2], ["p3", 3], ["o1", 1], ["o2", 2], ["o3", 3]] as Array<[string, number]>)
    for (const l of [`way${w}-back-setup`, `way${w}-back-old`, `way${w}-back-new`, "offon-3"]) {
        const f = `${S}/peer-${p}/logs/${l}.jsonl`;
        if (!existsSync(f)) continue;
        for (const line of readFileSync(f, "utf8").split("\n").filter(Boolean)) {
            const r = JSON.parse(line);
            if (r.caller !== "memory_capture") continue;
            const body = JSON.stringify(r.body ?? r.cut ?? {});
            let users: string[] = [];
            try {
                const text = (r.body.messages.at(-1).content as Array<{ text?: string }>).map((c) => c.text ?? "").join("");
                users = (JSON.parse(text.slice(text.indexOf("{"))).messages as Array<{ role: string; text: string }>).map((m) => `${m.role}:${m.text.slice(0, 50)}`);
            } catch { users = ["(cut or unread)"]; }
            console.log(p, l, r.at.slice(11, 19), `${r.bytes}B`, `rules ${r.marks?.zarquon} waiting ${r.marks?.wait}`, "typed-while-out:", OUT.filter((t) => body.includes(t)).join(" | ") || "none", "::", users.join(" / ").slice(0, 330));
        }
    }
