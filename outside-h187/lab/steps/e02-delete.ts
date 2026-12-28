// e02-delete: the person deletes OpenCode sessions of three weeks ago where the plugin is on: the folded session (its
// summaries), the session of the typed rules, and the session whose messages waited. H187_DELETE lists the ids.
export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const listed = await ctx.ocClient.session.list({ query: { directory: ctx.pa } });
    out.listed = (listed.data ?? []).map((s: any) => `${s.id} ${s.title}`).slice(0, 20);
    for (const id of (ctx.deleteIds as string[])) {
        const deleted = await ctx.ocClient.session.delete({ path: { id } });
        out[id] = JSON.stringify(deleted.data ?? deleted.error).slice(0, 200);
    }
    await Bun.sleep(4000);
    out.statusAfter = await ctx.ocCommand("eidnara-status", "");
    out.listAfter = await ctx.ocCommand("eidnara-memory-mark", "list");
    return out;
}
