// Runs the laws over generated stores. Every case comes from a printed seed.
// usage: bun run.ts --root DIR --payload DIR --digest HEX [--seed N] [--cases M] [--laws L01,L02] [--roads gw1,gw2,tool,oc,pi]
//                   [--sizes 5,12,40] [--shard i/n] [--out FILE] [--repro law:road:size:seed] [--fault NAME]
import { appendFileSync } from "node:fs";
import { type Case, Ctx, type Law, type Road, ROADS } from "./frame";
import { knobs, Rng } from "./gen";
import { type Host, seedCount, startHost, stopHost } from "./host";
import { LAWS_A } from "./laws1";
import { LAWS_B } from "./laws2";
import { LAWS_C } from "./laws3";
import { LAWS_D } from "./laws4";
import { LAWS_E } from "./laws5";
import { LAWS_F } from "./laws6";
import { pluginSearch } from "./plugin";
import type { Op } from "./world";

export const LAWS: Law[] = [...LAWS_A, ...LAWS_B, ...LAWS_C, ...LAWS_D, ...LAWS_E, ...LAWS_F];

const args = new Map<string, string>();
for (let at = 2; at < process.argv.length; at += 2) args.set((process.argv[at] as string).replace(/^--/, ""), process.argv[at + 1] as string);
const need = (name: string): string => args.get(name) ?? (() => { throw new Error(`--${name} is required`); })();

interface Outcome {
    result: "holds" | "broken" | "error";
    why?: string;
    notes: string[];
    asks: number;
}

let runs = 0;
async function runCheck(host: Host, plugins: ReturnType<typeof pluginSearch>, law: Law, road: Road, c: Case, mapped: boolean): Promise<Outcome> {
    const ctx = new Ctx(host, plugins, road, `${process.pid}-${++runs}`, mapped);
    try {
        const why = await law.check(ctx, c);
        return { result: why === null ? "holds" : "broken", ...(why === null ? {} : { why }), notes: ctx.notes, asks: ctx.asks };
    } catch (error) {
        return { result: "error", why: String((error as Error).stack ?? error).slice(0, 1500), notes: ctx.notes, asks: ctx.asks };
    } finally {
        await ctx.close();
    }
}

const namesOf = (ops: readonly Op[]) => ops.filter((op) => op.t === "put").map((op) => (op as { rec: { name: string } }).rec.name);
const without = (ops: readonly Op[], gone: Set<string>) => ops.filter((op) => !gone.has(op.t === "put" ? op.rec.name : op.name));

/** Cuts a broken case to a smaller store that still breaks the law: records first (delta debugging), then single statements. */
async function shrink(host: Host, plugins: ReturnType<typeof pluginSearch>, law: Law, road: Road, c: Case, mapped: boolean): Promise<{ c: Case; why: string; tries: number }> {
    const until = Date.now() + Number(args.get("shrink-ms") ?? 240_000);
    let best = c;
    let why = "";
    let tries = 0;
    const breaks = async (candidate: Case): Promise<boolean> => {
        if (Date.now() > until || tries >= 150) return false;
        tries++;
        const outcome = await runCheck(host, plugins, law, road, candidate, mapped);
        if (outcome.result !== "broken") return false;
        why = outcome.why as string;
        best = candidate;
        return true;
    };
    let chunk = Math.max(1, Math.ceil(namesOf(best.ops).length / 2));
    for (;;) {
        let cut = false;
        const names = namesOf(best.ops).filter((name) => !(best.keep ?? []).includes(name));
        for (let at = 0; at < names.length; at += chunk) {
            if (await breaks({ ...best, ops: without(best.ops, new Set(names.slice(at, at + chunk))) })) cut = true;
        }
        if (chunk === 1 && !cut) break;
        if (!cut) chunk = Math.max(1, Math.floor(chunk / 2));
    }
    for (let at = best.ops.length - 1; at >= 0; at--) {
        const op = best.ops[at] as Op;
        if (op.t !== "put") await breaks({ ...best, ops: best.ops.filter((_, i) => i !== at) });
    }
    return { c: best, why, tries };
}

