// 04-tools: notes the agent writes through the memory tool (create, revise, archive, merge, a rejected approach) in
// Pi and OpenCode over the e2e package's scripted Anthropic mock, then marks by the user's command. After h181's step 04.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { createdId } from "@REPO@/packages/e2e-tests/src/memory-tool-results";
import { PiTestHarness } from "@REPO@/packages/e2e-tests/src/pi-harness";
import { RustTestHarness } from "@REPO@/packages/e2e-tests/src/rust-harness";
import { runScriptedPiToolCall } from "@REPO@/packages/e2e-tests/src/scripted-pi-tool-call";
import { runScriptedToolCall } from "@REPO@/packages/e2e-tests/src/scripted-tool-call";
import { mkOcEnv, mkPiEnv } from "@LAB@/lib.ts";

const MEMORY_OFF = { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };
const NOTES = Number(process.env.H184_NOTES ?? 30);
const CATEGORIES = ["PROJECT_RULES", "ARCHITECTURE", "CONSTRAINTS", "CONFIG_VALUES", "NAMING"];

export default async function (ctx: any) {
    const root = process.env.H184_ROOT as string;
    const out: Record<string, unknown> = {};
    const log: string[] = [];
    const host = ctx.host;
    const pa = join(ctx.S, "pa");
    const pb = join(ctx.S, "pb");
    const ids: Record<string, string> = {};
    const create = (content: string, category: string) => ({ action: "create", content, category });
    const note = (tag: string, n: number) => `The agent noted that the ${tag} batch ${n} of the fenwick console keeps ${100 + n} rows a page (note ${tag}${String(n).padStart(3, "0")}).`;

    const piEnvA = mkPiEnv(join(ctx.S, `${root}-pit-a`), pa);
    const piA = await PiTestHarness.create({ env: piEnvA, eidnaraConfig: { host: { connection_file: host.connectionFile }, memory: MEMORY_OFF } } as any);
    const pi = async (h: any, input: Record<string, unknown>) => {
        const text = await runScriptedPiToolCall(h, "eidnara_memory", input);
        log.push(`pi ${JSON.stringify(input).slice(0, 120)} => ${String(text).slice(0, 200)}`);
        return String(text);
    };
    for (let n = 0; n < NOTES; n += 1) ids[`P${n}`] = createdId(await pi(piA, create(note("pin", n), CATEGORIES[n % 5] as string)));
    out.piAnti = await pi(piA, { action: "create", category: "REJECTED_APPROACH", antiMemory: { trigger: "speeding up the marrow pipeline", rejectedStrategy: "caching sifter output in the velkar session cache", rejectionReason: "the sifter output is larger than the cache's entry bound", saferAlternative: "write sifter output to the tamsin-archive bucket" } });
    for (const n of [0, 1, 2, 3, 4]) out[`piRevise${n}`] = (await pi(piA, { action: "revise", objectId: ids[`P${n}`], content: `${note("pin", n)} Revised: ${200 + n} rows.`, category: CATEGORIES[n % 5] })).slice(0, 200);
    for (const n of [5, 6, 7]) out[`piArchive${n}`] = (await pi(piA, { action: "archive", objectId: ids[`P${n}`], reason: "the console was renamed" })).slice(0, 200);
    out.piMerge = (await pi(piA, { action: "merge", objectIds: [ids.P8, ids.P9], content: note("pin", 8), category: CATEGORIES[3] })).slice(0, 200);
    const piEnvB = mkPiEnv(join(ctx.S, `${root}-pit-b`), pb);
    const piB = await PiTestHarness.create({ env: piEnvB, eidnaraConfig: { host: { connection_file: host.connectionFile }, memory: MEMORY_OFF } } as any);
    for (let n = 0; n < 5; n += 1) ids[`PB${n}`] = createdId(await pi(piB, create(note("pbn", n), CATEGORIES[n % 5] as string)));

    const ocEnv = mkOcEnv(join(ctx.S, `${root}-oc-2`), join(ctx.S, `${root}-oc-2`, "data"), pa);
    mkdirSync(join(ocEnv.dataDir, "eidnara"), { recursive: true });
    const oc = await (RustTestHarness as any).createWithHost({ env: ocEnv, eidnaraConfig: { memory: { auto_capture: false, auto_search: { enabled: false } } } }, async () => ({
        connectionFile: host.connectionFile,
        hostLog: () => host.hostLog(),
        stop: async () => undefined,
    }));
    ctx.ocTool = oc;
    const sesA = await oc.createSession();
    const sesB = await oc.createSession(pb);
    const octool = async (session: string, input: Record<string, unknown>) => {
        const text = (await runScriptedToolCall(oc, session, { tool: "eidnara_memory", input, prompt: "Record this." } as any)).resultText;
        log.push(`oc ${JSON.stringify(input).slice(0, 120)} => ${String(text).slice(0, 200)}`);
        return String(text);
    };
    for (let n = 0; n < NOTES; n += 1) ids[`O${n}`] = createdId(await octool(sesA, create(note("ocn", n), CATEGORIES[n % 5] as string)));
    out.ocAnti = await octool(sesA, { action: "create", category: "REJECTED_APPROACH", antiMemory: { trigger: "making the dovrin reporter faster", rejectedStrategy: "reading the mistral table directly", rejectionReason: "the mistral table is not kept in step with the yarrow log" } });
    for (const n of [0, 1, 2, 3, 4]) out[`ocRevise${n}`] = (await octool(sesA, { action: "revise", objectId: ids[`O${n}`], content: `${note("ocn", n)} Revised: ${300 + n} rows.`, category: CATEGORIES[n % 5] })).slice(0, 200);
    for (const n of [5, 6, 7]) out[`ocArchive${n}`] = (await octool(sesA, { action: "archive", objectId: ids[`O${n}`], reason: "the console was dropped" })).slice(0, 200);
    for (let n = 0; n < 5; n += 1) ids[`OB${n}`] = createdId(await octool(sesB, create(note("obn", n), CATEGORIES[n % 5] as string)));

    // The Pi harnesses of this step end here, so that each gives its connection of the daemon's five back.
    await piA.dispose().catch(() => undefined);
    await piB.dispose().catch(() => undefined);
    ctx.ids = ids;
    return { out, count: Object.keys(ids).length, log: log.slice(0, 3).concat(log.slice(-3)) };
}
