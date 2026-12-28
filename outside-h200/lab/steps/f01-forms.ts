// f01-forms: one Pi session in which the person types one rule for each of twenty key shapes, and one message with
// a made-up private-key block. What each stored rule reads, and what the person is told.
import { join } from "node:path";
import { FORMS, PEM_MESSAGE, rule } from "/home/tsw/research/outside/lab/src/forms.ts";
import { kernelRows, mkPiEnv, piTalk, settled } from "/home/tsw/research/outside/lab/src/lib.ts";

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    ctx.piEnvA = mkPiEnv(join(ctx.S, `${ctx.root}-pi-a`), ctx.pa);
    ctx.piTalkA = piTalk(ctx.product.peers, ctx.piEnvA, ctx.host);
    const sessionId = await ctx.piTalkA.open();
    ctx.piSessionA = sessionId;
    for (const form of FORMS) await ctx.piTalkA.prompt(rule(form));
    await ctx.piTalkA.prompt(PEM_MESSAGE);
    out.capture = await settled(ctx.piTalkA, sessionId, 60_000).catch(async () => ctx.host.contextRequest(ctx.piTalkA.identity(sessionId), { method: "memory.capture.status", session_id: sessionId }));
    out.said = [...ctx.piTalkA.said];
    const rows = await kernelRows(ctx.host, ctx.piTalkA.identity(sessionId));
    const stored = rows.map((row: any) => `${row.object?.object_id} ${row.decision?.payload?.summary ?? ""}`).filter((line: string) => line.startsWith("mem_"));
    out.stored = FORMS.map((form) => `${form.name}: ${stored.find((line: string) => line.includes(`(form ${form.name})`)) ?? "NOT STORED"}`);
    out.status = (await ctx.piTalkA.command("/eidnara-status")).said.join("\n").split("\n").filter((line: string) => /Memor|wait|read for/i.test(line));
    return out;
}
