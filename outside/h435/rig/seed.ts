// seed.ts: writes COUNT test memories into one workspace through the documented seeding mode,
// one `eidnara-host gateway --seed` process a statement, PAR at a time. Adapted from seat h420's seed.ts.
// usage: bun seed.ts <root> <workspace> <marker> <start> <count> <par> <out-file> [<author> <own:true|false>]
const [root, workspace, marker, startArg, countArg, parArg, out, author, own] = process.argv.slice(2);
const S = "/data/tsw/tmp/h435-fFtx8a";
const start = Number(startArg);
const count = Number(countArg);
const par = Number(parArg);
const words = ["harbor", "ledger", "beacon", "quarry", "lantern", "orchard", "saddle", "tunnel", "meadow", "anchor"];

function statement(i: number): string {
    const id = String(i).padStart(7, "0");
    const word = words[i % words.length];
    const body: Record<string, unknown> = {
        workspace,
        existing_project: false,
        write: {
            put: {
                name: `${marker}-${id}`,
                memory: {
                    category: "FACT",
                    summary: `${marker} rule ${id}: the ${word} service listens on port ${20000 + (i % 40000)} and rotates its logs weekly u${marker}${id}`,
                    rationale: `stated for ${marker} at step ${id}; the ${word} team asked for it after the outage review and nobody has objected since`,
                    source_kind: "assistant",
                    lineage: "eidnara_memory",
                },
            },
        },
    };
    if (author) {
        body.author = author;
        body.own = own === "true";
    }
    return JSON.stringify(body);
}

let next = start;
let failed = 0;
let busy = 0;
const lines: string[] = [];
async function worker(): Promise<void> {
    for (;;) {
        const i = next;
        if (i >= start + count) return;
        next += 1;
        for (let attempt = 0; attempt < 200; attempt += 1) {
            const child = Bun.spawn([`${S}/rig/host.sh`, root, "gateway", "--seed", statement(i)], {
                stdout: "pipe",
                stderr: "pipe",
            });
            const [text, err, code] = await Promise.all([
                new Response(child.stdout).text(),
                new Response(child.stderr).text(),
                child.exited,
            ]);
            if (code === 0) {
                lines.push(`${i} ${text.trim()}`);
                break;
            }
            if (!err.includes("store_starting") && !err.includes("unavailable") && !err.includes("store_busy")) {
                failed += 1;
                console.error(`statement ${i} failed (${code}): ${err.trim().slice(0, 300)}`);
                break;
            }
            busy += 1;
            await Bun.sleep(50);
        }
    }
}
const t0 = performance.now();
await Promise.all(Array.from({ length: par }, () => worker()));
const ms = performance.now() - t0;
await Bun.write(out, lines.join("\n") + "\n");
console.log(JSON.stringify({ root, workspace, marker, start, count, par, failed, resent: busy, written: lines.length, ms: Math.round(ms), per_s: Math.round((lines.length * 1000) / ms) }));
