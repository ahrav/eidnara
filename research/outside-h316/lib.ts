/**
 * The person's one home, both harnesses over it, and a scripted model. Seat h316's research driver; it stays under
 * ~/research/outside and enters no tree. Pi, OpenCode, the plugins and the daemon are real; no request leaves the machine.
 */
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, readSync, readdirSync } from "node:fs";
import { homedir } from "node:os";
import { join, relative } from "node:path";

const E2E = "/data/tsw/checkout/packages/e2e-tests/src";
const { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF, isolateProviderEnv, waitFor } = await import(
    `${E2E}/bedrock-peer/scenario`
);
const { BedrockPeer } = await import(`${E2E}/bedrock-peer/server`);
const { startTlsFront } = await import(`${E2E}/bedrock-peer/tls-front`);
const { ensurePiInstall, piClosureEntrypoint, pinnedNodeOnPath } = await import(
    `${E2E}/bedrock-peer/harness-runtime`
);
const { Store, EIDNARA_CONFIG } = await import(`${E2E}/installed-update`);
const ocSpawn = await import(`${E2E}/opencode-runner/spawn`);
const piSpawn = await import(`${E2E}/pi-runner/spawn`);
const { PiRpcClient } = await import(`${E2E}/pi-runner/rpc-client`);
const { PiScreen } = await import(`${E2E}/pi-runner/screen`);

export { MODEL, waitFor, EIDNARA_CONFIG };
export const S = readFileSync(join(homedir(), "research/outside/scratch-path"), "utf8").trim();
/** The person's home. Every case stands at this one path, since the product tells projects apart by their path. */
export const H = process.env.H316_HOME ?? join(S, "h");
export const P = {
    config: join(H, "config"),
    data: join(H, "data"),
    cache: join(H, "cache"),
    agent: join(H, ".pi", "agent"),
    inst: join(H, "inst"),
    proj: (name: string) => join(H, "proj", name),
    pkg: (name: string) => join(H, "inst", "node_modules", "@eidnara", name),
};
const WINDOW = 30_000;
const TURN_MS = 300_000;
export const store = new Store(P.data);

export interface World {
    peer: InstanceType<typeof BedrockPeer>;
    front: { env: Record<string, string>; refused: string[]; stop(): Promise<void> };
    pi: string;
    ends: (() => unknown)[];
    close(): Promise<void>;
}

export async function world(): Promise<World> {
    const node = pinnedNodeOnPath();
    if (!node.ok) throw new Error(node.reason);
    const restore = isolateProviderEnv();
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    const front = await startTlsFront(peer);
    const pi = piClosureEntrypoint(ensurePiInstall());
    const ends: (() => unknown)[] = [];
    return {
        peer,
        front,
        pi,
        ends,
        async close() {
            for (const step of ends.splice(0).reverse())
                try {
                    await step();
                } catch (error) {
                    console.error("left behind:", String(error).slice(0, 300));
                }
            await front.stop();
            await peer.stop();
            restore();
        },
    };
}

const piEnv = (project: string) => ({
    baseDir: H,
    configDir: P.config,
    dataDir: P.data,
    cacheDir: P.cache,
    workdir: P.proj(project),
    agentDir: P.agent,
    pluginDir: P.pkg("pi"),
});
const ocEnv = (project: string) => ({
    configDir: P.config,
    dataDir: P.data,
    cacheDir: P.cache,
    workdir: P.proj(project),
});
/** What every process of the person's has: one home, and the provider's address as the scripted peer answers it. */
export const personEnv = (w: World): Record<string, string> => ({
    ...AWS_ENV,
    ...w.front.env,
    HOME: H,
});
const piOptions = (w: World, project: string) => ({
    mockProviderURL: "",
    env: piEnv(project),
    command: w.pi,
    modelContextLimit: WINDOW,
    bedrock: { model: MODEL, env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: w.peer.h2Url } },
    eidnaraConfig: EIDNARA_CONFIG,
    extraEnv: {},
});

/** Writes the settings of both harnesses and the user's Eidnara file once, as a setup would. Later openings keep them. */
export function writeSettings(w: World): void {
    for (const dir of [P.config, P.data, P.cache, P.agent]) mkdirSync(dir, { recursive: true, mode: 0o700 });
    piSpawn.writeConfigs(piEnv("alpha"), piOptions(w, "alpha"));
    ocSpawn.writeConfigs(ocEnv("alpha"), "", {
        mockProviderURL: "",
        pluginEntry: P.pkg("opencode"),
        modelContextLimit: WINDOW,
        bedrock: { region: CREDENTIALS.region, model: MODEL },
        eidnaraConfig: EIDNARA_CONFIG,
    });
}

