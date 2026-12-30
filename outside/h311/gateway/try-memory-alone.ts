// Seat h311: the README's own launch of the tool mode (sources ["memory"] alone) over a seeded memory: memory_find, then memory_read of its result.
// Run from a copy of this directory whose lib.ts names another OUT: export PATH=/opt/node/line-24/bin:$PATH; bun try-memory-alone.ts "$(mktemp -d "$TMPDIR/h311gw.XXXXXX")"
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { type Json, bindReq, call, ex, tell } from "./ask.ts";
import { Gw } from "./gw.ts";
import { CFG, CONTROL, Fixture, HOME, HOST, ROOT, SCRATCH, sleep, startTranscript } from "./lib.ts";

const fixture = new Fixture();
startTranscript("the tool mode launched with memory alone");
await fixture.start();
mkdirSync(join(ROOT, "eidnara"), { recursive: true, mode: 0o700 });
writeFileSync(join(ROOT, "eidnara", "portable-seeding.marker"), "");
const memory = { category: "FACT", summary: `the harbor opens at six ${CONTROL}`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" };
const statement = JSON.stringify({ workspace: "ws-h311", existing_project: false, write: { put: { name: "control", memory } } });
let seeded = "";
for (let attempt = 1; attempt <= 30 && seeded === ""; attempt += 1) {
    const run = spawnSync(HOST, ["gateway", "--seed", statement], { cwd: SCRATCH, env: { XDG_DATA_HOME: ROOT, HOME, XDG_CONFIG_HOME: CFG }, encoding: "utf8", timeout: 60_000 });
    if (run.status === 0) seeded = run.stdout.trim();
    else await sleep(1_000);
}
console.log(`seeded: ${seeded}`);
for (const v of ["v1", "v2"]) {
    const bind = JSON.stringify((bindReq("launch", v, ["memory"], ["find", "read"]) as { bind: Json }).bind);
    const gw = Gw.start(`alone-${v}`, ["--tools", bind]);
    console.log(`launch ${v}: eidnara-host gateway --tools '${bind}'\n  log: ${(await gw.stderrNew(10_000)).join(" | ").slice(0, 400)}`);
    await ex(gw, "init", v, "initialize", { jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h311", version: "0" } } });
    await tell(gw, "init", v, "notifications/initialized", { jsonrpc: "2.0", method: "notifications/initialized" });
    const found = await ex(gw, "find", v, "memory_find of memory for the seeded word", call(2, "memory_find", { query: CONTROL, sources: ["memory"], limit: 5 }));
    const blocks = ((found?.result as Json | undefined)?.content as Json[] | undefined)?.map((block) => String(block.text)) ?? [];
    console.log(`  memory_find blocks: ${JSON.stringify(blocks).slice(0, 900)}`);
    const result = (JSON.parse(blocks[0] ?? "{}") as { results?: Array<{ source: string; key: string; revision: number }> }).results?.[0];
    if (result) {
        const read = await ex(gw, "read", v, "memory_read of that result", call(3, "memory_read", { source: result.source, key: result.key, revision: result.revision }));
        console.log(`  memory_read blocks: ${JSON.stringify(((read?.result as Json | undefined)?.content as Json[] | undefined)?.map((block) => String(block.text)) ?? []).slice(0, 700)}`);
    }
    await gw.close("alone", v);
}
console.log(await fixture.stop());
process.exit(0);
