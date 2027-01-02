/**
 * Seat h586 (outside, use, usability): one cell of "one thing by itself", walked in a real Pi 1.10.0 or OpenCode 1.19.6
 * with the tarballs of the tip installed by the README's block, against the repository's scripted Bedrock peer.
 * No real model is asked: every model request of the harness and of the daemon ends at the peer of this process.
 *
 *   H586_ROOM=<room> ./run-cell.sh <pi|opencode> <cell> [suffix]     (README.md beside this file)
 *
 * A cell's directory is $H586_ROOM/c-<harness>-<cell><suffix>; its records are in rec/ there.
 */
import { spawn, spawnSync } from "node:child_process";
import {
    appendFileSync,
    chmodSync,
    cpSync,
    existsSync,
    mkdirSync,
    readFileSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { BedrockPeer } from "../../packages/e2e-tests/src/bedrock-peer/server.ts";
import { startTlsFront } from "../../packages/e2e-tests/src/bedrock-peer/tls-front.ts";
import { PiRpcClient } from "../../packages/e2e-tests/src/pi-runner/rpc-client.ts";

const ROOM = process.env.H586_ROOM ?? "";
if (!ROOM.startsWith("/")) throw new Error("H586_ROOM names the room that make-room.sh made, by its whole path");
const TEMPLATE = join(ROOM, "tmpl");
const INSTALL = process.env.H586_INSTALL ?? join(ROOM, "install");
const PI_ENTRY = join(ROOM, "pi-global/lib/node_modules/@earendil-works/pi-coding-agent/dist/bundle/cli.js");
const MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const MODEL_REF = `amazon-bedrock/${MODEL}`;
const CREDENTIALS = {
    accessKeyId: "AKIDBEDROCKONLYE2E",
    secretAccessKey: "bedrock/only+e2e/secret",
    sessionToken: "bedrock-only-e2e-session-token",
    region: "us-east-1",
};
const AWS_ENV: Record<string, string> = {
    AWS_ACCESS_KEY_ID: CREDENTIALS.accessKeyId,
    AWS_SECRET_ACCESS_KEY: CREDENTIALS.secretAccessKey,
    AWS_SESSION_TOKEN: CREDENTIALS.sessionToken,
    AWS_REGION: CREDENTIALS.region,
};
const RULE1 = "Always begin the names of branches with qz17.";
const RULE = "Always end the names of tags with pw58.";
const PARTS = 6;
const LINES = Number(process.env.H586_LINES ?? 40);

type Harness = "pi" | "opencode";
interface Cell {
    /** What she writes into her own eidnara.jsonc, over what setup wrote. */
    eidnara?: Record<string, unknown>;
    /** What she writes into OpenCode's own configuration (the global opencode.json), over what setup wrote. */
    opencode?: Record<string, unknown>;
    /** What she writes into the project's opencode.json, where the cell puts the switch there. */
    projectOpencode?: Record<string, unknown>;
    /** What she types behind `pi`. */
    piArgs?: string[];
    /** Runs `eidnara setup --harness opencode` once more behind her edit, as the README tells for this change. */
    setupAgain?: boolean;
    /** How long she is away from the keyboard behind the filler turns. */
    pauseMs?: number;
    /** The pause comes right behind the agent's marks and one filler turn, while the outputs still stand. */
    pauseEarly?: boolean;
    /** The agent of OpenCode that the session runs under. */
    agent?: string;
}

const OFF3 = { memory: { auto_capture: false, auto_inject: { enabled: false } } };
const CELLS: Record<string, Cell> = {
    // Everything as setup leaves it: the observer's control.
    "all-on": {},
    // The history folded, and nothing else.
    "fold-only": {
        eidnara: OFF3,
        piArgs: ["--exclude-tools", "eidnara_reduce"],
        opencode: { tools: { eidnara_reduce: false } },
    },
    // For the page that gives Eidnara's own cuts a switch (the lead's answer of 23:35 UTC): the fold-only cell with
    // `compaction.edits` written `false`, to be run on that page's build with H586_INSTALL.
    "fold-only-no-cuts": {
        eidnara: { ...OFF3, compaction: { edits: false } },
        piArgs: ["--exclude-tools", "eidnara_reduce"],
        opencode: { tools: { eidnara_reduce: false } },
    },
    // The same with the other two left on: the switch of #2746 alone.
    "no-reduce": {
        piArgs: ["--exclude-tools", "eidnara_reduce"],
        opencode: { tools: { eidnara_reduce: false } },
    },
    // The switch written into the project's opencode.json, where a person keeps a project's settings.
    "fold-only-project-file": { eidnara: OFF3, projectOpencode: { tools: { eidnara_reduce: false } } },
    // README: "A `permission` of yours that allows or asks for every tool undoes that entry".
    "fold-only-perm-star": {
        eidnara: OFF3,
        opencode: { tools: { eidnara_reduce: false }, permission: { "*": "allow" } },
    },
    // README: "write `"eidnara_reduce": "deny"` behind its `"*"` in its place".
    "fold-only-perm-deny": {
        eidnara: OFF3,
        opencode: { permission: { "*": "allow", eidnara_reduce: "deny" } },
    },
    // README: "Where an agent of yours allows or asks for the tool again in its own entry, the tags stay".
    "fold-only-agent-allows": {
        eidnara: OFF3,
        opencode: {
            tools: { eidnara_reduce: false },
            agent: { helper: { mode: "primary", description: "a helper", permission: { eidnara_reduce: "allow" } } },
        },
    },
    // The agent's drops without the fold (#2431): compaction.edits with compaction.enabled false.
    // The same with a pause that is longer than `cache_ttl` (5m by default) behind the agent's marks.
    "drops-only-pause": {
        eidnara: { ...OFF3, compaction: { enabled: false, edits: true } },
        setupAgain: true,
        pauseMs: 330_000,
    },
    "drops-only-pause-early": {
        eidnara: { ...OFF3, compaction: { enabled: false, edits: true } },
        setupAgain: true,
        pauseMs: 330_000,
        pauseEarly: true,
    },
    "drops-only": {
        eidnara: { ...OFF3, compaction: { enabled: false, edits: true } },
        setupAgain: true,
    },
    // Her words remembered, and nothing else.
    "capture-only": {
        eidnara: { memory: { auto_inject: { enabled: false } }, compaction: { enabled: false } },
        setupAgain: true,
    },
    // The block chosen for her session, and nothing else.
    "block-only": {
        eidnara: { memory: { auto_capture: false }, compaction: { enabled: false } },
        setupAgain: true,
    },
};

const [harnessArg, cellName] = process.argv.slice(2) as [Harness, string];
const cell = CELLS[cellName];
if (!cell || (harnessArg !== "pi" && harnessArg !== "opencode")) {
    console.error(`usage: bun driver.ts <pi|opencode> <${Object.keys(CELLS).join("|")}>`);
    process.exit(2);
}
const harness: Harness = harnessArg;
const BASE = join(ROOM, `c-${harness}-${cellName}${process.env.H586_SUFFIX ?? ""}`);
const REC = join(BASE, "rec");
const dirs = {
    baseDir: BASE,
    configDir: join(BASE, "config"),
    dataDir: join(BASE, "data"),
    cacheDir: join(BASE, "cache"),
    workdir: join(BASE, "work"),
    agentDir: join(BASE, ".pi", "agent"),
    pluginDir: join(INSTALL, "node_modules/@eidnara/pi"),
};
const note = (line: string): void => {
    const stamped = `${new Date().toISOString()} ${line}`;
    console.log(stamped);
    appendFileSync(join(REC, "walk.log"), `${stamped}\n`);
};

function merge(into: Record<string, unknown>, from: Record<string, unknown>): Record<string, unknown> {
    for (const [key, value] of Object.entries(from)) {
        const held = into[key];
        if (value && typeof value === "object" && !Array.isArray(value) && held && typeof held === "object")
            merge(held as Record<string, unknown>, value as Record<string, unknown>);
        else into[key] = value;
    }
    return into;
}
const readJson = (file: string): Record<string, unknown> => JSON.parse(readFileSync(file, "utf8"));
const writeJson = (file: string, value: unknown): void => writeFileSync(file, `${JSON.stringify(value, null, 2)}\n`);

/** The person's directories: what setup left in the template, and her edits for this cell on top. */
function layRoom(): void {
    if (existsSync(BASE)) throw new Error(`${BASE} stands already: delete it by its whole path first`);
    for (const dir of [BASE, REC, join(REC, "raw"), dirs.cacheDir, dirs.workdir]) mkdirSync(dir, { recursive: true });
    mkdirSync(dirs.dataDir, { mode: 0o700 });
    chmodSync(dirs.dataDir, 0o700);
    cpSync(join(TEMPLATE, "config"), dirs.configDir, { recursive: true });
    cpSync(join(TEMPLATE, ".pi"), join(BASE, ".pi"), { recursive: true });
    spawnSync("git", ["init", "-q", dirs.workdir]);
    for (let part = 1; part <= PARTS; part += 1) {
        const lines = Array.from(
            { length: LINES },
            (_, line) => `TOOLOUT-${part}-line-${line + 1} step ${line + 1} of build part ${part} finished with no warning at all here`,
        );
        writeFileSync(join(dirs.workdir, `part-${part}.txt`), `${lines.join("\n")}\n`);
    }
    const own = join(dirs.configDir, "eidnara/eidnara.jsonc");
    // Another build's packages, where the cell is run on one: the three places that setup wrote the install's path into.
    if (INSTALL !== join(ROOM, "install")) {
        for (const file of ["opencode/opencode.json", "opencode/tui.jsonc"]) {
            const path = join(dirs.configDir, file);
            writeFileSync(path, readFileSync(path, "utf8").replaceAll(join(ROOM, "install"), INSTALL));
        }
        writeJson(join(dirs.agentDir, "settings.json"), { packages: [dirs.pluginDir] });
    }
    cpSync(own, join(REC, "setup-eidnara.jsonc"));
    cpSync(join(dirs.configDir, "opencode/opencode.json"), join(REC, "setup-opencode.json"));
}

/** Her edits for this cell, over what setup left: made with every harness closed, behind the first session. */
function herEdits(): void {
    const own = join(dirs.configDir, "eidnara/eidnara.jsonc");
    if (cell.eidnara) writeJson(own, merge(readJson(own), cell.eidnara));
    const openCodeFile = join(dirs.configDir, "opencode/opencode.json");
    if (cell.opencode && harness === "opencode") writeJson(openCodeFile, merge(readJson(openCodeFile), cell.opencode));
    if (cell.projectOpencode && harness === "opencode")
        writeJson(join(dirs.workdir, "opencode.json"), {
            $schema: "https://opencode.ai/config.json",
            ...cell.projectOpencode,
        });
    cpSync(own, join(REC, "her-eidnara.jsonc"));
    cpSync(openCodeFile, join(REC, "her-opencode.json"));
}

/** The environment of her shell, for the harness and for each command of Eidnara's that she runs. */
function shellEnv(extra: Record<string, string> = {}): Record<string, string> {
    return {
        PATH: `${INSTALL}/node_modules/.bin:${ROOM}/pi-global/bin:${process.env.PATH ?? ""}`,
        HOME: BASE,
        XDG_CONFIG_HOME: dirs.configDir,
        XDG_DATA_HOME: dirs.dataDir,
        XDG_CACHE_HOME: dirs.cacheDir,
        PI_CODING_AGENT_DIR: dirs.agentDir,
        EIDNARA_LOG_PATH: join(BASE, "eidnara.log"),
        TMPDIR: process.env.TMPDIR ?? "/tmp",
        LANG: "C.UTF-8",
        TERM: "xterm-256color",
        npm_config_audit: "false",
        ...AWS_ENV,
        ...extra,
    };
}

/** One of Eidnara's own commands, as she types it in the project's folder. */
function eidnara(args: string[], extra: Record<string, string> = {}): string {
    const ran = spawnSync("eidnara", args, {
        cwd: dirs.workdir,
        env: shellEnv(extra),
        encoding: "utf8",
        timeout: 180_000,
    });
    return `$ eidnara ${args.join(" ")}\nexit ${ran.status}\n${ran.stdout}${ran.stderr}`;
}

/** What the scripted model sees of the newest request, for its own answer. */
const seen = { toolNames: [] as string[], outputTags: [] as string[], pressure: "honest" as "honest" | "fill" };
let requestNumber = 0;

interface Block {
    text?: string;
    toolResult?: { toolUseId?: string; content?: { text?: string }[] };
    toolUse?: { toolUseId?: string; name?: string; input?: unknown };
}

/** What one request holds, by the bytes that reached the peer. */
function read(body: {
    system?: { text?: string }[];
    messages?: { role?: string; content?: Block[] }[];
    toolConfig?: { tools?: { toolSpec?: { name: string } }[] };
}): Record<string, unknown> {
    const system = (body.system ?? []).map(({ text }) => text ?? "").join("\n");
    const texts: string[] = [];
    const results: { id: string; text: string }[] = [];
    const calls: string[] = [];
    for (const message of body.messages ?? [])
        for (const block of message.content ?? []) {
            if (typeof block.text === "string") texts.push(block.text);
            if (block.toolResult)
                results.push({
                    id: block.toolResult.toolUseId ?? "",
                    text: (block.toolResult.content ?? []).map(({ text }) => text ?? "").join("\n"),
                });
            if (block.toolUse) calls.push(`${block.toolUse.name}:${JSON.stringify(block.toolUse.input)}`.slice(0, 160));
        }
    const messageText = texts.join("\n");
    const resultText = results.map(({ text }) => text).join("\n");
    const count = (text: string, pattern: RegExp): number => (text.match(pattern) ?? []).length;
    const whole = `${system}\n${messageText}`;
    const blockEnd = whole.lastIndexOf("</project-memory>");
    const blockStart = whole.lastIndexOf("<project-memory>\n", blockEnd);
    const block = blockEnd < 0 || blockStart < 0 ? "" : whole.slice(blockStart, blockEnd);
    const outputLines: Record<string, number> = {};
    for (let part = 1; part <= PARTS; part += 1)
        outputLines[`p${part}`] = count(resultText, new RegExp(`TOOLOUT-${part}-line-\\d+ `, "g"));
    const toolNames = (body.toolConfig?.tools ?? []).flatMap((tool) => tool.toolSpec?.name ?? []);
    seen.toolNames = toolNames;
    seen.outputTags = results.flatMap(({ text }) =>
        text.includes("TOOLOUT-") ? (/§(\d+)§/.exec(text)?.[1] ?? []) : [],
    );
    return {
        messages: (body.messages ?? []).length,
        toolNames,
        hasReduceTool: toolNames.includes("eidnara_reduce"),
        tagsInMessageText: count(messageText, /§\d+§/g),
        tagsInToolResults: count(resultText, /§\d+§/g),
        tagsInSystem: count(system, /§\d+§/g),
        systemNamesReduce: system.includes("eidnara_reduce"),
        systemHasEidnara: system.includes("## Eidnara"),
        blockBytes: Buffer.byteLength(block),
        blockHasRule: block.includes("pw58"),
        ruleAnywhere: count(whole, /pw58/g),
        hasSessionHistory: /^## \d+-\d+ /m.test(messageText),
        blockHasRule1: block.includes("qz17"),
        dropMarks: count(`${messageText}\n${resultText}`, /\[dropped/g),
        holdsSecondSessionWords: /pw58|TOOLTURN|filler turn|behind the fill|REDUCETURN|fills the window|a new day/.test(messageText),
        outputLines,
        // What stands where a tool's output stood, for each result that no longer holds its lines.
        cutResults: results
            .filter(({ text }) => !text.includes("TOOLOUT-"))
            .map(({ id, text }) => `${id}: ${text.slice(0, 200)}`),
        toolCalls: calls.length,
        results: results.length,
        lastUserText: [...(body.messages ?? [])]
            .reverse()
            .find(({ role }) => role === "user")
            ?.content?.map(({ text }) => text ?? "")
            .join("\n")
            .slice(0, 200),
    };
}

async function startPeer(): Promise<BedrockPeer> {
    const peer = new BedrockPeer(CREDENTIALS);
    const asked = new Set<string>();
    peer.says = (caller, request) => {
        if (caller !== "conversation" || request.system.includes("You are a title generator")) return undefined;
        const last = request.lastUser;
        const toolTurn = /TOOLTURN p(\d+):/.exec(last);
        if (toolTurn && !asked.has(`p${toolTurn[1]}`)) {
            asked.add(`p${toolTurn[1]}`);
            const command = `cat part-${toolTurn[1]}.txt`;
            const input = harness === "pi" ? { command } : { command, description: `show part ${toolTurn[1]}` };
            return { id: `call_p${toolTurn[1]}`, tool: "bash", input };
        }
        const reduceTurn = /REDUCETURN (r\d+):/.exec(last);
        if (reduceTurn && !asked.has(reduceTurn[1] as string)) {
            asked.add(reduceTurn[1] as string);
            if (seen.toolNames.includes("eidnara_reduce") && seen.outputTags.length > 0)
                return { id: `call_${reduceTurn[1]}`, tool: "eidnara_reduce", input: { drop: seen.outputTags.join(",") } };
            return `I have no eidnara_reduce (tools: ${seen.toolNames.join(",")}; tags on outputs: ${seen.outputTags.length}).`;
        }
        return `Scripted answer ${requestNumber}.`;
    };
    // The peer's own record keeps the text blocks alone, so this reads each request's bytes ahead of it.
    const inner = peer as unknown as {
        handle(transport: string, received: { body: Buffer; path: string }): { capture: { caller?: string; status: number; modelId?: string } };
    };
    const handle = inner.handle.bind(peer);
    inner.handle = (transport, received) => {
        requestNumber += 1;
        const number = requestNumber;
        const raw = received.body.toString("utf8");
        let held: Record<string, unknown> = {};
        try {
            held = read(JSON.parse(raw));
        } catch (error) {
            held = { unread: String(error) };
        }
        const honest = Math.ceil(Buffer.byteLength(raw) / 4);
        // One request alone reports a full window: the one that carries the turn's own words last.
        const fills = seen.pressure === "fill" && String(held.lastUserText ?? "").includes("fills the window");
        if (fills) seen.pressure = "honest";
        peer.conversationInputTokens = fills ? Math.max(27_000, honest) : honest;
        const out = handle(transport, received);
        const line = {
            n: number,
            at: new Date().toISOString(),
            caller: out.capture.caller,
            status: out.capture.status,
            bytes: Buffer.byteLength(raw),
            reportedInputTokens: out.capture.caller === "conversation" ? peer.conversationInputTokens : 10,
            lastUser: (peer.requests.at(-1)?.lastUser ?? "").slice(0, 90),
            ...held,
        };
        appendFileSync(join(REC, "requests.jsonl"), `${JSON.stringify(line)}\n`);
        writeFileSync(join(REC, "raw", `${String(number).padStart(3, "0")}-${out.capture.caller ?? "none"}.json`), raw);
        return out;
    };
    // A real summary takes seconds: `H586_SUMMARY_MS` keeps the scripted summarizer's answer back for that long.
    const summaryMs = Number(process.env.H586_SUMMARY_MS ?? 0);
    if (summaryMs > 0) peer.holds = (captured) => (captured.caller === "history_summarizer" ? Bun.sleep(summaryMs) : undefined);
    await peer.start();
    return peer;
}

interface Terminal {
    sessionId: string;
    told: string[];
    prompt(text: string): Promise<void>;
    /** One of Eidnara's commands, typed in the session, and what it answered. */
    command(name: string, args: string): Promise<string>;
    close(): Promise<void>;
    log(): string;
}

const TURN_MS = 300_000;

async function openPi(peer: BedrockPeer, piArgs: string[]): Promise<Terminal> {
    const told: string[] = [];
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: dirs,
        command: PI_ENTRY,
        modelContextLimit: 30_000,
        bedrock: { model: MODEL, env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url } },
        keepsConfigs: true,
        extraArgs: piArgs,
    });
    const uiEvents: string[] = [];
    rpc.onEvent((event) => {
        if (event.type === "extension_ui_request") {
            const said = JSON.stringify(event).slice(0, 6_000);
            uiEvents.push(said);
            appendFileSync(join(REC, "pi-ui-events.jsonl"), `${said}\n`);
            if (event.method === "notify") told.push(String(event.message));
        }
    });
    await rpc.start();
    const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>("get_state", {}, { timeoutMs: TURN_MS });
    if (!data?.sessionId) throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-3000)}`);
    const prompt = async (text: string): Promise<void> => {
        const end = rpc.waitForEvent(({ type }) => type === "agent_end", { timeoutMs: TURN_MS, label: "agent_end" });
        const [response] = await Promise.all([rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }), end]);
        if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
    };
    return {
        sessionId: data.sessionId,
        told,
        prompt,
        // A command of an extension ends with no turn of the agent, so this waits for what it shows.
        async command(name, args) {
            const before = uiEvents.length;
            const response = await rpc.sendCommand("prompt", { message: `/${name}${args ? ` ${args}` : ""}` }, { timeoutMs: TURN_MS });
            await Bun.sleep(6_000);
            return `response: ${JSON.stringify(response).slice(0, 2_000)}\nshown:\n${uiEvents.slice(before).join("\n")}`;
        },
        close: () => rpc.shutdown(30_000),
        log: () => rpc.getStderr().slice(-4_000),
    };
}

let front: Awaited<ReturnType<typeof startTlsFront>> | undefined;
async function openOpenCode(peer: BedrockPeer): Promise<Terminal> {
    // One front for the whole walk: the daemon keeps the address that its first session gave it.
    front ??= await startTlsFront(peer);
    const proxy = front;
    const told: string[] = [];
    const port = 20_000 + Math.floor(Math.random() * 20_000);
    const child = spawn("opencode", ["serve", "--port", String(port), "--hostname", "127.0.0.1"], {
        cwd: dirs.workdir,
        env: shellEnv({ ...proxy.env }),
        stdio: ["ignore", "pipe", "pipe"],
    });
    let output = "";
    child.stdout?.on("data", (chunk: Buffer) => (output += chunk.toString()));
    child.stderr?.on("data", (chunk: Buffer) => (output += chunk.toString()));
    const url = `http://127.0.0.1:${port}`;
    for (const end = Date.now() + 300_000; ; await Bun.sleep(500)) {
        if (child.exitCode !== null) throw new Error(`opencode serve ended: ${output.slice(-3000)}`);
        const up = await fetch(`${url}/config`).then((answer) => answer.ok, () => false);
        if (up) break;
        if (Date.now() > end) throw new Error(`opencode serve did not come up: ${output.slice(-3000)}`);
    }
    const { createOpencodeClient } = await import("../../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    // biome-ignore lint/suspicious/noExplicitAny: the SDK's client, as far as this walk types into it
    const client = createOpencodeClient({ baseUrl: url }) as any;
    const query = { directory: dirs.workdir };
    const ended = new AbortController();
    const events = await client.event.subscribe({ query, signal: ended.signal });
    void (async () => {
        for await (const { type, properties } of events.stream)
            if (type === "tui.toast.show") {
                const toast = `${properties?.title ?? ""}: ${properties?.message ?? ""}`;
                told.push(toast);
                appendFileSync(join(REC, "opencode-toasts.log"), `${new Date().toISOString()} ${toast}\n`);
            }
    })().catch(() => undefined);
    const id = (await client.session.create({ query })).data?.id as string | undefined;
    if (!id) throw new Error(`OpenCode began no session\n${output.slice(-3000)}`);
    return {
        sessionId: id,
        told,
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id },
                query,
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    ...(cell.agent ? { agent: cell.agent } : {}),
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error).slice(0, 2000)}`);
        },
        async command(name, args) {
            const answer = await client.session.command({
                path: { id },
                query,
                body: { command: name, arguments: args, model: MODEL_REF },
            });
            return typeof answer.error === "string" ? answer.error : `no text: ${JSON.stringify(answer.error ?? answer.data).slice(0, 4_000)}`;
        },
        async close() {
            ended.abort();
            await client.instance.dispose({ query }).catch(() => undefined);
            await Bun.sleep(1_500);
            child.kill("SIGTERM");
            await Bun.sleep(1_000);
            if (child.exitCode === null) child.kill("SIGKILL");
            writeFileSync(join(REC, "opencode-serve.log"), output.slice(-60_000));
            writeFileSync(join(REC, "front-refused.txt"), `${proxy.refused.join("\n")}\n`);
        },
        log: () => output.slice(-4_000),
    };
}

const storeFile = join(dirs.dataDir, "eidnara", "context", "store.db");
function storeRows(sql: string, ...values: string[]): Record<string, unknown>[] {
    if (!existsSync(storeFile)) return [];
    const db = new Database(storeFile, { readonly: true });
    try {
        db.run("PRAGMA busy_timeout = 5000");
        return db.query<Record<string, unknown>, string[]>(sql).all(...values);
    } catch (error) {
        return [{ error: String(error) }];
    } finally {
        db.close();
    }
}
const segments = (session: string): number =>
    Number(storeRows("SELECT count(*) AS n FROM history_segments WHERE session_id = ?", session)[0]?.n ?? 0);

const lines = (): Record<string, unknown>[] =>
    existsSync(join(REC, "requests.jsonl"))
        ? readFileSync(join(REC, "requests.jsonl"), "utf8").trim().split("\n").filter(Boolean).map((line) => JSON.parse(line))
        : [];
/** The number of the last request of the first session: what comes behind it is the session that is looked at. */
let before = 0;
const later = (): Record<string, unknown>[] => lines().filter(({ n }) => Number(n) > before);
const talk = (): Record<string, unknown>[] =>
    later().filter(({ caller, lastUser }) => caller === "conversation" && !String(lastUser).startsWith("Generate a title"));

function memories(): { count: number; said: string } {
    const said = eidnara(["projects", "--json"]);
    const count = Number(/"memories":(\d+)/.exec(said)?.[1] ?? 0);
    return { count, said };
}

function summary(sessionId: string): Record<string, unknown> {
    const all = later();
    const said = talk();
    const callers: Record<string, number> = {};
    for (const { caller } of all) callers[String(caller)] = (callers[String(caller)] ?? 0) + 1;
    const n = (test: (line: Record<string, unknown>) => boolean): number => said.filter(test).length;
    const last = said.at(-1) ?? {};
    return {
        harness,
        cell: cellName,
        sessionId,
        requestsOfFirstSession: before,
        requests: all.length,
        callers,
        captureCallsOnSecondSessionWords: all.filter((line) => line.caller === "memory_capture" && line.holdsSecondSessionWords === true).length,
        conversationRequests: said.length,
        withReduceTool: n((line) => line.hasReduceTool === true),
        withTagInMessageText: n((line) => Number(line.tagsInMessageText) > 0),
        withTagInToolResult: n((line) => Number(line.tagsInToolResults) > 0),
        withTagInSystem: n((line) => Number(line.tagsInSystem) > 0),
        systemNamesReduce: n((line) => line.systemNamesReduce === true),
        withBlock: n((line) => Number(line.blockBytes) > 0),
        withRule1InBlock: n((line) => line.blockHasRule1 === true),
        withRule2InBlock: n((line) => line.blockHasRule === true),
        withFold: n((line) => line.hasSessionHistory === true),
        withDropMark: n((line) => Number(line.dropMarks) > 0),
        withCutResult: n((line) => ((line.cutResults as unknown[] | undefined) ?? []).length > 0),
        // The most that any request held of each part's forty lines, and what the last one holds.
        lastRequest: {
            n: last.n,
            bytes: last.bytes,
            messages: last.messages,
            outputLines: last.outputLines,
            cutResults: last.cutResults,
            results: last.results,
            toolNames: last.toolNames,
        },
        historySegmentsInStore: segments(sessionId),
        captureJobs: storeRows(
            "SELECT count(*) AS queued, sum(commit_seq IS NULL AND abandoned_at_ms IS NULL) AS waiting FROM memory_capture_jobs WHERE session_id = ? AND message_id <> ''",
            sessionId,
        )[0],
        memoriesOfProject: memories().count,
    };
}

const ballast = (words: number): string => "ballast words ".repeat(words);
/** A person does not type twelve turns a second: `H586_TURN_MS` is the wait ahead of each message that she sends. */
const TURN_WAIT_MS = Number(process.env.H586_TURN_MS ?? 0);
async function open(peer: BedrockPeer, piArgs: string[]): Promise<Terminal> {
    const terminal = await (harness === "pi" ? openPi(peer, piArgs) : openOpenCode(peer));
    const { prompt } = terminal;
    terminal.prompt = async (text) => {
        if (TURN_WAIT_MS > 0) await Bun.sleep(TURN_WAIT_MS);
        await prompt(text);
    };
    return terminal;
}

/** The week before: everything as setup left it, one rule stated and taken into memory. */
async function firstSession(peer: BedrockPeer): Promise<void> {
    const terminal = await open(peer, []);
    try {
        await terminal.prompt("Good morning.");
        const connection = join(dirs.dataDir, "eidnara", "run", "connection.json");
        for (const end = Date.now() + 300_000; !existsSync(connection); await Bun.sleep(1_000))
            if (Date.now() > end) throw new Error(`no daemon came up\n${terminal.log()}`);
        await Bun.sleep(8_000);
        note("first session: the daemon's connection file stands");
        await terminal.prompt("Good morning again.");
        await terminal.prompt(RULE1);
        await terminal.prompt("Thank you, go on.");
        for (const end = Date.now() + 120_000; memories().count === 0 && Date.now() < end; await Bun.sleep(3_000));
        await terminal.prompt("That is all for today.");
        await Bun.sleep(5_000);
        writeFileSync(join(REC, "first-session-status.txt"), await terminal.command("eidnara-status", ""));
        writeFileSync(join(REC, "first-session-memory-list.txt"), await terminal.command("eidnara-memory-mark", "list"));
        note(`first session ${terminal.sessionId}: memories of the project ${memories().count}`);
    } finally {
        await terminal.close().catch((error) => note(`close: ${error}`));
    }
    before = requestNumber;
}

async function walk(): Promise<void> {
    layRoom();
    note(`cell ${harness}/${cellName} in ${BASE}; packages of ${INSTALL}; her files are in rec/`);
    const peer = await startPeer();
    peer.captures = [RULE1, RULE].map((quote) => ({ category: "PROJECT_RULES", quote }));
    await firstSession(peer);
    herEdits();
    if (cell.setupAgain && harness === "opencode") {
        const again = spawnSync(
            join(import.meta.dir, "ptyrun.sh"),
            [join(REC, "setup-again.typescript"), "eidnara setup --harness opencode", "\\r", "\\r", "\\r", "\\r"],
            { cwd: dirs.workdir, env: shellEnv(), encoding: "utf8", timeout: 200_000 },
        );
        writeFileSync(join(REC, "setup-again.txt"), again.stdout);
        cpSync(join(dirs.configDir, "opencode/opencode.json"), join(REC, "opencode-behind-setup-again.json"));
    }
    writeFileSync(join(REC, "doctor-behind-her-edits.txt"), eidnara(["doctor", "--harness", harness]));
    const terminal = await open(peer, cell.piArgs ?? []);
    const session = terminal.sessionId;
    note(`second session ${session}, behind her edits; requests of the first session: ${before}`);
    try {
        await terminal.prompt("Good morning, a new day.");
        await terminal.prompt(RULE);
        for (let part = 1; part <= PARTS; part += 1)
            await terminal.prompt(`TOOLTURN p${part}: show part ${part} of the build log with cat.`);
        note(`six tool turns done; requests so far ${later().length}`);
        await terminal.prompt("REDUCETURN r1: mark the six parts of the build log as spent.");
        if (cell.pauseMs && cell.pauseEarly) {
            await terminal.prompt(`filler turn 0: ${ballast(20)}`);
            note(`she is away for ${cell.pauseMs / 1000} s, right behind the marks`);
            await Bun.sleep(cell.pauseMs);
            for (let turn = 1; turn <= 3; turn += 1) await terminal.prompt(`back from the pause, turn ${turn}: go on.`);
            note(`three turns behind the pause done; requests so far ${later().length}`);
            writeFileSync(join(REC, "status-behind-pause.txt"), await terminal.command("eidnara-status", ""));
        }
        for (let turn = 1; turn <= 12; turn += 1) await terminal.prompt(`filler turn ${turn}: ${ballast(200)}`);
        note(`twelve filler turns done; requests so far ${later().length}; segments ${segments(session)}`);
        writeFileSync(join(REC, "status-before-fill.txt"), await terminal.command("eidnara-status", ""));
        if (cell.pauseMs && !cell.pauseEarly) {
            note(`she is away for ${cell.pauseMs / 1000} s`);
            await Bun.sleep(cell.pauseMs);
            for (let turn = 1; turn <= 3; turn += 1) await terminal.prompt(`back from the pause, turn ${turn}: go on.`);
            note(`three turns behind the pause done; requests so far ${later().length}`);
            writeFileSync(join(REC, "status-behind-pause.txt"), await terminal.command("eidnara-status", ""));
        }
        seen.pressure = "fill";
        await terminal.prompt("the turn that fills the window: go on.");
        seen.pressure = "honest";
        let behind = 0;
        for (let turn = 1; turn <= 6 && behind < 2; turn += 1) {
            await terminal.prompt(`behind the fill, turn ${turn}: go on.`);
            if (talk().at(-1)?.hasSessionHistory === true) behind += 1;
            if (turn === 1 && segments(session) === 0) {
                const end = Date.now() + 60_000;
                while (segments(session) === 0 && Date.now() < end) await Bun.sleep(2_000);
                note(`history segments in the store behind a wait of at most 60 s: ${segments(session)}`);
            }
        }
        note(`requests that showed a fold behind the fill: ${behind}`);
        await terminal.prompt("REDUCETURN r2: mark the six parts of the build log as spent.");
        await terminal.prompt("one more turn behind that: go on.");
        writeFileSync(join(REC, "status.txt"), await terminal.command("eidnara-status", ""));
        writeFileSync(join(REC, "memory-list.txt"), await terminal.command("eidnara-memory-mark", "list"));
        // A reading for memory runs behind the turns.
        await Bun.sleep(25_000);
        writeFileSync(join(REC, "told.txt"), `${terminal.told.join("\n---\n")}\n`);
    } catch (error) {
        note(`the walk broke off: ${String(error).slice(0, 3_000)}`);
        writeFileSync(join(REC, "broke-off.txt"), `${String(error)}\n${terminal.log()}`);
    } finally {
        await terminal.close().catch((error) => note(`close: ${error}`));
        const counted = summary(session);
        writeJson(join(REC, "summary.json"), counted);
        writeFileSync(join(REC, "projects.txt"), memories().said);
        writeFileSync(join(REC, "daemon-status.txt"), eidnara(["daemon", "status"]));
        writeFileSync(join(REC, "doctor.txt"), eidnara(["doctor", "--harness", harness]));
        writeJson(
            join(REC, "store-tables.json"),
            storeRows("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").map(({ name }) => ({
                name,
                rows: storeRows(`SELECT count(*) AS n FROM "${String(name)}"`)[0]?.n,
            })),
        );
        writeFileSync(join(REC, "daemon-stop.txt"), eidnara(["daemon", "stop"]));
        if (existsSync(join(BASE, "eidnara.log"))) cpSync(join(BASE, "eidnara.log"), join(REC, "plugin.log"));
        await front?.stop();
        await peer.stop();
        console.log(JSON.stringify(counted, null, 1));
    }
}

await walk();
process.exit(0);
