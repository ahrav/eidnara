// Seat h255: bun capture-time.ts R ARM...: the time from a typed rule to its stored statement, by the Kernel's own clock.
import { Database } from "bun:sqlite";
import { rows } from "./table.ts";
const [R, ...arms] = process.argv.slice(2) as [string, ...string[]];
for (const arm of arms) {
    const turns = (rows(`${R}/${arm}`, "turns.jsonl") as any[]).filter((t) => t.kind === "rule" || t.kind === "correction");
    const db = new Database(`${R}/${arm}/d/eidnara/context/kernel/kernel.sqlite`, { readonly: true });
    const stored = db
        .query("SELECT cast(d.decision_payload AS text) AS payload, a.decided_at AS at FROM decisions d JOIN admission_decisions a ON a.subject_object_id = d.object_id WHERE d.decision_kind = 'PROJECT_RULES' ORDER BY a.decided_at")
        .all() as { payload: string; at: number }[];
    db.close();
    const firstAt = new Map<string, number>();
    for (const { payload, at } of stored) {
        const mark = /mark (z[qr]\d+q)/.exec(payload)?.[1];
        if (mark && !firstAt.has(mark)) firstAt.set(mark, at);
    }
    const waits: [number, number][] = [];
    let missing = 0;
    for (const turn of turns) {
        const n = turn.turn as number;
        const id = turn.kind === "rule" ? (n - 10) / 20 + 1 : (n - 70) / 20 + 1;
        const mark = `${turn.kind === "rule" ? "zq" : "zr"}${id}q`;
        const at = firstAt.get(mark);
        if (at === undefined) missing += 1;
        else waits.push([n, (at - turn.at) / 1000]);
    }
    const part = (from: number, to: number): string => {
        const held = waits.filter(([n]) => n > from && n <= to).map(([, s]) => s).sort((a, b) => a - b);
        return held.length ? `${from + 1}-${to}: median ${held[held.length >> 1]?.toFixed(1)} s, longest ${held.at(-1)?.toFixed(1)} s (${held.length})` : "";
    };
    console.log(`${arm}: typed rules ${turns.length}, stored ${waits.length}, never stored ${missing}; ${[part(0, 500), part(500, 1000), part(1000, 1500), part(1500, 2000)].filter(Boolean).join("; ")}`);
}
