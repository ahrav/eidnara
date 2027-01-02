// Request lines of the portable contract's version 2, as docs/portable-contract.md gives them.
import { Gw, Answer } from "./gw";

let n = 0;
export const rid = (p: string) => `${p}-${process.pid}-${n++}`;

export const bindLine = (o: {
    workspace: string;
    principal: string;
    session?: string;
    sources?: string[];
    operations?: string[];
    versions?: number[];
}) => ({
    bind: {
        request_id: rid("b"),
        versions: o.versions ?? [2],
        workspace: o.workspace,
        principal: o.principal,
        host_session: o.session ?? `hs-${o.principal}`,
        sources: o.sources ?? ["memory"],
        operations: o.operations ?? ["find", "read"],
    },
});

export const reachLine = (handle: string, map: Record<string, string>) => ({
    reach: {
        request_id: rid("h"),
        handle,
        sources: Object.entries(map).map(([source, workspace]) => ({ source, workspace })),
    },
});

export const findLine = (handle: string, query: string, sources: string[], id = rid("f"), deadline = 5000, limit = 32) => ({
    find: { request_id: id, handle, query, sources, limit, deadline_ms: deadline },
});

export const readLine = (handle: string, source: string, key: string, revision: number, id = rid("r"), deadline = 5000) => ({
    read: { request_id: id, handle, source, key, revision, deadline_ms: deadline },
});

export const endLine = (handle: string, source?: string, id = rid("e")) => ({
    end: source === undefined ? { request_id: id, handle } : { request_id: id, handle, source },
});

export const putLine = (handle: string, writeId: string, summary: string, id = rid("w")) => ({
    write: {
        request_id: id,
        handle,
        source: "memory",
        write_id: writeId,
        deadline_ms: 5000,
        put: { content: { category: "FACT", summary, rationale: "" } },
    },
});

export function handleOf(answer: Answer): string {
    const h = answer.json?.handle;
    if (typeof h !== "string") throw new Error(`no handle in ${answer.line.slice(0, 300)}`);
    return h;
}

/** A gateway bound under version 2 with the alias `team` mapped to `granted`. */
export async function grantee(
    root: string,
    o: { own: string; granted: string; principal: string; session?: string; tag?: string; bin?: string; alias?: string; env?: Record<string, string> },
): Promise<{ gw: Gw; handle: string; alias: string }> {
    const alias = o.alias ?? "team";
    const gw = new Gw(root, { tag: o.tag ?? "grantee", bin: o.bin, env: o.env });
    const bound = await gw.ask(
        bindLine({
            workspace: o.own,
            principal: o.principal,
            session: o.session,
            sources: ["memory", alias],
            operations: ["find", "read", "reach", "end"],
        }),
    );
    const handle = handleOf(bound);
    const reached = await gw.ask(reachLine(handle, { [alias]: o.granted }));
    if (reached.json?.outcome !== "reached") throw new Error(`reach: ${reached.line}`);
    return { gw, handle, alias };
}

/** True where a Find's or a Read's answer holds a record of `source`. */
export function holds(answer: Answer, source: string): boolean {
    const j = answer.json;
    if (!j) return false;
    if (Array.isArray(j.results)) return j.results.some((r: any) => r.source === source);
    return j.outcome === "content" || j.content !== undefined;
}

export function stats(xs: number[]) {
    const s = [...xs].sort((a, b) => a - b);
    const q = (p: number) => s[Math.min(s.length - 1, Math.floor(p * s.length))];
    return { n: s.length, min: s[0], median: q(0.5), p95: q(0.95), max: s[s.length - 1] };
}
