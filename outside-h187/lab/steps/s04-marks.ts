// s04-marks: the user's mark_stale on two typed rules of each harness (kind 7): Pi's command through its RPC mode,
// OpenCode's command from a session of project pa. The object ids come from the kernel store's file, read without a write.
import { Database } from "bun:sqlite";
import { join } from "node:path";
import { AWS_ENV, MODEL, MODEL_REF } from "@LAB@/lib.ts";
import { PiRpcClient } from "@REPO@/packages/e2e-tests/src/pi-runner/rpc-client";

export async function piCommands(ctx: any, commands: string[], settleMs = 1500): Promise<Record<string, unknown>> {
    const peers = ctx.product.peers;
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
    const out: Record<string, unknown> = {};
    for (const command of commands) {
        const events: string[] = [];
        const off = rpc.onEvent((event: any) => {
            const text = JSON.stringify(event);
            if (event.type !== "message_update") events.push(text.slice(0, 6000));
        });
        const response = await rpc.sendCommand("prompt", { message: command }, { timeoutMs: 60_000 });
        await Bun.sleep(settleMs);
        off();
        out[command] = { response: JSON.stringify(response.data ?? response).slice(0, 300), events: events.filter((text) => !text.includes('"type":"response"')) };
    }
    await rpc.shutdown();
    return out;
}

export default async function (ctx: any) {
    const kernel = join(ctx.dataDir, "eidnara/context/kernel/kernel.sqlite");
    const db = new Database(kernel, { readonly: true });
    const idOf = (needle: string): string => {
        const row = db
            .query("select object_id from decisions where object_id like 'mem_%' and invalidated_commit_seq is null and superseded_by is null and cast(decision_payload as text) like ? limit 1")
            .get(`%${needle}%`) as { object_id?: string } | null;
        return row?.object_id ?? "";
    };
    const ids: Record<string, string> = {};
    for (const tag of ["h187stalepi", "h187staleoc"]) for (const n of [0, 1]) ids[`${tag}00${n}`] = idOf(`${tag}00${n}`);
    db.close();
    const marks: Record<string, unknown> = {};
    marks.pi = await piCommands(ctx, [
        `/eidnara-memory-mark mark_stale ${ids.h187stalepi000} --yes`,
        `/eidnara-memory-mark mark_stale ${ids.h187stalepi001} --yes`,
        "/eidnara-memory-mark list",
    ]);
    const oc = ctx.ocTool;
    const ses = await oc.createSession(ctx.pa);
    const command = async (name: string, args: string) => {
        const { error, response } = await (oc.client.session as any).command({ path: { id: ses }, body: { command: name, arguments: args, model: "mock-anthropic/mock-sonnet" } });
        return `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`.slice(0, 6000);
    };
    ctx.ocCommand = command;
    marks.ocAsk = await command("eidnara-memory-mark", `mark_stale ${ids.h187staleoc000}`);
    marks.oc0 = await command("eidnara-memory-mark", `mark_stale ${ids.h187staleoc000} --yes`);
    marks.oc1 = await command("eidnara-memory-mark", `mark_stale ${ids.h187staleoc001} --yes`);
    marks.ocList = await command("eidnara-memory-mark", "list");
    ctx.markIds = ids;
    return { ids, marks };
}
