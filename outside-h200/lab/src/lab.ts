// lab.ts: the long-lived process of seat h200 (after seat h187's lab). It starts the scripted peers (loopback alone)
// and then runs each step module that appears in <L>/in, in name order, against one shared context, writing the
// step's result to <L>/out/<name>.json. It ends when a step sets ctx.stop.
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { H200Peer, startProduct } from "./lib.ts";

const L = process.env.H200_LAB as string;
const IN = join(L, "in");
const OUT = join(L, "out");
mkdirSync(IN, { recursive: true });
mkdirSync(OUT, { recursive: true });

const ctx: Record<string, unknown> = { S: process.env.H200_S as string, L, stop: false };
ctx.product = await startProduct();
writeFileSync(join(OUT, "_started.json"), JSON.stringify({ pid: process.pid, at: new Date().toISOString() }));

while (!ctx.stop) {
    const next = readdirSync(IN)
        .filter((name) => name.endsWith(".ts") && !existsSync(join(OUT, `${name}.json`)))
        .sort()[0];
    if (next === undefined) {
        await Bun.sleep(300);
        continue;
    }
    const started = Date.now();
    H200Peer.phase = next.replace(/\.ts$/, "");
    let record: Record<string, unknown>;
    try {
        const step = (await import(join(IN, next))) as { default(ctx: unknown): Promise<unknown> };
        record = { ok: true, result: await step.default(ctx) };
    } catch (error) {
        record = { ok: false, error: error instanceof Error ? `${error.message}\n${error.stack}` : String(error) };
    }
    writeFileSync(join(OUT, `${next}.json`), JSON.stringify({ ...record, ms: Date.now() - started, at: new Date().toISOString() }, null, 1));
}
process.exit(0);
