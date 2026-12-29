// seed30-many: H268_SEED_N memories written through the gateway's seeding mode (`eidnara-host gateway --seed`, test
// support that acts where its marker file stands) into a workspace of their own, four at a time, each with a summary
// of made-up words; then the wait until the search projection stands at the Kernel's tip.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { waitForSearchCaughtUp } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";

const HOST = "/data/tsw/checkout/target/release/eidnara-host";
const SYLLABLES = ["ka", "ro", "mi", "ten", "vu", "sol", "bra", "dex", "lin", "pho", "gar", "wit", "zen", "qua", "nor", "jub"];
const word = (n: number): string => [0, 1, 2, 3].map((i) => SYLLABLES[(n >> (4 * i)) & 15]).join("");

export default async function (ctx: any) {
    const total = Number(process.env.H268_SEED_N ?? 2000);
    const env = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: ctx.dataDir, HOME: join(ctx.S, `${ctx.root}-home`) };
    mkdirSync(join(ctx.dataDir, "eidnara"), { recursive: true });
    writeFileSync(join(ctx.dataDir, "eidnara", "portable-seeding.marker"), "");
    const started = Date.now();
    let next = 0;
    let done = 0;
    let failed = 0;
    const samples: string[] = [];
    const one = (n: number) =>
        new Promise<void>((resolve) => {
            const statement = JSON.stringify({
                workspace: process.env.H268_SEED_PROJECT ? "ws-h268" : "ws-big",
                ...(process.env.H268_SEED_PROJECT ? { directory: ctx.pa, existing_project: true } : { existing_project: false }),
                write: { put: { name: `big-${n}`, memory: { category: "FACT", summary: `The ${word(n)} depot ships ${word(n * 7 + 3)} crates through the ${word(n * 13 + 5)} gate on day ${n}.`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } },
            });
            const child = spawn(HOST, ["gateway", "--seed", statement], { env, stdio: ["ignore", "pipe", "pipe"] });
            let output = "";
            child.stdout.on("data", (chunk: Buffer) => (output += chunk.toString("utf8")));
            child.stderr.on("data", (chunk: Buffer) => (output += chunk.toString("utf8")));
            child.once("exit", (code) => {
                if (code === 0) done += 1;
                else failed += 1;
                if (samples.length < 4 || (code !== 0 && samples.length < 12)) samples.push(`${n}: exit ${code} ${output.trim().slice(0, 200)}`);
                resolve();
            });
        });
    const worker = async () => {
        while (next < total) {
            const n = next;
            next += 1;
            await one(n);
        }
    };
    await Promise.all([worker(), worker(), worker(), worker()]);
    const seedMs = Date.now() - started;
    const caughtUp = await waitForSearchCaughtUp(ctx.host, ctx.pa, "h268-seed", 600_000).then(() => "caught up", (error: unknown) => `not caught up: ${String(error).slice(0, 300)}`);
    const status = spawnSync(HOST, ["search", "status"], { encoding: "utf8", env, timeout: 60_000 }).stdout.trim();
    return { total, done, failed, seedMs, samples, caughtUp, caughtUpMs: Date.now() - started - seedMs, status };
}
