/**
 * Seat h332: what each cut costs a provider's cache. A request can be served from the cache of the request before as
 * far as the two begin with the same messages. For each case this counts, from the turn of the cut on, the bytes of
 * each request that lie behind that common beginning, and the requests that share less than half of the request before,
 * and lays both against the run without a fault.
 *
 * Run from packages/e2e-tests: bun outside-h332/cache.ts <out-dir> [family-prefix | ^pattern]
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { type Json, readEvents } from "./lib";

const OUT = process.argv[2] as string;
const FAMILY = process.argv[3];
type Part = [string, number];
interface Asked {
    turn: number;
    bytes: number;
    /** Bytes of the leading messages that the request before held as its own leading messages. */
    kept: number;
    before: number;
}

function asked(events: Json[]): Asked[] {
    const out: Asked[] = [];
    let last: Part[] | undefined;
    for (const event of events) {
        if (event.ev !== "request") continue;
        const parts = ((event.view as { parts?: Part[] }).parts ?? []) as Part[];
        let kept = 0;
        if (last)
            for (let at = 0; at < parts.length && at < last.length; at += 1) {
                if ((parts[at] as Part)[0] !== (last[at] as Part)[0]) break;
                kept += (parts[at] as Part)[1];
            }
        const sum = (list: Part[]) => list.reduce((total, [, bytes]) => total + bytes, 0);
        out.push({ turn: event.turn as number, bytes: sum(parts), kept, before: last ? sum(last) : 0 });
        last = parts;
    }
    return out;
}

/** From `turn` on: the bytes behind the common beginnings, and the requests that kept less than half of the one before. */
function cost(list: Asked[], turn: number): { anew: number; breaks: number; requests: number } {
    const from = list.filter((each) => each.turn >= turn);
    return {
        anew: from.reduce((total, each) => total + each.bytes - each.kept, 0),
        breaks: from.filter((each) => each.before > 0 && each.kept < each.before / 2).length,
        requests: from.length,
    };
}

const names = readdirSync(join(OUT, "cases")).sort();
const families = [...new Set(names.map((name) => name.split(".")[0] as string))].filter(
    (family) => !FAMILY || (FAMILY.startsWith("^") ? new RegExp(FAMILY).test(family) : family.startsWith(FAMILY)),
);
const median = (values: number[]): number => {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted.length === 0 ? 0 : (sorted[Math.floor((sorted.length - 1) / 2)] as number);
};
console.log("| family | fault | cuts | requests that kept under half of the one before, case less control (sum) | bytes behind the common beginning, case less control (median, least, most) |");
console.log("|---|---|---|---|---|");
const byFault = new Map<string, { cuts: number; breaks: number; anew: number[] }>();
for (const family of families) {
    const read = (name: string) => readEvents(join(OUT, "cases", name, "events.jsonl"));
    const control = asked(read(`${family}.control`));
    const groups = new Map<string, { breaks: number; anew: number[] }>();
    for (const name of names.filter((each) => each.startsWith(`${family}.`) && !each.includes("control"))) {
        const events = read(name);
        const fault = events.find((event) => event.ev === "fault");
        if (!fault) continue;
        const turn = fault.turn as number;
        const here = cost(asked(events), turn);
        const base = cost(control, turn);
        const kind = String(fault.fault);
        const group = groups.get(kind) ?? { breaks: 0, anew: [] };
        group.breaks += here.breaks - base.breaks;
        group.anew.push(here.anew - base.anew);
        groups.set(kind, group);
        const all = byFault.get(kind) ?? { cuts: 0, breaks: 0, anew: [] };
        all.cuts += 1;
        all.breaks += here.breaks - base.breaks;
        all.anew.push(here.anew - base.anew);
        byFault.set(kind, all);
    }
    for (const [kind, group] of [...groups].sort())
        console.log(
            `| ${family} | ${kind} | ${group.anew.length} | ${group.breaks} | ${median(group.anew)}, ${Math.min(...group.anew)}, ${Math.max(...group.anew)} |`,
        );
}
console.log("");
console.log("| fault, over all families | cuts | requests that kept under half, case less control (sum) | bytes behind the common beginning, case less control (median, least, most) |");
console.log("|---|---|---|---|");
for (const [kind, all] of [...byFault].sort())
    console.log(`| ${kind} | ${all.cuts} | ${all.breaks} | ${median(all.anew)}, ${Math.min(...all.anew)}, ${Math.max(...all.anew)} |`);
