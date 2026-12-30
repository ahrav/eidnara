// Seat h330 rig, part 3: the write calls of the daemon that carried one of the cell's words, from strace's record.
// strace runs with -xx, so every byte of a buffer stands as \xHH and a word is found whatever stands around it.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { MARK } from "./lib";

export interface WriteHit { lifetime: number; time: string; pid: number; call: string; path: string; words: string[]; bytes: number }

const PREFIX = "\\x68\\x33\\x33\\x30"; // h330
const unhex = (line: string) => line.replace(/\\x([0-9a-f]{2})/g, (_all, hex: string) => String.fromCharCode(Number.parseInt(hex, 16)));

/** Every write-family call in `records/strace.<k>.txt` whose bytes hold a word of `tag`: its time of day, its call, the file that strace names for its descriptor, and the words. */
export function straceHits(records: string, tag: string): WriteHit[] {
    const hits: WriteHit[] = [];
    const names = existsSync(records) ? readdirSync(records).filter((name) => /^strace\.\d+\.txt$/.test(name)).sort((a, b) => Number(a.split(".")[1]) - Number(b.split(".")[1])) : [];
    for (const name of names) {
        const lifetime = Number(name.split(".")[1]);
        const text = readFileSync(join(records, name), "latin1");
        let from = 0;
        while (from < text.length) {
            let end = text.indexOf("\n", from);
            if (end < 0) end = text.length;
            if (text.indexOf(PREFIX, from) < 0) break;
            const line = text.slice(from, end);
            from = end + 1;
            if (!line.includes(PREFIX)) continue;
            const plain = unhex(line);
            const words = [...new Set([...plain.matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]))];
            if (words.length === 0) continue;
            const head = /^(\d+)\s+([\d:.]+)\s+(\w+)\((?:\d+<([^>]*)>)?/.exec(line);
            const result = /=\s*(-?\d+)[^=]*$/.exec(line);
            hits.push({ lifetime, time: head?.[2] ?? "?", pid: Number(head?.[1] ?? 0), call: head?.[3] ?? "?", path: unhex(head?.[4] ?? "?"), words, bytes: Number(result?.[1] ?? -1) });
        }
    }
    return hits;
}

/** The count of write-family calls of each lifetime, as a check that the record is whole. */
export function straceCalls(records: string): Record<string, number> {
    const out: Record<string, number> = {};
    const names = existsSync(records) ? readdirSync(records).filter((name) => /^strace\.\d+\.txt$/.test(name)) : [];
    for (const name of names) {
        const text = readFileSync(join(records, name), "latin1");
        let count = 0;
        for (let at = text.indexOf("\n"); at >= 0; at = text.indexOf("\n", at + 1)) count += 1;
        out[name] = count;
    }
    return out;
}
