// p03-refused: the rule that the store refused: three more typed turns in the same session, the status behind each,
// and the queue's row.
export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const status = () => ctx.host.contextRequest(ctx.piTalkP.identity(ctx.piSessionP), { method: "memory.capture.status", session_id: ctx.piSessionP });
    out.before = await status();
    for (let turn = 1; turn <= 3; turn += 1) {
        await ctx.piTalkP.prompt(`Thanks, go on (${turn}).`);
        await Bun.sleep(4000);
        out[`after turn ${turn}`] = await status();
    }
    out.status = (await ctx.piTalkP.command("/eidnara-status")).said.join("\n").split("\n").filter((line: string) => /Memor|wait|read for/i.test(line));
    out.said = [...ctx.piTalkP.said].filter((line: string) => line.startsWith("[notify") && !line.includes("## Eidnara"));
    return out;
}
