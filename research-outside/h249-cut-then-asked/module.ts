// module.ts: seat h249's driver for calls that the plugin sends over its module transport (no kernel client):
// the note tool's facade and a session's delete. One JSON line: what the daemon answered.
//
//   bun module.ts <connection.json> <projectRoot> <sessionId> note <commandId> '<json arguments>' [abortMs]
//   bun module.ts <connection.json> <projectRoot> <sessionId> delete-session
//   bun module.ts <connection.json> <projectRoot> <sessionId> raw <method> '<json body>'
const REPO = "/data/tsw/checkout/packages/opencode-plugin/src";
const { createHostModuleClient } = await import(`${REPO}/hooks/context/module-transport.ts`);
const { resolveProjectIdentityForSession } = await import(
    `${REPO}/features/context/project-identity.ts`
);

const [connectionFile, projectRoot, sessionId, kind, ...rest] = process.argv.slice(2);
const client = createHostModuleClient(connectionFile);
const started = performance.now();
let line: Record<string, unknown>;
try {
    if (kind === "note") {
        const [commandId, json, abortMs] = rest;
        const controller = new AbortController();
        if (abortMs !== undefined) setTimeout(() => controller.abort(), Number(abortMs));
        const answer = await client.call({
            sessionId,
            projectRoot,
            method: "eidnara_note",
            signal: controller.signal,
            body: {
                name: "eidnara_note",
                arguments: {
                    command_id: commandId,
                    memory_project: resolveProjectIdentityForSession(projectRoot, false),
                    ...JSON.parse(json),
                },
            },
        });
        line = { answer };
    } else if (kind === "delete-session") {
        await client.deleteSession(sessionId, projectRoot);
        line = { answer: "session.delete returned" };
    } else {
        const [method, json] = rest;
        const answer = await client.call({ sessionId, projectRoot, method, body: JSON.parse(json) });
        line = { answer };
    }
} catch (error) {
    line = { threw: String(error), code: (error as { code?: string }).code, kind: (error as { kind?: string }).kind };
}
console.log(JSON.stringify({ ...line, elapsed_ms: Math.round(performance.now() - started) }));
client.disconnect();
process.exit(0);
