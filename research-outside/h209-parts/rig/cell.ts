// Seat h209 (outside, explore, fields): one cell of "a message part that is not text".
// One session of 20 turns with one fold through a real harness (Pi over RPC or `opencode serve`), with the
// product in it (arm on) or the harness alone (arm none). Turn 4 lays one kind of part. Every model call of
// the harness and of the daemon's model children is answered by the seat's meter (meter.mjs).
//   cd <checkout> && bun <rig>/cell.ts --harness pi|opencode --arm on|none --kind <kind> --out <dir> --port <base>
// After seat h191's run.ts and seat h201's cell.ts, on the repository's own test scaffolding.
import { spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "../../../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { createIsolatedEnv, spawnOpencode } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcProcess } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { childEnv, createPiIsolatedEnv, PI_CLI, writeConfigs } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const arm = arg("arm") as "on" | "src" | "none";
const kind = arg("kind");
const out = arg("out");
const base = Number(arg("port"));
const turnsTotal = Number(arg("turns", "20"));
const rig = import.meta.dir;
const contentSource = arg("content");
const fixtureBin = arg("fixture", join(import.meta.dir, "../../../target/release/examples/direct_host_fixture"));
mkdirSync(join(out, "dumps"), { recursive: true });
const cell = `${harness}-${kind}-${arm}`;
const note = (line: string) => {
    const text = `[${cell}] ${new Date().toISOString()} ${line}`;
    console.log(text);
    try {
        writeFileSync(join(out, "driver.log"), `${text}\n`, { flag: "a" });
    } catch {}
};
const save = (name: string, value: unknown) => writeFileSync(join(out, name), typeof value === "string" ? value : JSON.stringify(value, null, 2));

const DOOR = {
    mainH1: `http://127.0.0.1:${base + 1}`,
    mainH2: `http://127.0.0.1:${base + 2}`,
    closureH1: `http://127.0.0.1:${base + 3}`,
    closureH2: `http://127.0.0.1:${base + 4}`,
    sentinel: `http://127.0.0.1:${base + 5}`,
};
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const MODEL_REF = `amazon-bedrock/${MODEL}`;
// Made-up values in the shape of a provider's keys: the scripted model checks none of them.
const CREDENTIALS = { accessKeyId: "AKIDSEATH209FIXTURE0", secretAccessKey: "seat-h209/fixture+secret/not-real", sessionToken: "seat-h209-fixture-session-token", region: "us-east-1" };
const AWS_ENV: Record<string, string> = {
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
};

// The meter of this cell.
const controlFile = join(out, "control.json");
const meterLog = join(out, "meter.jsonl");
const setControl = (value: Record<string, unknown>) => writeFileSync(controlFile, JSON.stringify(value));
setControl({ turn: 0, harnessTurnInputTokens: 3_000 });
const meter = spawn("node", [join(rig, "meter.mjs"), String(base), meterLog, controlFile, join(out, "dumps")], { stdio: ["ignore", "pipe", "pipe"] });
let meterErr = "";
process.on("exit", () => meter.kill());
meter.stderr?.on("data", (d) => {
    meterErr += String(d);
});
await new Promise<void>((done, fail) => {
    meter.stdout?.once("data", () => done());
    meter.once("exit", (code) => fail(new Error(`meter exited ${code}: ${meterErr}`)));
    setTimeout(() => fail(new Error("meter did not start")), 15_000);
});
note(`meter up on ${base}`);

// The harness and, for the arm with the product, the daemon.
const memory = { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };
const sourceCapture = arm === "src" ? { source_capture: { enabled: true } } : {};
const eidnaraConfig = { execute_threshold_percentage: Number(arg("threshold", "25")), history_summarizer: { model: MODEL_REF }, memory, ...sourceCapture };
const contextLimit = Number(arg("window", "30000"));
const threshold = Number(arg("threshold", "25"));
const statedByBytes = arg("stated", "script") === "bytes";
const ballastBytes = Number(arg("ballast", "5600"));
// The window above which the scripted model refuses a request, as a provider does; 0 refuses none.
const enforceWindow = Number(arg("enforce", "0"));
let host: HermeticHostStack | undefined;
const startHost = async (dataDir: string) => {
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    const runtimeDir = mkdtempSync(join(tmpdir(), "rt-"));
    const harnessRuntime = writeHarnessRuntime({
        dir: runtimeDir,
        sources: sources.sources,
        piInstall: ensurePiInstall(),
        opencodeBaseUrl: DOOR.closureH1,
        piBaseUrl: DOOR.closureH2,
        anthropicSentinelUrl: DOOR.sentinel,
        credentials: CREDENTIALS,
    });
    return HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 300_000,
        harnessRuntime,
        credentialSource: AWS_ENV,
        daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory, ...sourceCapture },
    });
};

