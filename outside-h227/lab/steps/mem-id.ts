// mem-id: the memory rows of workspace pa whose text holds the rule's word of the state @1@.
import { kernelRows } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";

export default async function (ctx: any) {
    const session = ctx.sessions["@1@"].victim as string;
    const rows = await kernelRows(ctx.host, ctx.talkA.identity(session));
    return rows
        .filter((row: any) => String(row.decision?.payload?.summary ?? "").includes("h227@1@rule"))
        .map((row: any) => ({ id: row.object?.object_id, domain: row.object?.domain_id, visibility: row.visibility, summary: row.decision?.payload?.summary }));
}
