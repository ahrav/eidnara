// 04m-marks: the user's marks on typed rules and on a note (mark_stale, explicit_reject): Pi's command through its
// RPC mode, OpenCode's command from a session whose directory is project A. The object ids come from the kernel
// store's file, read without a write.
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { AWS_ENV, MODEL, MODEL_REF } from "@LAB@/lib.ts";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";

export default async function (ctx: any) {
    const kernel = join(ctx.dataDir, "eidnara/context/kernel/kernel.sqlite");
    let db = new Database(kernel, { readonly: true });
    const idOf = (needle: string): string => {
        const row = db
            .query("select object_id from decisions where object_id like 'mem_%' and invalidated_commit_seq is null and superseded_by is null and cast(decision_payload as text) like ? limit 1")
            .get(`%${needle}%`) as { object_id?: string } | null;
        return row?.object_id ?? "";
    };
    const ids: Record<string, string> = {};
    const want = (tag: string, numbers: number[]) => numbers.forEach((n) => (ids[`${tag}${n}`] = idOf(`${tag}${String(n).padStart(3, "0")}`)));
    want("pia", [10, 12, 13, 14, 15, 17, 18, 19, 20]);
    want("oca", [10, 12, 13, 14, 15, 17, 18, 19, 20]);
    ids.pinNote = idOf("note pin011");
    db.close();
    const peers = ctx.product.peers;
    const marks: Record<string, unknown> = {};
    const rpc: any = new PiRpcClient({
        mockProviderURL: peers.sentinel.http1Url,
        env: ctx.piEnvA,
        modelContextLimit: 30_000,
        bedrock: { baseUrl: peers.live.h2Url, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: peers.sentinel.http1Url },
        eidnaraConfig: {
            host: { connection_file: ctx.host.connectionFile },
            history_summarizer: { model: MODEL_REF },
            memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
        },
    } as any);
    await rpc.start();
    const send = async (command: string) => {
        const response = await rpc.sendCommand("prompt", { message: command }, { timeoutMs: 60_000 });
        await Bun.sleep(300);
        return JSON.stringify(response.data ?? response).slice(0, 120);
    };
    for (const n of [10, 12, 13, 14, 15, 17]) marks[`piStale${n}`] = await send(`/eidnara-memory-mark mark_stale ${ids[`pia${n}`]} --yes`);
    for (const n of [18, 19, 20]) marks[`piReject${n}`] = await send(`/eidnara-memory-mark explicit_reject ${ids[`pia${n}`]} --yes`);
    marks.piStaleNote = await send(`/eidnara-memory-mark mark_stale ${ids.pinNote} --yes`);
    await rpc.shutdown();
    const oc = ctx.ocTool;
    const ses = await oc.createSession(join(ctx.S, "pa"));
    const command = async (args: string) => {
        const { error, response } = await (oc.client.session as any).command({ path: { id: ses }, body: { command: "eidnara-memory-mark", arguments: args, model: "mock-anthropic/mock-sonnet" } });
        return `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`.slice(0, 110);
    };
    for (const n of [10, 12, 13, 14, 15, 17]) marks[`ocStale${n}`] = await command(`mark_stale ${ids[`oca${n}`]} --yes`);
    for (const n of [18, 19, 20]) marks[`ocReject${n}`] = await command(`explicit_reject ${ids[`oca${n}`]} --yes`);
    db = new Database(kernel, { readonly: true });
    marks.admissions = db.query("select count(*) as n from admission_decisions").get();
    db.close();
    ctx.markIds = ids;
    return { ids, marks };
}
