export default async function (ctx: any) {
    const oc = ctx.ocTool;
    const ses = await oc.createSession();
    const command = async (args: string) => {
        const { error, response } = await (oc.client.session as any).command({ path: { id: ses }, body: { command: "eidnara-memory-mark", arguments: args, model: "mock-anthropic/mock-sonnet" } });
        return `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`;
    };
    const ids = ctx.ids;
    return {
        list: (await command("list")).slice(0, 700),
        stale1: await command(`mark_stale ${ids.staleTypedOc}`),
        stale2: await command(`mark_stale ${ids.staleTypedOc} --yes`),
        staleTool: await command(`mark_stale ${ids.O1} --yes`),
    };
}