const mix = (a: number, b: number): number => {
    let h = (a ^ Math.imul(b + 1, 0x9e3779b1)) >>> 0;
    h = Math.imul(h ^ (h >>> 16), 0x85ebca6b) >>> 0;
    h = Math.imul(h ^ (h >>> 13), 0xc2b2ae35) >>> 0;
    return (h ^ (h >>> 16)) >>> 0;
};

async function main(): Promise<void> {
    const out = args.get("out");
    const emit = (line: unknown) => {
        const text = JSON.stringify(line);
        if (out) appendFileSync(out, `${text}\n`);
        else console.log(text);
    };
    const laws = args.has("laws") ? LAWS.filter((law) => need("laws").split(",").some((id) => law.id.startsWith(id))) : LAWS;
    const roads = (args.get("roads")?.split(",") as Road[] | undefined) ?? [...ROADS];
    const sizes = (args.get("sizes") ?? "5,8,12,20,40,80").split(",").map(Number);
    const [shard, shards] = (args.get("shard") ?? "0/1").split("/").map(Number) as [number, number];
    const master = Number(args.get("seed") ?? 1);
    knobs.heavy = args.has("heavy");
    const cases = Number(args.get("cases") ?? laws.length * roads.length);
    // A daemon's statements slow down as its store gains workspaces, so a run takes a new data root every `renew` cases.
    const renew = Number(args.get("renew") ?? 15);
    let epoch = 0;
    let inEpoch = 0;
    let host = startHost(`${need("root")}-0`, need("payload"), need("digest"));
    let plugins = pluginSearch(host);
    const tally = new Map<string, { cases: number; broken: number; errors: number }>();
    try {
        const plan: { law: Law; road: Road; size: number; seed: number }[] = [];
        if (args.has("repro")) {
            const [id, road, size, seed] = need("repro").split(":") as [string, Road, string, string];
            plan.push({ law: LAWS.find((law) => law.id.startsWith(id)) as Law, road, size: Number(size), seed: Number(seed) });
        } else {
            for (let i = 0; i < cases; i++) {
                if (i % shards !== shard) continue;
                const law = laws[i % laws.length] as Law;
                const open = law.roads.filter((road) => roads.includes(road));
                if (open.length === 0) continue;
                const seed = mix(master, i);
                plan.push({ law, road: open[Math.floor(i / laws.length) % open.length] as Road, size: sizes[mix(seed, 7) % sizes.length] as number, seed });
            }
        }
        for (const { law, road, size, seed } of plan) {
            if (inEpoch++ >= renew) {
                plugins.close();
                stopHost(host, true);
                host = startHost(`${need("root")}-${++epoch}`, need("payload"), need("digest"));
                plugins = pluginSearch(host);
                inEpoch = 1;
            }
            const started = Date.now();
            const c = law.gen(new Rng(seed), size);
            const mapped = law.mapped === true || seed % 4 === 0;
            const seeded = seedCount();
            const outcome = await runCheck(host, plugins, law, road, c, mapped);
            const line: Record<string, unknown> = { law: law.id, road, size, seed, mapped, ...outcome, statements: seedCount() - seeded, ms: Date.now() - started };
            const key = `${law.id}|${road}`;
            // One cut for each law and road of a run: a law that a road breaks in every case is cut once.
            if (outcome.result === "broken" && !args.has("no-shrink") && !tally.get(key)?.broken) {
                const cut = await shrink(host, plugins, law, road, c, mapped);
                line.shrunk = { records: cut.c.ops.filter((op) => op.t === "put").length, statements: cut.c.ops.length, tries: cut.tries, why: cut.why, case: cut.c };
            }
            emit(line);
            const row = tally.get(key) ?? { cases: 0, broken: 0, errors: 0 };
            row.cases++;
            if (outcome.result === "broken") row.broken++;
            if (outcome.result === "error") row.errors++;
            tally.set(key, row);
        }
    } finally {
        plugins.close();
        stopHost(host, !args.has("keep"));
    }
    for (const [key, row] of [...tally].sort()) console.error(`${key}\t${row.cases}\t${row.broken}\t${row.errors}`);
}

await main();
process.exit(0);
