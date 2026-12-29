// s02-probe: one OpenCode session of workspace pa with a rule that the scripted extractor quotes and a plain message;
// what source capture counted, the live descriptors, and the memory rows.
import { kernelRows, setCaptures, typeAll } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";

export default async function (ctx: any) {
    const rule = "Name every scratch file of the corvane ledger with the prefix h227p0rule_.";
    const plain = "h227p0plain the pellam queue was slow on Tuesday, I only mention it.";
    ctx.captures.push({ category: "PROJECT_RULES", quote: rule });
    setCaptures(ctx, ctx.captures);
    const typed = await typeAll(ctx.talkA, [rule, plain]);
    ctx.sessions.p0 = typed.sessionId;
    const counters = await ctx.host.settledSourceCapture();
    const descriptors = await ctx.host.liveSourceDescriptors();
    const rows = await kernelRows(ctx.host, ctx.talkA.identity(typed.sessionId));
    return {
        typed,
        counters,
        descriptors,
        rows: rows.map((row: any) => ({ id: row.object?.object_id, domain: row.object?.domain_id, visibility: row.visibility, summary: row.decision?.payload?.summary })),
    };
}
