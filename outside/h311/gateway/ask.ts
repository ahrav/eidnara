import type { Gw } from "./gw.ts";
import { MARKER, record } from "./lib.ts";

export const VERSIONS: Record<string, number[]> = { v1: [1], v2: [1, 2], v2only: [2] };

export const CANDIDATES = [
    { source: "host_records", key: "note-1", revision: 7, fields: [`${MARKER} the staging key rotates on Fridays`] },
    { source: "host_records", key: "note-2", revision: 3, fields: ["tool output of the build", `line 42 says ${MARKER} twice`] },
    { source: "host_records", key: "note-3", revision: 1, fields: [`session note: ${MARKER}`] },
];

export type Json = Record<string, unknown>;

export function bindReq(id: string, version: string, sources: unknown[], operations: string[], extra: Json = {}): Json {
    const bind = {
        request_id: id,
        versions: VERSIONS[version],
        workspace: "ws-h311",
        principal: "p-h311",
        host_session: "s-h311",
        sources,
        operations,
        ...extra,
    };
    return { bind };
}

export function find(id: string, handle: string, sources: string[], query: string, extra: Json = {}): Json {
    return { find: { request_id: id, handle, query, sources, limit: 8, deadline_ms: 5000, ...extra } };
}

export function read(id: string, handle: string, source: string, key: string, revision: number, extra: Json = {}): Json {
    return { read: { request_id: id, handle, source, key, revision, deadline_ms: 5000, ...extra } };
}

export function put(id: string, handle: string, source: string, writeId: string, summary: string, extra: Json = {}): Json {
    const content = { category: "FACT", summary, rationale: "" };
    return { write: { request_id: id, handle, source, write_id: writeId, deadline_ms: 5000, put: { content }, ...extra } };
}

export function offer(id: string, handle: string, parts: Json[], extra: Json = {}): Json {
    return { capture: { request_id: id, handle, deadline_ms: 5000, offer: { parts }, ...extra } };
}

export async function ex(
    gw: Gw,
    act: string,
    version: string,
    what: string,
    request: Json | string,
    timeoutMs = 20_000,
    note?: string,
): Promise<Json | null> {
    const sent = typeof request === "string" ? request : JSON.stringify(request);
    gw.send(sent);
    const got = await gw.answer(timeoutMs);
    const stderr = await gw.stderrNew();
    let parsed: Json | null = null;
    let blocks: string[] | undefined;
    try {
        parsed = got.line === undefined ? null : JSON.parse(got.line);
        const result = parsed?.result as Json | undefined;
        const content = result?.content;
        if (result !== undefined && Array.isArray(content)) {
            blocks = content.map((block: Json) => (block.type === "text" ? String(block.text) : `<${String(block.type)} block>`));
            const structured = result.structuredContent === undefined ? "absent" : "present";
            const flags = `isError=${JSON.stringify(result.isError)} structuredContent=${structured}`;
            note = note === undefined ? flags : `${note}; ${flags}`;
        }
    } catch {
        parsed = null;
    }
    record({ act, version, gateway: gw.name, what, sent, answers: [got.line ?? got.none ?? ""], stderr, blocks, note });
    return parsed;
}

export async function tell(gw: Gw, act: string, version: string, what: string, message: Json): Promise<void> {
    const sent = JSON.stringify(message);
    gw.send(sent);
    const stderr = await gw.stderrNew(200);
    record({ act, version, gateway: gw.name, what, sent, answers: [], stderr, note: "a JSON-RPC notification: no reply is due" });
}

export function call(id: number, name: string, args: Json): Json {
    return { jsonrpc: "2.0", id, method: "tools/call", params: { name, arguments: args } };
}