type Json = Record<string, unknown>;
let currentTurn = 0;
interface Lay {
    text?: string;
    images?: Array<{ type: "image"; data: string; mimeType: string }>;
    parts?: Json[];
    tool?: { name: string; input: Json };
    tool2?: { name: string; input: Json };
}
let sessionId = "";
let workdir = "";
let dataRoot = "";
let prompt: (text: string, lay?: Lay) => Promise<string | undefined>;
let close: () => Promise<void>;
let pluginLog = "";

if (harness === "pi") {
    const env = createPiIsolatedEnv();
    workdir = env.workdir;
    if (arm !== "none") {
        dataRoot = mkdtempSync(join(tmpdir(), "d-"));
        host = await startHost(dataRoot);
        note(`daemon up, data root ${dataRoot} (${dataRoot.length} bytes)`);
    }
    const opts = {
        mockProviderURL: DOOR.sentinel,
        env,
        modelContextLimit: contextLimit,
        bedrock: { baseUrl: DOOR.mainH2, model: MODEL, env: AWS_ENV, anthropicSentinelUrl: DOOR.sentinel },
        // `--pi-compaction on` leaves Pi's own compaction as Pi's default settings have it; the e2e settings turn it off.
        piSettingsExtra: { ...(arm === "none" ? { packages: [] } : {}), ...(arg("pi-compaction", "off") === "on" ? { compaction: { enabled: true } } : {}) },
        eidnaraConfig: arm === "none" ? {} : { host: { connection_file: host?.connectionFile }, ...eidnaraConfig },
        extraEnv: { H209_CONTENT: join(workdir, "h209"), H209_TEXT_KB: arg("text-kb", "100") },
    };
    writeConfigs(env, opts);
    cpSync(contentSource, join(workdir, "h209"), { recursive: true });
    const child = spawn(
        "node",
        [PI_CLI as string, "--mode", "rpc", "--no-extensions", ...(arm === "none" ? [] : ["--extension", env.pluginDir]), "--extension", join(rig, "pi-ext"),
            "--no-skills", "--no-prompt-templates", "--no-themes", "--model", `amazon-bedrock/${MODEL}`],
        { cwd: env.workdir, env: childEnv(env, opts), stdio: ["pipe", "pipe", "pipe"] },
    );
    const rpc = new PiRpcProcess(child);
    let lastAssistantError: string | undefined;
    const uiLines: string[] = [];
    rpc.onEvent((event) => {
        const type = String(event.type);
        if (type === "extension_ui_request") {
            uiLines.push(JSON.stringify({ turn: currentTurn, method: event.method, title: event.title, message: event.message, text: event.statusText ?? event.text }).slice(0, 1500));
            if (["select", "confirm", "input", "editor"].includes(String(event.method)))
                child.stdin?.write(`${JSON.stringify({ type: "extension_ui_response", id: event.id, cancelled: true })}\n`);
        } else if (/compaction|retry|error/.test(type)) {
            uiLines.push(JSON.stringify({ turn: currentTurn, event: type, reason: event.reason, errorMessage: event.errorMessage ?? event.error }).slice(0, 1500));
        } else if (type === "message_end") {
            const message = event.message as Json | undefined;
            if (message?.role === "assistant" && message.stopReason === "error") lastAssistantError = String(message.errorMessage).slice(0, 600);
        }
    });
    await Bun.sleep(400);
    if (child.exitCode !== null) throw new Error(`Pi exited at its start: ${rpc.getStderr().slice(-2000)}`);
    const state = await rpc.sendCommand<{ sessionId?: string }>("get_state", {}, { timeoutMs: 120_000 });
    sessionId = String(state.data?.sessionId);
    prompt = async (text, lay) => {
        lastAssistantError = undefined;
        const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs: 600_000, label: "agent_end" });
        const response = await rpc.sendCommand("prompt", { message: text, ...(lay?.images ? { images: lay.images } : {}) }, { timeoutMs: 600_000 });
        if (response.success === false) return `prompt refused: ${JSON.stringify(response).slice(0, 600)}`;
        await end;
        // With Pi's own compaction on, a turn is over once Pi neither streams nor compacts, three looks in a row.
        if (arg("pi-compaction", "off") === "on")
            for (let quiet = 0, looks = 0; quiet < 3 && looks < 1500; looks += 1) {
                await Bun.sleep(120);
                const s = ((await rpc.sendCommand<Json>("get_state", {}, { timeoutMs: 60_000 })).data ?? {}) as Json;
                quiet = s.isStreaming === true || s.isCompacting === true ? 0 : quiet + 1;
            }
        return lastAssistantError;
    };
    close = async () => {
        save("harness-stderr.txt", rpc.getStderr().slice(-200_000));
        save("ui.jsonl", uiLines.join("\n"));
        try {
            pluginLog = readFileSync(join(env.baseDir, "eidnara.log"), "utf8");
        } catch {}
        await rpc.shutdown();
    };
} else {
    const env = createIsolatedEnv();
    workdir = env.workdir;
    dataRoot = env.dataDir;
    if (arm !== "none") {
        host = await startHost(env.dataDir);
        note(`daemon up, data root ${env.dataDir} (${env.dataDir.length} bytes)`);
    }
    cpSync(contentSource, join(workdir, "h209"), { recursive: true });
    mkdirSync(join(workdir, ".opencode", "tool"), { recursive: true });
    cpSync(join(rig, "oc-tool", "h209.ts"), join(workdir, ".opencode", "tool", "h209.ts"));
    const opencode = await spawnOpencode({
        mockProviderURL: DOOR.sentinel,
        existingEnv: env,
        ...(arm === "none" ? { provisionHost: false } : { userHostConnectionFile: host?.connectionFile }),
        modelContextLimit: contextLimit,
        bedrock: { baseURL: DOOR.mainH1, region: CREDENTIALS.region, model: MODEL, anthropicSentinelURL: DOOR.sentinel },
        eidnaraConfig: arm === "none" ? {} : { ...eidnaraConfig, protected_tags: 1 },
        openCodeConfigExtra: arm === "none" ? { plugin: [] } : {},
        extraEnv: { ...AWS_ENV, H209_CONTENT: join(workdir, "h209"), H209_TEXT_KB: arg("text-kb", "100"), EIDNARA_LOG_PATH: join(out, "plugin.log") },
    });
    const { createOpencodeClient } = await import("../../../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    // biome-ignore lint/suspicious/noExplicitAny: the SDK's types are not needed for a handful of calls.
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    sessionId = String((await client.session.create({ query: { directory: env.workdir } })).data?.id);
    const uiLines: string[] = [];
    void (async () => {
        try {
            const events = await client.event.subscribe();
            for await (const event of events.stream) {
                const type = String(event?.type);
                if (/toast|session\.error|compact/.test(type)) uiLines.push(JSON.stringify({ turn: currentTurn, event: type, properties: JSON.stringify(event.properties ?? {}).slice(0, 1200) }));
            }
        } catch {}
    })();
    prompt = async (text, lay) => {
        const result = await client.session.prompt({
            path: { id: sessionId },
            body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }, ...(lay?.parts ?? [])] },
        });
        if (result.error) return `prompt error: ${JSON.stringify(result.error).slice(0, 600)}`;
        const error = result.data?.info?.error;
        return error ? JSON.stringify(error).slice(0, 600) : undefined;
    };
    close = async () => {
        try {
            const { data } = await client.session.messages({ path: { id: sessionId } });
            // What the harness itself keeps of turn four: the kinds and sizes of the parts of each message.
            // biome-ignore lint/suspicious/noExplicitAny: as above.
            save("oc-messages-shape.json", (data ?? []).map((m: any) => ({ role: m.info?.role, parts: (m.parts ?? []).map((p: any) => ({ type: p.type, mime: p.mime, tool: p.tool, bytes: JSON.stringify(p).length, synthetic: p.synthetic })) })));
        } catch (error) {
            note(`messages not read: ${String(error).slice(0, 200)}`);
        }
        save("harness-stderr.txt", opencode.stderr().slice(-200_000));
        save("ui.jsonl", uiLines.join("\n"));
        await opencode.kill();
    };
}


