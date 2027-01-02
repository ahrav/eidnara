// Outside seat h720: which summaries' first entry does not lie on the path to their last entry, so that the reading
// took the whole path for what they stand for. Run: bun fallback.ts <arm-dir>
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const dir = join(process.argv[2] as string, "cells");
const seen = new Map<string, number>();
for (const file of readdirSync(dir).filter((name) => name.endsWith(".events.jsonl"))) {
    const name = file.replace(".events.jsonl", "");
    const parents = new Map<string, string | null>();
    for (const path of [join(dir, `${name}.session.jsonl`), join(dir, `${name}.fork.jsonl`)]) {
        if (!existsSync(path)) continue;
        for (const line of readFileSync(path, "utf8").split("\n").filter(Boolean)) {
            const entry = JSON.parse(line) as { id?: string; parentId?: string | null; type?: string };
            if (entry.id && entry.type !== "session") parents.set(entry.id, entry.parentId ?? null);
        }
    }
    const bare = (mid: string) => mid.replace(/#\d+$/, "");
    for (const line of readFileSync(join(dir, file), "utf8").split("\n").filter(Boolean)) {
        const event = JSON.parse(line) as { ev?: string; daemon?: { segments?: { a: number; b: number; from: string; to: string }[] } };
        for (const seg of event.ev === "step" ? (event.daemon?.segments ?? []) : []) {
            let at: string | null | undefined = bare(seg.to);
            let found = false;
            for (; at; at = parents.get(at)) if (at === bare(seg.from)) found = true;
            if (!found) {
                const key = `${name}: ${seg.a}-${seg.b} from ${seg.from} to ${seg.to}`;
                seen.set(key, (seen.get(key) ?? 0) + 1);
            }
        }
    }
}
for (const [key, count] of seen) console.log(`${key} (${count} looks)`);
console.log(`${seen.size} summaries whose first entry is not on the path to their last`);
