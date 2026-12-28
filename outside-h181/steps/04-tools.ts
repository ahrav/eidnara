import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { createdId } from "/data/tsw/checkout/packages/e2e-tests/src/memory-tool-results";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { childEnv, PI_CLI } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call";
import { runScriptedToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-tool-call";
import { kernelRows, mkOcEnv, mkPiEnv } from "/home/tsw/research/outside/lab/lib.ts";

const MEMORY_OFF = { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    const log: string[] = [];
    const host = ctx.host1;
    const pa = join(ctx.S, "pa");
    const pb = join(ctx.S, "pb");

    // Pi with the scripted Anthropic mock of the e2e package, on project A and on project B.
    const piEnvA = mkPiEnv(join(ctx.S, "pit-a"), pa);
    const piA = await PiTestHarness.create({ env: piEnvA, eidnaraConfig: { host: { connection_file: host.connectionFile }, memory: MEMORY_OFF } });
    ctx.piToolA = piA;
    const pi = async (h: PiTestHarness, input: Record<string, unknown>) => {
        const text = await runScriptedPiToolCall(h, "eidnara_memory", input);
        log.push(`pi ${JSON.stringify(input).slice(0, 160)} => ${text.slice(0, 300)}`);
        return text;
    };
    const create = (content: string, category: string) => ({ action: "create", content, category });
    const ids: Record<string, string> = {};
    ids.P1 = createdId(await pi(piA, create("The agent noted that the brindle gateway formats code with the tool rustfmt-nightly.", "PROJECT_RULES")));
    ids.P2 = createdId(await pi(piA, create("The agent noted that the corvane index shards by tenant, sixteen shards a region.", "ARCHITECTURE")));
    ids.P3 = createdId(await pi(piA, create("The agent noted that the thessaly worker may hold at most 512 MiB.", "CONSTRAINTS")));
    ids.P4 = createdId(await pi(piA, create("The agent noted that the harlow export runs at 02:30 UTC.", "CONFIG_VALUES")));
    ids.P5 = createdId(await pi(piA, create("The agent noted that the dead letters of the dunmore queue go to dunmore_dlq.", "NAMING")));
    out.P6 = await pi(piA, {
        action: "create",
        category: "REJECTED_APPROACH",
        antiMemory: {
            trigger: "speeding up the marrow pipeline",
            rejectedStrategy: "caching sifter output in the velkar session cache",
            rejectionReason: "the sifter output is larger than the cache's entry bound",
            saferAlternative: "write sifter output to the tamsin-archive bucket",
        },
    });
    ids.P7 = createdId(await pi(piA, create("x > y ; p < q", "PROJECT_RULES")));
    ids.P8 = createdId(await pi(piA, create("The agent noted that the fenwick dashboard polls every 30 seconds.", "CONFIG_VALUES")));
    ids.P9 = createdId(await pi(piA, create("The agent noted that the fenwick dashboard refreshes each half minute.", "CONFIG_VALUES")));
    out.P3r1 = await pi(piA, { action: "revise", objectId: ids.P3, content: "The agent noted that the thessaly worker may hold at most 768 MiB.", category: "CONSTRAINTS" });
    const p3r1 = /"objectId":"(mem_[0-9a-f]{32})"/.exec(String(out.P3r1))?.[1];
    if (p3r1) {
        ids.P3r1 = p3r1;
        out.P3r2 = await pi(piA, { action: "revise", objectId: p3r1, content: "The agent noted that the thessaly worker may hold at most 1024 MiB.", category: "CONSTRAINTS" });
    }
    out.P4r1 = await pi(piA, { action: "revise", objectId: ids.P4, content: "The agent noted that the harlow export runs at 03:15 UTC.", category: "CONFIG_VALUES" });
    out.P5archive = await pi(piA, { action: "archive", objectId: ids.P5, reason: "the queue was renamed" });
    out.P89merge = await pi(piA, { action: "merge", objectIds: [ids.P8, ids.P9], content: "The agent noted that the fenwick dashboard polls every 30 seconds.", category: "CONFIG_VALUES" });

    const piEnvB = mkPiEnv(join(ctx.S, "pit-b"), pb);
    const piB = await PiTestHarness.create({ env: piEnvB, eidnaraConfig: { host: { connection_file: host.connectionFile }, memory: MEMORY_OFF } });
    ctx.piToolB = piB;
    ids.B1 = createdId(await pi(piB, create("The agent noted that the second project's halden relay drops frames above 4 MiB.", "CONSTRAINTS")));
    ids.B2 = createdId(await pi(piB, create("The agent noted that the second project's ombrel journal rotates daily.", "CONFIG_VALUES")));

    // OpenCode with the scripted Anthropic mock, on project A and (by the session's directory) on project B.
    const ocEnv = mkOcEnv(join(ctx.S, "oc-2"), join(ctx.S, "oc-2", "data"), pa);
    mkdirSync(join(ocEnv.dataDir, "eidnara"), { recursive: true });
    const oc = await RustTestHarness.createWithHost({ env: ocEnv, eidnaraConfig: { memory: { auto_capture: false, auto_search: { enabled: false } } } }, async () => ({
        connectionFile: host.connectionFile,
        hostLog: () => host.hostLog(),
        stop: async () => undefined,
    }));
    ctx.ocTool = oc;
    const sesA = await oc.createSession();
    const sesB = await oc.createSession(pb);
    out.ocSessions = { sesA, sesB };
    const octool = async (session: string, input: Record<string, unknown>) => {
        const text = (await runScriptedToolCall(oc, session, { tool: "eidnara_memory", input, prompt: "Record this." })).resultText;
        log.push(`oc ${JSON.stringify(input).slice(0, 160)} => ${text.slice(0, 300)}`);
        return text;
    };
    ids.O1 = createdId(await octool(sesA, create("The agent noted that the orrin console lints with the preset kest-strict.", "PROJECT_RULES")));
    ids.O2 = createdId(await octool(sesA, create("The agent noted that the verran router keeps 3 replicas.", "ARCHITECTURE")));
    ids.O3 = createdId(await octool(sesA, create("The agent noted that the ashby store refuses a row above 64 KiB.", "CONSTRAINTS")));
    ids.O4 = createdId(await octool(sesA, create("The agent noted that the tindal digest is sent on Mondays.", "CONFIG_VALUES")));
    ids.O5 = createdId(await octool(sesA, create("The agent noted that the calder topic's schema is named calder_v3.", "NAMING")));
    out.O6 = await octool(sesA, {
        action: "create",
        category: "REJECTED_APPROACH",
        antiMemory: {
            trigger: "making the dovrin reporter faster",
            rejectedStrategy: "reading the mistral table directly",
            rejectionReason: "the mistral table is not kept in step with the yarrow log",
        },
    });
    ids.O7 = createdId(await octool(sesA, create("The agent noted the made-up phrase quillon-parsnip-41 of the sorrel worker.", "CONFIG_VALUES")));
    out.O2r1 = await octool(sesA, { action: "revise", objectId: ids.O2, content: "The agent noted that the verran router keeps 5 replicas.", category: "ARCHITECTURE" });
    out.O4archive = await octool(sesA, { action: "archive", objectId: ids.O4, reason: "the digest was dropped" });
    ids.OB1 = createdId(await octool(sesB, create("The agent noted that the second project's kellan mirror lags by up to 12 seconds.", "CONSTRAINTS")));
    ids.OB2 = createdId(await octool(sesB, create("The agent noted that the second project's tessel engine caches a chart for an hour.", "CONFIG_VALUES")));

    // The object ids of typed rules, by their text, for the marks.
    const rows = (await kernelRows(host, { project_root: pa, harness: "pi", session: "h181-lookup" })) as any[];
    const idOf = (needle: string) =>
        rows.find((row) => row.object?.domain_id === "memory" && String(row.decision?.payload?.summary).includes(needle))?.object?.object_id as string | undefined;
    ids.staleTypedPi = idOf("brindle gateway under 80 lines") ?? "";
    ids.rejectTypedPi = idOf("marrow pipeline the sifter") ?? "";
    ids.staleTypedOc = idOf("orrin console begin with the word spec_") ?? "";
    ids.eraseTyped = idOf("fraxil compactor") ?? "";

    // A command typed in Pi, as `pi -p` runs it.
    const printed = (env: any, command: string) =>
        new Promise<string>((resolve) => {
            const child = spawn("node", [PI_CLI as string, "--no-extensions", "--extension", env.pluginDir, "--no-skills", "--no-prompt-templates", "--no-themes", "--model", "anthropic/claude-haiku-4-5", "--api-key", "test-key-not-real", "-p", command], { cwd: env.workdir, env: childEnv(env), stdio: ["ignore", "pipe", "pipe"] });
            let text = "";
            child.stdout.on("data", (chunk) => (text += String(chunk)));
            child.stderr.on("data", (chunk) => (text += String(chunk)));
            const timer = setTimeout(() => child.kill("SIGKILL"), 60_000);
            child.once("close", () => {
                clearTimeout(timer);
                resolve(text);
            });
        });
    const marks: Record<string, string> = {};
    marks.piList = (await printed(piEnvA, "/eidnara-memory-mark list")).slice(0, 1500);
    marks.piStale1 = await printed(piEnvA, `/eidnara-memory-mark mark_stale ${ids.staleTypedPi}`);
    marks.piStale2 = await printed(piEnvA, `/eidnara-memory-mark mark_stale ${ids.staleTypedPi} --yes`);
    marks.piReject1 = await printed(piEnvA, `/eidnara-memory-mark explicit_reject ${ids.rejectTypedPi}`);
    marks.piReject2 = await printed(piEnvA, `/eidnara-memory-mark explicit_reject ${ids.rejectTypedPi} --yes`);
    marks.piStaleTool = await printed(piEnvA, `/eidnara-memory-mark mark_stale ${ids.P1} --yes`);
    const command = async (session: string, args: string) => {
        const { error } = await (oc.client.session as any).command({ path: { id: session }, body: { command: "eidnara-memory-mark", arguments: args, model: "mock-anthropic/mock" } });
        return String(typeof error === "string" ? error : JSON.stringify(error));
    };
    marks.ocStale1 = await command(sesA, `mark_stale ${ids.staleTypedOc}`);
    marks.ocStale2 = await command(sesA, `mark_stale ${ids.staleTypedOc} --yes`);
    marks.ocStaleTool = await command(sesA, `mark_stale ${ids.O1} --yes`);
    out.ids = ids;
    out.marks = marks;
    out.log = log;
    ctx.ids = ids;
    return out;
}