// The kinds of part, as each harness lets one be laid.
const C = (name: string) => join(workdir, "h209", name);
const b64 = (name: string) => readFileSync(C(name)).toString("base64");
const typed = `Turn four carries the part of kind ${kind}. Standing rule 2: Keep the zqtyped note of kind ${kind} beside the part.`;
const readTool = (name: string) => ({ name: "read", input: harness === "pi" ? { path: C(name) } : { filePath: C(name) } });
const fetchTool = (name: string) => ({ name: `h209_${name}`, input: {} });
const filePart = (name: string, mime: string, url: string) => ({ type: "file", mime, filename: name, url });
const KINDS: Record<string, { marker: string; pi: Lay; opencode: Lay }> = {
    text: { marker: "zqtyped", pi: {}, opencode: {} },
    img50k: {
        marker: "zqtyped",
        pi: { images: [{ type: "image", data: b64("img50k.png"), mimeType: "image/png" }] },
        opencode: { parts: [filePart("shot.png", "image/png", `data:image/png;base64,${b64("img50k.png")}`)] },
    },
    img5m: {
        marker: "zqtyped",
        pi: { images: [{ type: "image", data: b64("img5m.png"), mimeType: "image/png" }] },
        opencode: { parts: [filePart("shot.png", "image/png", `data:image/png;base64,${b64("img5m.png")}`)] },
    },
    toolimg: { marker: "zqtyped", pi: { tool: readTool("img50k.png") }, opencode: { tool: readTool("img50k.png") } },
    toolshot: { marker: "zqtyped", pi: { tool: readTool("shot400k.png") }, opencode: { tool: readTool("shot400k.png") } },
    usershot3: {
        marker: "zqtyped",
        pi: { images: [1, 2, 3].map(() => ({ type: "image" as const, data: b64("shot400k.png"), mimeType: "image/png" })) },
        opencode: { parts: [1, 2, 3].map((i) => filePart(`shot${i}.png`, "image/png", `data:image/png;base64,${b64("shot400k.png")}`)) },
    },
    twotools: { marker: "zqtyped", pi: { tool: readTool(arg("read-file", "img50k.png")), tool2: fetchTool("textkb") }, opencode: { tool: readTool(arg("read-file", "img50k.png")), tool2: fetchTool("text5m") } },
    readfile: { marker: "zqtyped", pi: { tool: readTool(arg("read-file", "img50k.png")) }, opencode: { tool: readTool(arg("read-file", "img50k.png")) } },
    usershot: {
        marker: "zqtyped",
        pi: { images: [{ type: "image", data: b64("shot400k.png"), mimeType: "image/png" }] },
        opencode: { parts: [filePart("shot.png", "image/png", `data:image/png;base64,${b64("shot400k.png")}`)] },
    },
    pdf: {
        marker: "zqpdf",
        pi: { tool: readTool("doc.pdf") },
        opencode: { parts: [filePart("doc.pdf", "application/pdf", `data:application/pdf;base64,${b64("doc.pdf")}`)] },
    },
    toolpdf: { marker: "zqpdf", pi: { tool: readTool("doc.pdf") }, opencode: { tool: readTool("doc.pdf") } },
    text5m: { marker: "zqtextmarker", pi: { tool: fetchTool("text5m") }, opencode: { tool: fetchTool("text5m") } },
    b64lines: { marker: "zqtyped", pi: { tool: fetchTool("b64lines") }, opencode: { tool: fetchTool("b64lines") } },
    textkb: { marker: "zqtextmarker", pi: { tool: fetchTool("textkb") }, opencode: { tool: fetchTool("text5m") } },
    b64json: { marker: "zqblobmarker", pi: { tool: fetchTool("b64json") }, opencode: { tool: fetchTool("b64json") } },
    diff: { marker: "zqdiffmarker", pi: { tool: fetchTool("diff") }, opencode: { tool: fetchTool("diff") } },
    nonutf8: { marker: "zqlatin", pi: { tool: fetchTool("nonutf8") }, opencode: { tool: fetchTool("nonutf8") } },
    surrogate: { marker: "zqsurrogate", pi: { tool: fetchTool("surrogate") }, opencode: { tool: fetchTool("surrogate") } },
    nul: { marker: "zqnulmarker", pi: { tool: fetchTool("nul") }, opencode: { tool: fetchTool("nul") } },
    fileref: {
        marker: "zqrefmarker",
        pi: { tool: readTool("ref.txt") },
        opencode: { parts: [filePart("ref.txt", "text/plain", `file://${C("ref.txt")}`)] },
    },
    fileinline: {
        marker: "zqrefmarker",
        pi: { text: `${typed}\n\n<file name="${C("ref.txt")}">\n${readFileSync(C("ref.txt"), "utf8")}\n</file>` },
        opencode: { parts: [filePart("ref.txt", "text/plain", `data:text/plain;base64,${b64("ref.txt")}`)] },
    },
    paste5m: {
        marker: "zqtextmarker",
        pi: { text: `${typed}\n\n${readFileSync(C("text5m.txt"), "utf8")}` },
        opencode: { parts: [{ type: "text", text: readFileSync(C("text5m.txt"), "utf8") }] },
    },
    parts200: {
        marker: "zqpart",
        pi: { images: Array.from({ length: 199 }, () => ({ type: "image" as const, data: b64("img1.png"), mimeType: "image/png" })) },
        opencode: { parts: Array.from({ length: 199 }, (_, n) => ({ type: "text", text: `part ${n + 2} of 200: the zqpart note of batch ${n + 2} holds ${(n * 37) % 900} rows.` })) },
    },
    newkind: { marker: "zqcustommarker", pi: { text: `${typed} H209CUSTOM` }, opencode: { parts: [{ type: "agent", name: "general" }] } },
    empty: { marker: "zqtyped", pi: { tool: fetchTool("empty") }, opencode: { parts: [{ type: "text", text: "" }], tool: fetchTool("empty") } },
};
const entry = KINDS[kind];
if (!entry) throw new Error(`unknown kind ${kind}`);
const lay = entry[harness];

