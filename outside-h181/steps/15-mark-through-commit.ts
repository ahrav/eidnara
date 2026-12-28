import { createHash } from "node:crypto";
import { join } from "node:path";

/** Whether the daemon lets a commit of a gateway's kind carry a stale mark onto a record a write made. */
export default async function (ctx: any) {
    const dump = JSON.parse(await Bun.file("/home/tsw/research/outside/run1/dump-r2.after-principals.json").text());
    const root = join(ctx.S, "m2", "pa");
    const targets = dump.records.filter((r: any) => r.object.invalidated_commit_seq === null && /ibsen team owns|brindle gateway under 80 lines|orrin console begin with the word spec_|orrin console lints/.test(r.summary ?? "") && r.created.actor === "p-one" && r.project_digest !== null);
    const out: unknown[] = [];
    const identity = { project_root: root, harness: "pi", session: "h181-mark-probe" };
    let n = 0;
    for (const [sourceKind, actor, target] of [
        ["assistant", "p-one", targets[0]],
        ["user", "p-one", targets[1]],
        ["user", "user:pi", targets[2]],
    ] as const) {
        if (!target) continue;
        const operations = [{ op: "disposition", object_id: target.object_id, event: "mark_stale" }];
        const digest = (text: string) => createHash("sha256").update(text).digest("hex");
        const body = {
            method: "kernel.commit",
            session_id: identity.session,
            project_root: root,
            intent: { producer: "portable_write", operation_key: digest(`h181-mark-${++n}-${target.object_id}`), request_digest: digest(JSON.stringify({ actor, operations, source_kind: sourceKind })), actor, cause: "portable_write" },
            tokens: [],
            operations,
            source_kind: sourceKind,
        };
        let answer: unknown;
        try {
            answer = await ctx.host2.contextRequest(identity, body);
        } catch (error) {
            answer = `threw: ${error instanceof Error ? error.message.slice(0, 600) : String(error)}`;
        }
        out.push({ sourceKind, actor, object: target.object_id, summary: String(target.summary).slice(0, 60), project: target.project_digest.slice(0, 8), answer });
    }
    return out;
}
