// One request of a plugin's kind over a context route: the route names the project root, the harness and the session.
// usage: bun wire.ts <connection.json> <project root> <harness> <session> <body json> [principal]
import { join, resolve } from "node:path";

const REPO = process.env.H287_REPO ?? "";
const [connectionFile, projectRoot, harness, session, bodyText, principal] = process.argv.slice(2);
if (!connectionFile || !projectRoot || !harness || !session || !bodyText) throw new Error("usage");
const { dialDaemon } = await import(join(REPO, "packages/e2e-tests/src/rust-runner/dial.ts"));
const identity = { project_root: resolve(projectRoot), harness, session, ...(principal ? { principal } : {}) };
const client = await dialDaemon({ connectionFile, identity, targetKind: "tool_provider" });
try {
    const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
    try {
        const body = JSON.parse(bodyText) as Record<string, unknown>;
        const answer = await client.request(route, { ...body, session_id: session });
        console.log(JSON.stringify(answer));
    } catch (error) {
        console.log(JSON.stringify({ error: String(error), code: (error as { code?: unknown }).code, kind: (error as { kind?: unknown }).kind }));
    } finally {
        await client.closeRoute(route).catch(() => undefined);
    }
} finally {
    await client.closeAsync().catch(() => undefined);
}
process.exit(0);