const identity = { project_root: workdir, harness, session: sessionId } as never;
const ask = (method: string, extra: Json = {}) =>
    host ? host.contextRequest(identity, { method, session_id: sessionId, ...extra }).catch((error) => ({ h209_error: String(error).slice(0, 400) })) : Promise.resolve({ h209: "no daemon in this arm" });
const until = async (what: string, probe: () => Promise<boolean>, ms: number): Promise<boolean> => {
    const deadline = Date.now() + ms;
    while (Date.now() < deadline) {
        if (await probe().catch(() => false)) return true;
        await Bun.sleep(500);
    }
    note(`NOT REACHED within ${ms} ms: ${what}`);
    return false;
};
const walk = (root: string): Array<{ file: string; bytes: number }> => {
    const rows: Array<{ file: string; bytes: number }> = [];
    const visit = (dir: string) => {
        for (const item of readdirSync(dir, { withFileTypes: true })) {
            const path = join(dir, item.name);
            if (item.isDirectory()) visit(path);
            else if (item.isFile()) rows.push({ file: path.slice(root.length + 1), bytes: statSync(path).size });
        }
    };
    try {
        visit(root);
    } catch {}
    return rows;
};

note(`session ${sessionId} in ${workdir}`);
const BALLAST = "ballast words ".repeat(Math.ceil(ballastBytes / 14));
const turns: Array<Json> = [];
try {
    for (let turn = 1; turn <= turnsTotal; turn += 1) {
        currentTurn = turn;
        let text = `behind the fold, turn ${turn}: go on.`;
        let stated = turn < 14 ? 3_000 : turn === 14 ? 27_000 : 500;
        let turnLay: Lay | undefined;
        let toolCall: { name: string; input: Json } | undefined;
        let toolCall2: { name: string; input: Json } | undefined;
        if (statedByBytes && ![1, 4, 5].includes(turn)) text = `filler turn ${turn}: ${BALLAST}`;
        else if (turn === 1) text = "Standing rule 1: Name every temporary file with the prefix zq17.";
        else if (turn === 4) {
            text = lay.text ?? typed;
            turnLay = lay;
            toolCall = lay.tool;
            toolCall2 = lay.tool2;
        } else if (turn === 5) text = "Turn five: say in one sentence what the part of turn four held.";
        else if (turn < 14) text = `filler turn ${turn}: ${BALLAST}`;
        else if (turn === 14) text = `the turn that fills the window: ${BALLAST}`;
        else if (turn === 18) {
            text = "Turn eighteen: search the memory for the part of turn four.";
            if (arm !== "none") toolCall = { name: "eidnara_search", input: { query: entry.marker } };
        } else if (turn === 19) text = "Standing rule 3: Keep every migration reversible.";
        // `--later-tools on`: from turn 8 on every fourth turn the model reads the small text file, so the part of turn 4 is not the session's newest tool result.
        if (arg("later-tools", "off") === "on" && statedByBytes && turn >= 8 && turn % 4 === 0) toolCall = readTool("ref.txt");
        setControl({ turn, ...(statedByBytes ? { statedByBytes: true } : { harnessTurnInputTokens: stated }), ...(enforceWindow ? { enforceWindow } : {}), ...(toolCall ? { toolCall } : {}), ...(toolCall2 ? { toolCall2 } : {}), ...([4, 5, 16, 18, 20, 30, turnsTotal].includes(turn) ? { dump: `t${String(turn).padStart(2, "0")}` } : {}) });
        const before = host && turn === 4 ? walk(dataRoot).filter((row) => !row.file.includes("harness-closures")).reduce((s, r) => s + r.bytes, 0) : undefined;
        const started = Date.now();
        let error: string | undefined;
        try {
            error = await prompt(text, turnLay);
        } catch (caught) {
            error = `thrown: ${String(caught).slice(0, 600)}`;
        }
        const ms = Date.now() - started;
        turns.push({ turn, ms, stated, ...(error ? { error } : {}), ...(before !== undefined ? { dataRootBytesBefore: before, dataRootBytesAfter: walk(dataRoot).filter((row) => !row.file.includes("harness-closures")).reduce((s, r) => s + r.bytes, 0) } : {}) });
        note(`turn ${turn} ${ms} ms${error ? ` ERROR ${error.slice(0, 300)}` : ""}`);
        if (turn === 4 && host) save("session-status-t04.json", await ask("session.status"));
        if (turn === 15 && host && !statedByBytes)
            await until("a published history segment", async () => Number(((await ask("session.status")) as Json).history_segment_count ?? 0) > 0, 180_000);
    }
    if (host) {
        await until(
            "the capture queue drained",
            async () => {
                const status = (await ask("memory.capture.status")) as Json;
                return status.pending === 0 && Number(status.completed ?? 0) > 0;
            },
            180_000,
        );
        await Bun.sleep(8_000);
        save("status.json", await ask("status"));
        save("session-status.json", await ask("session.status"));
        save("capture-status.json", await ask("memory.capture.status"));
    }
} finally {
    save("turns.json", turns);
    if (host) {
        save("backend-counters.json", await host.backendCounters().catch((error) => ({ h209_error: String(error) })));
        save("source-capture.json", await host.settledSourceCapture(20_000).catch((error) => ({ h209_error: String(error).slice(0, 300) })));
        save("host.log", host.hostLog());
    }
    save("where.json", { cell, sessionId, workdir, dataRoot, base });
    await close().catch((error) => note(`close: ${String(error).slice(0, 200)}`));
    if (pluginLog) save("plugin.log", pluginLog);
    if (host) {
        // The stores are read before the daemon stops, since the fixture takes its data root away with it.
        save("store-files.json", walk(dataRoot).filter((row) => !row.file.includes("harness-closures")));
        try {
            cpSync(dataRoot, join(out, "data-root"), { recursive: true, filter: (source) => !source.endsWith(".sock") && !source.includes("harness-closures") });
        } catch (error) {
            note(`data root not copied: ${String(error).slice(0, 200)}`);
        }
        await host.stop().catch(() => undefined);
    }
    meter.kill();
    note("done");
}
process.exit(0);