export interface Terminal {
    harness: "pi" | "opencode";
    project: string;
    session: string;
    sessionId: string;
    told: string[];
    prompt(text: string): Promise<void>;
    log(): string;
    quit(): Promise<void>;
    /** OpenCode alone: one of Eidnara's commands, and its answer. */
    command?(name: string, args: string): Promise<string>;
    /** OpenCode alone: deletes a session as its user does in the list. */
    deleteSession?(id: string): Promise<string>;
}

const textOf = (file: string): string => (existsSync(file) ? readFileSync(file, "utf8") : "");

export async function openPi(w: World, project: string, sessionFile?: string): Promise<Terminal> {
    const told: string[] = [];
    const rpc = new PiRpcClient({ ...piOptions(w, project), sessionFile, keepsConfigs: true });
    rpc.onEvent((event: { type?: string; method?: string; message?: unknown }) => {
        if (event.type === "extension_ui_request" && event.method === "notify") told.push(String(event.message));
    });
    const logFile = join(H, "eidnara.log");
    const log = () => `${rpc.getStderr().slice(-2_000)}\n${textOf(logFile).slice(-3_000)}`;
    await rpc.start();
    const { data } = await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
    if (!data?.sessionId || !data.sessionFile) {
        await rpc.shutdown();
        throw new Error(`Pi opened no session\n${log()}`);
    }
    const terminal: Terminal = {
        harness: "pi",
        project,
        session: data.sessionFile,
        sessionId: data.sessionId,
        told,
        log,
        quit: () => rpc.shutdown(30_000),
        async prompt(text) {
            const end = rpc.waitForEvent(({ type }: { type: string }) => type === "agent_end", {
                timeoutMs: TURN_MS,
                label: "agent_end",
            });
            const [response] = await Promise.all([
                rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }),
                end,
            ]);
            if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
        },
    };
    w.ends.push(() => rpc.shutdown(5_000).catch(() => undefined));
    return terminal;
}

/** Pi at a terminal of its own, for the keys that only a terminal takes. */
export function piScreen(w: World, project: string) {
    const options = piOptions(w, project);
    const screen = new PiScreen(options.command, P.proj(project), piSpawn.childEnv(piEnv(project), options));
    w.ends.push(() => screen.close().catch(() => undefined));
    return screen;
}

let opened = 0;
export async function openOc(w: World, project: string, session?: string): Promise<Terminal> {
    opened += 1;
    const logFile = join(H, `eidnara-oc-${process.pid}-${opened}.log`);
    const told: string[] = [];
    const opencode = await ocSpawn.spawnOpencode({
        mockProviderURL: "",
        existingEnv: ocEnv(project),
        keepsConfigs: true,
        provisionHost: false,
        pluginEntry: P.pkg("opencode"),
        modelContextLimit: WINDOW,
        bedrock: { region: CREDENTIALS.region, model: MODEL },
        eidnaraConfig: EIDNARA_CONFIG,
        extraEnv: { ...personEnv(w), EIDNARA_LOG_PATH: logFile },
    });
    const log = () => `${opencode.stderr().slice(-2_000)}\n${textOf(logFile).slice(-3_000)}`;
    const ended = new AbortController();
    const close = async (): Promise<void> => {
        ended.abort();
        await opencode.kill();
    };
    w.ends.push(() => close().catch(() => undefined));
    const { createOpencodeClient } = await import("/data/tsw/checkout/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    // biome-ignore lint: research driver
    const client = createOpencodeClient({ baseUrl: opencode.url }) as any;
    const query = { directory: P.proj(project) };
    const events = await client.event.subscribe({ query, signal: ended.signal });
    void (async () => {
        for await (const { type, properties } of events.stream)
            if (type === "tui.toast.show") told.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
    })().catch(() => undefined);
    const id = session ?? (await client.session.create({ query })).data?.id;
    if (!id) throw new Error(`OpenCode began no session\n${log()}`);
    return {
        harness: "opencode",
        project,
        session: id,
        sessionId: id,
        told,
        log,
        async quit() {
            const end = Date.now() + 5_000;
            void client.instance.dispose({ query }).catch(() => undefined);
            while (Date.now() < end && !textOf(logFile).includes("last instance disposed")) await Bun.sleep(50);
            await close();
        },
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id },
                query,
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
        },
        async command(name, args) {
            const { error } = await client.session.command({
                path: { id },
                query,
                body: { command: name, arguments: args, model: MODEL_REF },
            });
            return typeof error === "string" ? error : `NO ANSWER: ${JSON.stringify(error)}`;
        },
        async deleteSession(gone) {
            const { data, error } = await client.session.delete({ path: { id: gone }, query });
            return JSON.stringify({ data, error });
        },
    };
}

