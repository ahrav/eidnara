// c01-list: the person asks where the pasted values stand, by the one surface the README names for it:
// /eidnara-memory-mark list, with a page number or words to look for, in Pi and in OpenCode; and /eidnara-status.
export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const asks = ["list", "list 2", "list 3", "list Quandtborg", "list jenkins", "list sk-H200madeUp", "list REDACTED", "list AKIA·MADEUPSEATH2ZPBQ"];
    const pi: Record<string, unknown> = {};
    for (const ask of asks) pi[ask] = (await ctx.piTalkA.command(`/eidnara-memory-mark ${ask}`)).said;
    pi.status = (await ctx.piTalkA.command("/eidnara-status")).said;
    out.pi = pi;
    const oc: Record<string, unknown> = {};
    for (const ask of asks) oc[ask] = await ctx.ocTalkA.command("eidnara-memory-mark", ask);
    oc.status = await ctx.ocTalkA.command("eidnara-status", "");
    out.oc = oc;
    return out;
}
