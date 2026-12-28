import { createHash } from "node:crypto";

/** The daemon's own paged read of a workspace's memory, newest first, as the gateway's Find scan asks it, with no query. */
export default async function (ctx: any) {
    const root = `/proc/eidnara-workspace/./${createHash("sha256").update("eidnara.portable.workspace.v1").update(Buffer.from([0])).update("ws-scale").digest("hex")}`;
    const out: Record<string, unknown> = {};
    for (const name of ctx.scanNames ?? ["s60a", "s600a", "s6ka"]) {
        const host = ctx.scale[name];
        const runs = [];
        for (let rep = 0; rep < 3; rep++) {
            const identity = { project_root: root, harness: "pi", session: `h181-scan-${name}-${rep}` };
            const started = performance.now();
            let requests = 0;
            let rows = 0;
            let memories = 0;
            let bytes = 0;
            const ids: string[] = [];
            let before: unknown;
            let asOf: unknown;
            for (;;) {
                const body: Record<string, unknown> = { method: "kernel.read", session_id: identity.session, project_root: root, surface: "explicit_search", gated: false };
                if (before !== undefined) {
                    body.as_of = asOf;
                    body.before = before;
                }
                const page = await host.contextRequest(identity, body);
                requests += 1;
                const got = (page.rows ?? []) as any[];
                rows += got.length;
                for (const row of got) {
                    if (row.object?.domain_id !== "memory" || row.object?.object_kind !== "decision") continue;
                    memories += 1;
                    ids.push(row.object.object_id);
                    bytes += JSON.stringify(row.decision?.payload ?? "").length;
                }
                asOf = page.known_as_of;
                if (!page.truncated || !page.next) break;
                before = page.next;
            }
            const scanMs = performance.now() - started;
            // the keys of what was read: the chain lookup a Find makes for its results, 32 ids a call
            let chains = 0;
            for (let at = 0; at < ids.length; at += 32) {
                await host.contextRequest(identity, { method: "kernel.chain", session_id: identity.session, project_root: root, ids: ids.slice(at, at + 32) });
                chains += 1;
            }
            runs.push({ requests, rows, memories, payloadBytes: bytes, scanMs: Math.round(scanMs), chainCalls: chains, totalMs: Math.round(performance.now() - started) });
        }
        out[name] = runs;
    }
    return out;
}
