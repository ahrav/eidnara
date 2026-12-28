import { join } from "node:path";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call";
import { kernelRows } from "/home/tsw/research/outside/lab/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const ids = ctx.ids;
    out.revise = await runScriptedPiToolCall(ctx.piToolA, "eidnara_memory", { action: "revise", objectId: ids.P2, content: "The agent noted that the corvane index shards by tenant, thirty-two shards a region.", category: "ARCHITECTURE" });
    out.archive = await runScriptedPiToolCall(ctx.piToolA, "eidnara_memory", { action: "archive", objectId: ids.P1, reason: "the formatter changed" });
    const pa = join(ctx.S, "pa");
    const rows = (await kernelRows(ctx.host1, { project_root: pa, harness: "pi", session: "h181-lookup-4" })) as any[];
    out.eraseId = rows.find((row) => row.object?.domain_id === "memory" && String(row.decision?.payload?.summary).includes("dovrin reporter under 2 seconds"))?.object?.object_id;
    return out;
}
