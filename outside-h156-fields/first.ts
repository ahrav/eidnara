// The first answers of a daemon that has just been started: connection, route, status, one pass of a new session,
// and then a new session's pass every 100 ms until one carries a <project-memory> block (the kernel store is open).
// argv: <harness> <t0 in epoch ms of the start command>
import { firstPass, now, open } from "./lib";
const harness = process.argv[2] ?? "pi";
const started = Number(process.argv[3] ?? Date.now());
const t0 = now();
const s = await open(harness, `h156-first-${harness}-${Date.now()}`);
const t1 = now();
const status = await s.call({ method: "status" });
const t2 = now();
const r = await s.call(firstPass(s, "Please list the open tasks of this week.", "a"));
const t3 = now();
const hasBlock = (x: any) => JSON.stringify(x.operations ?? "").includes("<project-memory>");
const firstHasBlock = hasBlock(r);
await s.close();
let memoryAt = firstHasBlock ? Date.now() : 0;
let polls = 0;
while (memoryAt === 0 && polls < 3000) {
    await new Promise((resolve) => setTimeout(resolve, 100));
    polls++;
    const p = await open(harness, `h156-first-${harness}-${Date.now()}-${polls}`);
    const pass = await p.call(firstPass(p, "Please list the open tasks of this week.", "a"));
    if (hasBlock(pass)) memoryAt = Date.now();
    await p.close();
}
console.log(JSON.stringify({ harness, connect_and_route_ms: +(t1 - t0).toFixed(2), status_ms: +(t2 - t1).toFixed(2),
    first_pass_ms: +(t3 - t2).toFixed(2), first_pass_has_block: firstHasBlock,
    kernel_state_at_first_status: status.kernel?.kernel_state,
    start_to_first_block_ms: memoryAt - started, polls }));
process.exit(0);
