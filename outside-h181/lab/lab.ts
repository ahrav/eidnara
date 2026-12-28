// lab.ts: the long-lived process of seat h181. It starts the scripted peers of the e2e package (loopback alone) and
// then runs each step module that appears in <S>/lab/in, in name order, against one shared context, writing the
// step's result to <S>/lab/out/<name>.json. The daemons it starts live until the step `zz-stop` runs.
import { existsSync, mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { startBedrockProduct } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/product";

const S = process.env.H181_S as string;
const IN = join(S, "lab", "in");
const OUT = join(S, "lab", "out");
mkdirSync(IN, { recursive: true });
mkdirSync(OUT, { recursive: true });

const ctx: Record<string, unknown> = { S, stop: false };
ctx.product = await startBedrockProduct();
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
    let record: Record<string, unknown>;
    try {
        const step = (await import(join(IN, next))) as { default(ctx: unknown): Promise<unknown> };
        record = { ok: true, result: await step.default(ctx) };
    } catch (error) {
        record = { ok: false, error: error instanceof Error ? `${error.message}\n${error.stack}` : String(error) };
    }
    writeFileSync(
        join(OUT, `${next}.json`),
        JSON.stringify({ ...record, ms: Date.now() - started, at: new Date().toISOString() }, null, 1),
    );
}
process.exit(0);