/** `eidnara <args>` of the install that stands in the home now, with the person's environment. */
export function cli(w: World | undefined, ...args: string[]): string {
    const ran = spawnSync("node", [join(P.pkg("cli"), "dist/index.js"), ...args], {
        encoding: "utf8",
        timeout: 180_000,
        env: {
            PATH: process.env.PATH ?? "",
            HOME: H,
            XDG_DATA_HOME: P.data,
            XDG_CONFIG_HOME: P.config,
            XDG_CACHE_HOME: P.cache,
            ...(w ? personEnv(w) : {}),
        },
    });
    return `exit ${ran.status}: ${ran.stdout}${ran.stderr}`.trim();
}

/** `eidnara-host <args>` of the installed payload, with the daemon's two variables. */
export function host(...args: string[]): string {
    const ran = spawnSync(join(P.pkg("host-linux-x64-gnu"), "payload/bin/eidnara-host"), args, {
        encoding: "utf8",
        timeout: 180_000,
        env: { PATH: process.env.PATH ?? "", HOME: H, XDG_DATA_HOME: P.data, XDG_CONFIG_HOME: P.config },
    });
    return `exit ${ran.status}: ${ran.stdout}${ran.stderr}`.trim();
}

export async function stopDaemon(): Promise<string> {
    for (const end = Date.now() + 120_000; ; await Bun.sleep(500)) {
        const said = cli(undefined, "daemon", "stop");
        if (said.startsWith("exit 0") || !said.includes("lifecycle_busy") || Date.now() > end) return said;
    }
}

/** The rules of the script. Each holds one made-up word, which nothing else of the script holds. */
export const RULE: Record<string, string> = {
    erase: "Name each module of the build after a river, the qzerase way.",
    keep: "Keep the changelog in the folder qzkeep.",
    oldport: "The dev server listens on port 4100 qzoldport.",
    newport: "Correction: the dev server listens on port 4200 qznewport.",
    stale: "Run the linter with the flag qzstale.",
    pigone: "Write the tests of the parser in the style qzpigone.",
    ocgone: "Write the tests of the lexer in the style qzocgone.",
    betapi: "Deploy the beta service from the branch qzbetapi.",
    betaoc: "Tag the beta service with the label qzbetaoc.",
    move: "Format the gamma sources with the profile qzmove.",
    day3: "Sign each commit with the key qzday3.",
    postpi: "Use the cache folder qzpostpi for the builds.",
    postoc: "Use the report folder qzpostoc for the runs.",
    moved2: "Lint the gamma sources with the profile qzmovedtwo.",
    m2: "On the second machine, use the folder qzmtwo.",
    after: "From today, name the release notes qzafter.",
};
export const MARK = (name: string): string => /qz[a-z0-9]+/.exec(RULE[name] ?? "")?.[0] ?? name;

/** The scripted extractor: quotes each rule that a message of the user holds, and names what the correction replaces. */
export function scriptCaptures(w: World): void {
    w.peer.says = (caller: string, request: { lastUser: string }) => {
        if (caller !== "memory_capture") return undefined;
        let parsed: { messages?: { id: string; role: string; text: string }[]; existing_memories?: { id: string; content: string }[] } = {};
        try {
            parsed = JSON.parse(request.lastUser.slice(request.lastUser.indexOf("{")));
        } catch {
            return undefined;
        }
        const old = (parsed.existing_memories ?? []).find(({ content }) => content.includes("qzoldport"));
        return JSON.stringify({
            version: 1,
            decisions: (parsed.messages ?? []).map((source) => ({
                message_id: source.id,
                memories: Object.values(RULE)
                    .filter((quote) => source.role === "user" && source.text.includes(quote))
                    .map((quote) => ({
                        category: "PROJECT_RULES",
                        content: quote,
                        quote,
                        speaker: "user",
                        ...(quote === RULE.newport && old ? { replaces: old.id } : {}),
                    })),
            })),
        });
    };
}

/** Waits until the daemon takes the session's messages, then until nothing of the session waits to be read for memory. */
export async function awake(terminal: Terminal, greeting: string): Promise<void> {
    await waitFor(
        "a daemon that takes messages",
        async () => {
            await terminal.prompt(greeting);
            return store.queue(terminal.sessionId).queued > 0 || undefined;
        },
        240_000,
        terminal.log,
    );
}
export async function settled(terminal: Terminal, ms = 90_000): Promise<boolean> {
    try {
        await waitFor("nothing that waits to be read for memory", () => store.queue(terminal.sessionId).waiting === 0 || undefined, ms, terminal.log);
        return true;
    } catch {
        return false;
    }
}

/** The SQLite files under `root`, by their first bytes. */
function databases(root: string): string[] {
    const magic = "SQLite format 3\0";
    if (!existsSync(root)) return [];
    return readdirSync(root, { recursive: true, withFileTypes: true })
        .filter((entry) => entry.isFile())
        .map((entry) => join(entry.parentPath, entry.name))
        .filter((path) => {
            if (!existsSync(path) || path.includes("/lifecycle/generations/")) return false;
            const head = Buffer.alloc(magic.length);
            const file = openSync(path, "r");
            try {
                readSync(file, head, 0, head.length, 0);
            } finally {
                closeSync(file);
            }
            return head.toString("latin1") === magic;
        })
        .sort();
}

/** In each table of each SQLite file under `root`, how many rows hold `text` in a column, where there are any. */
export function rowsWith(root: string, text: string): Record<string, number> {
    const found: Record<string, number> = {};
    for (const path of databases(root)) {
        let db: Database;
        try {
            db = new Database(path, { readonly: true });
        } catch (error) {
            found[`${relative(root, path)} UNREADABLE ${String(error).slice(0, 80)}`] = 0;
            continue;
        }
        try {
            db.run("PRAGMA busy_timeout = 5000");
            const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'").all();
            for (const { name } of tables) {
                const table = `"${name.replaceAll('"', '""')}"`;
                try {
                    const columns = db.query<{ name: string }, []>(`PRAGMA table_info(${table})`).all().map((column) => `"${column.name.replaceAll('"', '""')}"`);
                    const holds = columns.map((column) => `instr(CAST(${column} AS BLOB), ?1) > 0`);
                    const count = db.query<{ count: number }, [Uint8Array]>(`SELECT count(*) AS count FROM ${table} WHERE ${holds.join(" OR ")}`).get(Buffer.from(text))?.count ?? 0;
                    if (count > 0) found[`${relative(root, path)} ${name}`] = count;
                } catch {
                    // A table of an index that this SQLite does not know.
                }
            }
        } catch (error) {
            found[`${relative(root, path)} UNREADABLE ${String(error).slice(0, 80)}`] = 0;
        } finally {
            db.close();
        }
    }
    return found;
}

/** The files under `root` whose bytes hold `text`, as `grep -rla` finds them. */
export function filesWith(root: string, text: string): string[] {
    const ran = spawnSync("grep", ["-rlaF", "--exclude-dir=generations", "--exclude-dir=node_modules", text, root], { encoding: "utf8", maxBuffer: 64 << 20 });
    return ran.stdout.split("\n").filter(Boolean).map((file) => relative(root, file)).sort();
}

/** The last request of a conversation that the model was sent: its system text and its messages. */
export function lastConversation(w: World): string {
    const last = w.peer.requests.filter(({ caller, request }: { caller: string; request?: { system: string } }) => caller === "conversation" && !request?.system.includes("You are a title generator")).at(-1)?.request;
    return last ? `${last.system}\n${last.messages}` : "";
}

/** What the Kernel's file holds of the memories whose text has `text`: each with its id, and whether it still stands. */
export function memories(text: string, dataDir = P.data): { id: string; live: boolean; summary: string }[] {
    const path = join(dataDir, "eidnara/context/kernel/kernel.sqlite");
    if (!existsSync(path)) return [];
    try {
        const db = new Database(path, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            return db
                .query<{ object_id: string; invalidated_commit_seq: number | null; superseded_by: string | null; payload: string }, [Uint8Array]>(
                    "SELECT object_id, invalidated_commit_seq, superseded_by, CAST(decision_payload AS TEXT) AS payload FROM decisions WHERE object_id LIKE 'mem_%' AND instr(CAST(decision_payload AS BLOB), ?1) > 0",
                )
                .all(Buffer.from(text))
                .map((row) => ({ id: row.object_id, live: row.invalidated_commit_seq === null && row.superseded_by === null, summary: (/"summary":"([^"]*)"/.exec(row.payload)?.[1] ?? "").slice(0, 120) }));
        } finally {
            db.close();
        }
    } catch (error) {
        return [{ id: "UNREADABLE", live: false, summary: String(error).slice(0, 120) }];
    }
}

export const callers = (w: World): string => {
    const counts: Record<string, number> = {};
    for (const caller of w.peer.callers()) counts[caller] = (counts[caller] ?? 0) + 1;
    return JSON.stringify(counts);
};
