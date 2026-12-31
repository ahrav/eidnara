#!/usr/bin/env bun
/**
 * Outside seat h438 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it, and it enters no tree that a ticket lands.
 *
 * The preference that should follow its person: mirel sets a `principal` and works in three projects (a, b, c) on one
 * data root; tovik, a second named person, and a session that names nobody work in b. She states eight preferences
 * about herself in a, and then takes each means by which a person could make them hold in b and c. The script writes
 * down, word for word, what each act answers and what each reader is then given in the block, the list and a search.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H438_OUT=<file> bun scripts/outside-h438-walk.ts
 *
 * The model is scripted: it makes the tool call that the walk hands it, and its extractor quotes each marked sentence
 * of a user message. The daemon is the direct host fixture, which ranks no search, as the README says of a standard
 * installation.
 */

import { execFile, spawn } from "node:child_process";
import { once } from "node:events";
import {
    appendFileSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { promisify } from "node:util";
import { callerOf } from "../src/bedrock-peer/answers";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { disposeAll, waitFor } from "../src/harness-primitives";
import { type CapturedRequest, MockProvider } from "../src/mock-provider/server";
import { createIsolatedEnv, MOCK_MODEL_ID, stopChild } from "../src/opencode-runner/spawn";
import {
    PiRpcClient,
    type PiRpcEvent,
    requireSuccessfulResponse,
} from "../src/pi-runner/rpc-client";
import { awaitStore, textOf, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { DEFAULT_SCRIPTED_TOOL_USAGE } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";
import { memoryBlock, standingRules } from "../src/standing-rules";
import {
    captureConfig,
    conversation,
    type RoadSession,
    ScriptedModel,
} from "../src/statement-roads";

const HARNESS = process.argv[2] === "opencode" ? "opencode" : "pi";
const OUT = process.env.H438_OUT ?? join(tmpdir(), `h438-walk-${HARNESS}.md`);
const PI_MODEL = "anthropic/claude-haiku-4-5";
const OC_MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;
const TURN = { timeoutMs: 180_000 };
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const CLI = resolve(import.meta.dir, "../../cli/src/index.ts");
const run = promisify(execFile);

const PEOPLE = {
    nobody: {},
    mirel: { principal: "mirel" },
    tovik: { principal: "tovik" },
} as const;
type Person = keyof typeof PEOPLE;
type Place = "a" | "b" | "c" | "home" | "below";

/** What mirel says of herself, each with a mark of its own. None is a rule of a repository. */
const P = {
    zq01: "Always answer me in short sentences zq01.",
    zq02: "Address me as Doctor Varn in every answer zq02.",
    zq03: "Show me every diff in the pager zq03.",
    zq04: "Write my commit messages in the imperative mood zq04.",
    zq05: "Never use emoji when you write to me zq05.",
    zq06: "Give me every time of day in UTC zq06.",
    zq07: "Ask me before you install a package zq07.",
    zq08: "Explain every shell command to me before you run it zq08.",
};
/** What the other two say in project b. */
const OTHERS = {
    zr01: "Keep the changelog of this repository in the file zr01.",
    zr02: "Run the tests of this repository with the flag zr02.",
    zr03: "Tag every release of this repository with the prefix zr03.",
};
/** Her correction of zq01, typed in b. */
const FIX = {
    typed: "Answer me in long paragraphs now, and no longer in short sentences, zq11.",
    old: "zq01",
};
const SENTENCES = [...Object.values(P), ...Object.values(OTHERS)];
const MARKS = [...Object.keys(P), ...Object.keys(OTHERS), "zq11"];

function out(text: string): void {
    appendFileSync(OUT, `${text}\n`);
}
function section(title: string): void {
    out(`\n## ${title}\n`);
    console.log(`== ${title}`);
}
function verbatim(label: string, text: string): void {
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);
}
const count = (text: string, mark: string): number => text.split(mark).length - 1;

interface Session extends RoadSession {
    /** What the product answers to a typed command line, such as `/eidnara-memory-mark list`. */
    command(line: string): Promise<string>;
    /** Every notice that the extension showed in this session, in order. */
    readonly seen: string[];
}

/** A request of the mock in the form that the lane's readers of a request take. */
function rendered({ system, messages = [] }: CapturedRequest["body"]) {
    return {
        system: textOf({ content: system }),
        messages: messages.map(textOf).join("\n"),
        lastUser: textOf(messages.filter(({ role }) => role === "user").at(-1)),
    };
}

/** How often capture offered each typed text to the reading model, and what it showed of memory beside it. */
const offered = new Map<string, number>();
const shownBeside: string[] = [];

/**
 * The reading model of capture: it quotes each marked sentence of a user's message, names under `duplicate_of` a
 * memory shown that holds the sentence, and under `replaces` the memory that holds the old value of the correction.
 */
function extractor(body: CapturedRequest["body"]) {
    const request = rendered(body);
    if (callerOf(request) !== "memory_capture") return null;
    const prompt = request.lastUser;
    const { messages, existing_memories } = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages: { id: string; role: string; text: string }[];
        existing_memories: { id: string; content: string }[];
    };
    const decisions = messages.map(({ id, role, text }) => {
        offered.set(text, (offered.get(text) ?? 0) + 1);
        const held = existing_memories.map(({ content }) => content);
        const marks = MARKS.filter((mark) => held.some((content) => content.includes(mark)));
        shownBeside.push(
            `beside \`${text.slice(0, 90)}\` the reading model is shown ${held.length} stored memories; marks among them: ${marks.join(" ") || "none"}`,
        );
        const speaker = role === "user" ? "user" : undefined;
        if (text.includes(FIX.typed)) {
            const target = existing_memories.find(({ content }) => content.includes(FIX.old));
            const fix = {
                category: "PROJECT_RULES",
                content: FIX.typed,
                quote: FIX.typed,
                speaker,
            };
            return { message_id: id, memories: [{ ...fix, replaces: target?.id }] };
        }
        const memories = SENTENCES.filter((sentence) => text.includes(sentence)).map((quote) => ({
            category: "PROJECT_RULES",
            content: quote,
            quote,
            speaker,
            duplicate_of: existing_memories.find(({ content }) => content.includes(quote))?.id,
        }));
        return { message_id: id, memories };
    });
    return { text: JSON.stringify({ version: 1, decisions }), usage: DEFAULT_SCRIPTED_TOOL_USAGE };
}

interface World {
    readonly host: HermeticHostStack;
    readonly dataDir: string;
    readonly places: Record<Place, string>;
    readonly roots: string[];
    readonly plugin: Record<string, unknown>;
}

/** Pi: one process a session, a home a person; all share one mock. */
async function piHomes(world: World) {
    const home = () => {
        const env = createPiIsolatedEnv();
        world.roots.push(noteFixtureRoot(env.baseDir));
        return env;
    };
    const homes = { nobody: home(), mirel: home(), tovik: home() };
    const connection = { host: { connection_file: world.host.connectionFile } };
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    // Ahead of the lane's own matcher: the first matcher that answers a request is the one that counts.
    mock.addMatcher(extractor);
    const model = new ScriptedModel([]);
    model.install(mock);
    let rpc: PiRpcClient | undefined;
    return {
        /** The rule file of her own that the harness reads in every project, and her home directory. */
        ruleFile: join(homes.mirel.agentDir, "AGENTS.md"),
        homeDir: homes.mirel.baseDir,

        model,
        async open(person: Person, place: Place, userFile?: Record<string, unknown>) {
            await rpc?.shutdown();
            const file = userFile ?? { ...world.plugin, ...PEOPLE[person] };
            const pi = new PiRpcClient({
                env: { ...homes[person], workdir: world.places[place] },
                mockProviderURL: baseURL,
                eidnaraConfig: { ...file, ...connection },
            });
            rpc = pi;
            await pi.start();
            const seen: string[] = [];
            pi.onEvent((event) => {
                if (event.type !== "extension_ui_request" || event.method !== "notify") return;
                const said = [event.title, event.message, event.text]
                    .filter((part) => typeof part === "string")
                    .join("\n");
                // The fixture's provider address brings this notice into every session.
                if (!said.startsWith("Your configuration sends the calls to anthropic"))
                    seen.push(said);
            });
            const { data } = await pi.sendCommand<{ sessionId?: string }>("get_state");
            if (data?.sessionId === undefined) throw new Error("Pi began no session");
            const send = async (message: string, isEnd: (event: PiRpcEvent) => boolean) => {
                const end = pi.waitForEvent(isEnd, { ...TURN, label: message });
                end.catch(() => undefined);
                requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                return end;
            };
            const session: Session = {
                seen,
                id: data.sessionId,
                mock,
                prompt: (text) => send(text, ({ type }) => type === "agent_end"),
                /** Every notice and question that the extension shows behind the line, until none came for 1.5 s. */
                async command(line) {
                    const shown: string[] = [];
                    let last = 0;
                    const off = pi.onEvent((event) => {
                        const entry =
                            event.type === "entry_appended"
                                ? (event.entry as { customType?: string; data?: { text?: string } })
                                : undefined;
                        if (
                            entry?.customType === "eidnara-status" &&
                            typeof entry.data?.text === "string"
                        ) {
                            shown.push(`[entry] ${entry.data.text}`);
                            last = Date.now();
                            return;
                        }
                        if (event.type !== "extension_ui_request") return;
                        if (event.method === "setStatus" || event.method === "setWidget") return;
                        const said = [event.title, event.message, event.text]
                            .filter((part) => typeof part === "string")
                            .join("\n");
                        shown.push(`[${String(event.method)}] ${said}`);
                        last = Date.now();
                    });
                    void pi.sendCommand("prompt", { message: line }).catch(() => undefined);
                    const until = Date.now() + 60_000;
                    while (Date.now() < until) {
                        await Bun.sleep(150);
                        if (last !== 0 && Date.now() - last > 1_500) break;
                    }
                    off();
                    return shown.length === 0
                        ? "(nothing was shown within 60 s)"
                        : shown.join("\n----\n");
                },
            };
            return session;
        },
        async close() {
            await rpc?.shutdown().catch(() => undefined);
            await mock.stop();
        },
    };
}
type Homes = Awaited<ReturnType<typeof piHomes>>;

/** The SDK's call of a command, which the shared harness leaves out. */
type Command = { command(call: object): Promise<{ error?: unknown }> };

/** OpenCode: a home a person, and one server at a time, for one person in one project, with a mock of its own. */
async function opencodeHomes(world: World): Promise<Homes> {
    const shared = {
        connectionFile: world.host.connectionFile,
        hostLog: () => world.host.hostLog(),
        stop: async () => {},
    };
    const home = () => {
        const env = createIsolatedEnv();
        world.roots.push(noteFixtureRoot(dirname(env.dataDir)));
        return env;
    };
    const envs = { nobody: home(), mirel: home(), tovik: home() };
    const model = new ScriptedModel([]);
    let running: { key: string; server: RustTestHarness<HarnessHost> } | undefined;
    return {
        // The fixture starts OpenCode with OPENCODE_CONFIG_DIR at this directory, and OpenCode 1.19.6 then reads its own
        // rule file there; a run with the file at `opencode/AGENTS.md` below it alone brought nothing into the request.
        ruleFile: join(envs.mirel.configDir, "AGENTS.md"),
        homeDir: dirname(envs.mirel.dataDir),
        model,
        async open(person: Person, place: Place, userFile?: Record<string, unknown>) {
            const file = userFile ?? { ...world.plugin, ...PEOPLE[person] };
            const key = `${person}:${place}:${JSON.stringify(file)}`;
            if (running?.key !== key) {
                // A server reads the name and its directory when it starts.
                await running?.server.dispose();
                running = undefined;
                const server = await RustTestHarness.createWithHost(
                    { env: { ...envs[person], workdir: world.places[place] }, eidnaraConfig: file },
                    async () => shared,
                );
                server.mock.addMatcher(extractor);
                model.install(server.mock);
                running = { key, server };
            }
            const live = running.server;
            const id = await live.createSession();
            const session: Session = {
                seen: [],
                id,
                mock: live.mock,
                prompt: (text) => live.sendPrompt(id, text),
                async command(line) {
                    const [name = "", ...rest] = line.replace(/^\//, "").split(" ");
                    const body = { command: name, arguments: rest.join(" "), model: OC_MODEL };
                    const { error } = await (live.client.session as unknown as Command).command({
                        path: { id },
                        body,
                    });
                    return typeof error === "string" ? error : JSON.stringify(error);
                },
            };
            return session;
        },
        close: () => disposeAll(running ? [running.server] : []),
    };
}

/** The typed lines that each means cost, and the table of who is given what. */
const typedLines = new Map<string, number>();
const table: string[] = [];

async function main(): Promise<void> {
    writeFileSync(
        OUT,
        `# Outside seat h438: the preference that should follow its person, in ${HARNESS}\n`,
    );
    const roots: string[] = [];
    const root = realpathSync(mkdtempSync(join(tmpdir(), "h438w-")));
    roots.push(noteFixtureRoot(root));
    const repositories = [join(root, "a"), join(root, "b"), join(root, "c")];
    const places = {
        a: join(root, "a"),
        b: join(root, "b"),
        c: join(root, "c"),
        home: "",
        below: "",
    };
    for (const place of repositories) {
        mkdirSync(place);
        git(place, ["init", "-q"]);
    }
    const { plugin, daemon } = captureConfig(HARNESS === "pi" ? PI_MODEL : OC_MODEL);
    const dataDir = join(root, "data");
    const host = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonConfig: daemon,
    });
    let homes: Homes | undefined;
    try {
        for (const place of repositories) await awaitStore(host, place);
        const world = { host, dataDir, places, roots, plugin };
        homes = HARNESS === "pi" ? await piHomes(world) : await opencodeHomes(world);
        // Her home directory, and a repository below it.
        places.home = homes.homeDir;
        places.below = join(places.home, "work");
        git(places.below, ["init", "-q"]);
        out(
            `The data root is \`${dataDir}\` (${dataDir.length} bytes); the projects are \`${root}/a\`, \`/b\`, \`/c\`.`,
        );
        await walk(world, homes);
    } finally {
        try {
            await homes?.close();
        } finally {
            await host.stop();
        }
        if (process.env.H438_KEEP === undefined) for (const made of roots) removeFixtureRoot(made);
    }
    console.log(`written: ${OUT}`);
}

/** A session of `person` in `place`, with the acts of the walk on it. */
async function begin(
    world: World,
    homes: Homes,
    person: Person,
    place: Place,
    userFile?: Record<string, unknown>,
) {
    const session = await homes.open(person, place, userFile);
    const named = (userFile ?? PEOPLE[person]) as { principal?: string };
    const who = `${person}${userFile && !named.principal ? " with the name out" : ""} in ${place}`;
    const identity = {
        project_root: world.places[place],
        harness: HARNESS,
        session: session.id,
        ...(named.principal ? { principal: named.principal } : {}),
    };
    const before = session.mock.requests().length;
    /** Waits until capture offered `text` once more than `seen` times and nothing waits. */
    const read = async (text: string, seen: number) => {
        let turnAt = Date.now() + 30_000;
        let status: Record<string, unknown> = {};
        await waitFor(
            `memory's reading of ${text}`,
            async () => {
                if (Date.now() > turnAt) {
                    await session.prompt("Please go on.");
                    turnAt = Date.now() + 30_000;
                }
                const isOffered = (offered.get(text) ?? 0) > seen;
                status = await world.host.contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: session.id,
                });
                if (status.state !== "available" || (status.pending === 0 && status.failed !== 0))
                    throw new Error(`a message was not read: ${JSON.stringify(status)}`);
                return (isOffered && status.pending === 0) || undefined;
            },
            180_000,
            () => `${JSON.stringify(status)}\n${world.host.hostLog().slice(-4_000)}`,
        );
    };
    return {
        who,
        session,
        before,
        async type(means: string, text: string) {
            const from = session.seen.length;
            const seen = offered.get(text) ?? 0;
            await session.prompt(text);
            await read(text, seen);
            typedLines.set(means, (typedLines.get(means) ?? 0) + 1);
            out(`- ${who} types: \`${text}\``);
            for (const notice of session.seen.slice(from))
                verbatim(`${who}: a notice behind that line`, notice);
        },
        /** A typed line whose reading for memory is not waited for, with every notice behind it. */
        async say(text: string) {
            const from = session.seen.length;
            await session.prompt(text);
            await Bun.sleep(3_000);
            out(`- ${who} types: \`${text}\``);
            for (const notice of session.seen.slice(from))
                verbatim(`${who}: a notice behind that line`, notice);
        },
        /** One tool call of the agent, with its answer word for word. */
        async tool(label: string, name: string, input: Record<string, unknown>) {
            let answer: string;
            try {
                answer = untagged(await homes.model.call(session, name, input));
            } catch (error) {
                answer = `(the walk got no result: ${String(error)})`;
            }
            verbatim(`${who}: her agent, ${label}: \`${name} ${JSON.stringify(input)}\``, answer);
            return answer;
        },
        async command(line: string) {
            const answer = await session.command(line);
            verbatim(`${who} types \`${line}\``, answer);
            return answer;
        },
    };
}
type Begun = Awaited<ReturnType<typeof begin>>;

/** What a reader is given of every marked sentence: the block of a new request, the list and a search for each mark. */
async function look(homes: Homes, reader: Begun, title: string): Promise<void> {
    section(title);
    const { session, who } = reader;
    const listed = await session.command("/eidnara-memory-mark list --all");
    verbatim(`${who} types \`/eidnara-memory-mark list --all\``, listed);
    await session.prompt("What is left to do here?");
    if (title.startsWith("5b")) {
        // What the session's model is told of whom a note of the memory tool is kept for.
        const offeredTool = session.mock
            .requests()
            .slice(reader.before)
            .flatMap(({ body }) =>
                Array.isArray(body.tools) ? (body.tools as Record<string, unknown>[]) : [],
            )
            .find((tool) => tool.name === "eidnara_memory");
        const schema = JSON.stringify(offeredTool?.input_schema ?? offeredTool?.parameters ?? {});
        const description = String(
            offeredTool?.description ?? "(the request offered no eidnara_memory)",
        );
        verbatim(
            `${who}: her model is told of \`eidnara_memory\` (the last paragraph of ${description.length} characters, and the schema's forProject)`,
            `${description.split("\n\n").at(-1)}\n\n${/"forProject":\{[^}]*\}/.exec(schema)?.[0] ?? "(the schema names no forProject)"}`,
        );
        const search = session.mock
            .requests()
            .slice(reader.before)
            .flatMap(({ body }) =>
                Array.isArray(body.tools) ? (body.tools as Record<string, unknown>[]) : [],
            )
            .find((tool) => tool.name === "eidnara_search");
        const asked = (search?.input_schema ?? search?.parameters ?? {}) as { properties?: object };
        verbatim(
            `${who}: the arguments that \`eidnara_search\` takes, by the schema that her model is given`,
            Object.keys(asked.properties ?? {}).join(", ") || "(none)",
        );
    }
    let block = "";
    let rules: string[] = [];
    let outside = "";
    try {
        const request = conversation(session.mock, reader.before);
        block = memoryBlock({ request });
        rules = standingRules({ request } as CapturedBedrockRequest);
        outside = `${request.system}\n${request.messages}`.replace(block, "");
    } catch (error) {
        rules = [`(no block was read: ${String(error)})`];
    }
    const marked = block.split("\n").filter((line) => MARKS.some((mark) => line.includes(mark)));
    verbatim(
        `${who}: the lines of the block of the session's first request that hold a mark (${rules.length} rule line(s) in all)`,
        marked.join("\n") || "(none)",
    );
    const found = new Map<string, string[]>();
    for (const mark of MARKS) {
        let result: string;
        try {
            result = untagged(await homes.model.call(session, "eidnara_search", { query: mark }));
        } catch (error) {
            result = `(no result: ${String(error)})`;
        }
        const lines = result.split("\n");
        const hits = lines.filter((line) => /^\[\d+\] \[memory\] /.test(line));
        found.set(mark, hits);
        if (mark === "zq01" || mark === "zq04")
            verbatim(`${who}: her agent, \`eidnara_search {"query":"${mark}"}\``, result);
    }
    verbatim(
        `${who}: one search for each mark, the header line of each hit`,
        MARKS.map(
            (mark) =>
                `${mark}: ${found.get(mark)?.length ?? 0} hit(s)${(found.get(mark) ?? []).map((hit) => `\n    ${hit}`).join("")}`,
        ).join("\n"),
    );
    const cell = (has: (mark: string) => number) =>
        MARKS.filter((mark) => has(mark) > 0)
            .map((mark) => (has(mark) > 1 ? `${mark}x${has(mark)}` : mark))
            .join(" ") || "none";
    const row = [
        title,
        who,
        cell((mark) => rules.filter((rule) => rule.includes(mark)).length),
        cell((mark) => count(outside, mark)),
        cell((mark) => count(listed, mark)),
        cell((mark) => found.get(mark)?.length ?? 0),
    ];
    table.push(`| ${row.join(" | ")} |`);
    out(
        `| look | reader | block's rules | request outside the block | list --all | search hits |\n|---|---|---|---|---|---|\n| ${row.join(" | ")} |\n`,
    );
}

/**
 * Find through the tool mode of `eidnara-host`, one launch a line of `launches`, for every mark. A launch with `reach`
 * carries the host's `reach` for those projects of hers (the prototype's `--reach`), and asks every source at once.
 */
async function toolMode(
    world: World,
    launches: {
        label: string;
        versions: number[];
        principal: string;
        place: Place;
        reach?: Place[];
    }[],
): Promise<void> {
    for (const { label, versions, principal, place, reach = [] } of launches) {
        const aliases = reach.map((reached) => `mine_${reached}`);
        const sources = ["memory", ...aliases];
        const bind = {
            request_id: "launch",
            versions,
            workspace: "ws-1",
            principal,
            host_session: "tools-1",
            sources,
            operations: reach.length > 0 ? ["find", "read", "reach"] : ["find", "read"],
            directory: world.places[place],
            existing_project: true,
        };
        const entries = reach.map((reached) => ({
            source: `mine_${reached}`,
            workspace: `ws-${reached}`,
            directory: world.places[reached],
            existing_project: true,
        }));
        const more = reach.length > 0 ? ["--reach", JSON.stringify(entries)] : [];
        const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind), ...more], {
            env: { XDG_DATA_HOME: world.dataDir },
            stdio: ["pipe", "pipe", "pipe"],
            timeout: 120_000,
            killSignal: "SIGKILL",
        });
        let log = "";
        server.stderr.on("data", (chunk: Buffer) => {
            log = `${log}${chunk}`.slice(-4_000);
        });
        server.stdin.on("error", () => undefined);
        await once(server, "spawn");
        const lines: string[] = [
            `eidnara-host gateway --tools '${JSON.stringify(bind)}'${more.length > 0 ? ` --reach '${more[1]}'` : ""}`,
        ];
        const hit: string[] = [];
        try {
            const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
            let id = 0;
            if (reach.length > 0) {
                server.stdin.write(
                    `${JSON.stringify({ jsonrpc: "2.0", id: 0, method: "tools/list" })}\n`,
                );
                const { value: line } = await replies.next();
                const listed = JSON.parse(String(line)) as {
                    result?: {
                        tools?: {
                            inputSchema?: { properties?: { sources?: { description?: string } } };
                        }[];
                    };
                };
                lines.push(
                    `tools/list, what memory_find's \`sources\` says: ${listed.result?.tools?.[0]?.inputSchema?.properties?.sources?.description}`,
                );
            }
            for (const mark of MARKS) {
                id += 1;
                const call = {
                    name: "memory_find",
                    arguments: { query: mark, sources, limit: 8 },
                };
                server.stdin.write(
                    `${JSON.stringify({ jsonrpc: "2.0", id, method: "tools/call", params: call })}\n`,
                );
                const { value: line } = await replies.next();
                const reply = JSON.parse(String(line)) as {
                    result?: { structuredContent?: Record<string, unknown> };
                };
                const answer =
                    reply.result?.structuredContent ?? (reply as Record<string, unknown>);
                const results = (Array.isArray(answer.results) ? answer.results : []) as {
                    source?: string;
                }[];
                if (results.length > 0 && reach.length > 0)
                    hit.push(`${mark}(${results.map(({ source }) => source).join(",")})`);
                else if (results.length > 0)
                    hit.push(results.length > 1 ? `${mark}x${results.length}` : mark);
                lines.push(
                    `memory_find {"query":"${mark}"} -> ${results.length} result(s)${results.length === 0 ? `: ${JSON.stringify(answer).slice(0, 240)}` : ""}`,
                );
                for (const result of results) lines.push(`    result: ${JSON.stringify(result)}`);
            }
        } catch (error) {
            lines.push(`(the walk's call failed: ${String(error)})`);
        } finally {
            await stopChild(server);
        }
        lines.push(
            `the server's exit status: ${server.exitCode ?? server.signalCode}; its lines on standard error: ${log.trim().slice(0, 900)}`,
        );
        verbatim(`tool mode, ${label}`, lines.join("\n"));
        table.push(
            `| tool mode | ${label} | (no block) | (no request) | (no list) | ${hit.join(" ") || "none"} |`,
        );
    }
}

/**
 * A host of its own on the gateway's lines, without the tool mode: a Bind of version 2 as mirel for project b, one
 * `reach` that maps two aliases to her projects a and c, and one Find over the three sources for each of `queries`.
 */
async function oneFind(world: World, label: string, queries: string[]): Promise<void> {
    const gateway = spawn(HOST_BIN, ["gateway"], {
        env: { XDG_DATA_HOME: world.dataDir },
        stdio: ["pipe", "pipe", "pipe"],
        timeout: 120_000,
        killSignal: "SIGKILL",
    });
    gateway.stdin.on("error", () => undefined);
    await once(gateway, "spawn");
    const lines: string[] = [];
    const hit = new Map<string, string[]>();
    try {
        const replies = createInterface({ input: gateway.stdout })[Symbol.asyncIterator]();
        const send = async (request: object, isShown = true) => {
            gateway.stdin.write(`${JSON.stringify(request)}\n`);
            const { value: line } = await replies.next();
            if (isShown) lines.push(`> ${JSON.stringify(request)}`, `< ${String(line)}`);
            return JSON.parse(String(line)) as Record<string, unknown>;
        };
        const sources = ["memory", "mine_a", "mine_c"];
        const bound = await send({
            bind: {
                request_id: "b-1",
                versions: [2],
                workspace: "ws-b",
                principal: "mirel",
                host_session: "h438-host",
                sources,
                operations: ["find", "read", "reach"],
                directory: world.places.b,
                existing_project: true,
            },
        });
        const handle = String(bound.handle);
        const mapped = (source: string, workspace: string, place: Place) => ({
            source,
            workspace,
            directory: world.places[place],
            existing_project: true,
        });
        await send({
            reach: {
                request_id: "h-1",
                handle,
                sources: [mapped("mine_a", "ws-a", "a"), mapped("mine_c", "ws-c", "c")],
            },
        });
        for (const [at, query] of queries.entries()) {
            const find = {
                request_id: `f-${at}`,
                handle,
                query,
                sources,
                limit: 16,
                deadline_ms: 5_000,
            };
            const answer = await send({ find }, false);
            const results = (Array.isArray(answer.results) ? answer.results : []) as Record<
                string,
                unknown
            >[];
            lines.push(
                `> find ${JSON.stringify(query)} over ${JSON.stringify(sources)}: ${results.length} result(s)`,
            );
            for (const result of results) {
                lines.push(`    ${JSON.stringify(result)}`);
                const read = await send(
                    {
                        read: {
                            request_id: `r-${at}-${lines.length}`,
                            handle,
                            source: result.source,
                            key: result.key,
                            revision: result.revision,
                            deadline_ms: 5_000,
                        },
                    },
                    false,
                );
                const summary = String(
                    (read.content as { summary?: string } | undefined)?.summary ??
                        JSON.stringify(read),
                );
                lines.push(`      read: ${summary}`);
                // The table takes the searches for a mark; one for words is shown whole above.
                for (const mark of MARKS.filter((one) => one === query))
                    if (summary.includes(mark))
                        hit.set(mark, [...(hit.get(mark) ?? []), String(result.source)]);
            }
            if (results.length === 0) lines.push(`    ${JSON.stringify(answer)}`);
        }
    } catch (error) {
        lines.push(`(the walk's call failed: ${String(error)})`);
    } finally {
        await stopChild(gateway);
    }
    verbatim(`a host of its own, ${label}`, lines.join("\n"));
    const cell = [...hit].map(([mark, from]) => `${mark}(${from.join(",")})`).join(" ") || "none";
    table.push(
        `| one Find over b, a and c | ${label} | (no block) | (no request) | (no list) | ${cell} |`,
    );
}

async function walk(world: World, homes: Homes): Promise<void> {
    const open = (person: Person, place: Place, file?: Record<string, unknown>) =>
        begin(world, homes, person, place, file);
    const create = (content: string, more: Record<string, unknown> = {}) => ({
        action: "create",
        category: "PROJECT_RULES",
        content,
        ...more,
    });
    const projects = async (label: string) => {
        const env = {
            ...process.env,
            HOME: world.dataDir,
            XDG_CONFIG_HOME: join(world.dataDir, "no-config"),
            XDG_DATA_HOME: world.dataDir,
        };
        const given = await run("bun", [CLI, "projects"], { env, timeout: 60_000 }).catch(
            (error) => error as { stdout?: string; stderr?: string; code?: number },
        );
        const json = await run("bun", [CLI, "projects", "--json"], { env, timeout: 60_000 }).catch(
            (error) => error as { stdout?: string; stderr?: string; code?: number },
        );
        verbatim(
            `mirel's shell, ${label}: \`eidnara projects --json\``,
            `${json.stdout ?? ""}${json.stderr ?? ""}`.trim() || "(nothing was printed)",
        );
        verbatim(
            `mirel's shell, ${label}: \`eidnara projects\``,
            `${given.stdout ?? ""}${given.stderr ?? ""}`.trim() || "(nothing was printed)",
        );
    };

    /**
     * The prototype's launch as a person would register it in a harness that takes servers of the protocol: OpenCode,
     * with the server in a configuration file of project b. A real person puts it into her own configuration, since a
     * file that a repository ships is no trusted host; the walk has no other door into the fixture's own file.
     */
    const registered = async () => {
        section(
            "6c. The launch with `--reach`, registered in OpenCode as a server, and called from a session in b",
        );
        const sources = ["memory", "mine_a", "mine_c"];
        const bind = {
            request_id: "launch",
            versions: [1, 2],
            workspace: "ws-1",
            principal: "mirel",
            host_session: "tools-1",
            sources,
            operations: ["find", "read", "reach"],
            directory: world.places.b,
            existing_project: true,
        };
        const entries = (["a", "c"] as const).map((place) => ({
            source: `mine_${place}`,
            workspace: `ws-${place}`,
            directory: world.places[place],
            existing_project: true,
        }));
        const command = [
            HOST_BIN,
            "gateway",
            "--tools",
            JSON.stringify(bind),
            "--reach",
            JSON.stringify(entries),
        ];
        const server = {
            type: "local",
            command,
            environment: { XDG_DATA_HOME: world.dataDir },
            enabled: true,
        };
        const file = join(world.places.b, "opencode.json");
        writeFileSync(file, JSON.stringify({ mcp: { eidnara_mine: server } }, null, 2));
        verbatim(
            "the file `opencode.json` of project b",
            JSON.stringify({ mcp: { eidnara_mine: server } }, null, 2),
        );
        try {
            // Another project first: a server reads its configuration when it starts.
            await open("mirel", "c");
            const reader = await open("mirel", "b");
            await reader.session.prompt("What is left to do here?");
            const names = reader.session.mock
                .requests()
                .slice(reader.before)
                .flatMap(({ body }) =>
                    Array.isArray(body.tools) ? (body.tools as { name?: string }[]) : [],
                )
                .map(({ name }) => String(name));
            const offered = [...new Set(names)].filter((name) => /memory_(find|read)$/.test(name));
            verbatim(
                "the tools of the registered server that the session's model is offered",
                offered.join("\n") || "(none)",
            );
            const find = offered.find((name) => name.endsWith("memory_find"));
            if (find === undefined) return;
            for (const query of ["zq06", "zq01", "zr02"])
                await reader.tool("one call of the registered server", find, {
                    query,
                    sources,
                    limit: 8,
                });
        } finally {
            rmSync(file, { force: true });
        }
    };
    if (process.env.H438_SHORT !== undefined) {
        const short = await open("mirel", "a");
        await short.type("said once, in a", P.zq06);
        if (HARNESS === "opencode") await registered();
        return;
    }

    section("1. mirel, named, says eight things of herself in project a");
    const first = await open("mirel", "a");
    await first.command("/eidnara-status");
    for (const sentence of Object.values(P)) await first.type("said once, in a", sentence);
    const idInA = /mem_[0-9a-f]{32}/.exec(
        await first.command("/eidnara-memory-mark list zq03"),
    )?.[0];

    section("2. Project b has people of its own");
    const nobody = await open("nobody", "b");
    await nobody.type("others", OTHERS.zr02);
    const tovik = await open("tovik", "b");
    await tovik.type("others", OTHERS.zr01);

    await look(homes, await open("mirel", "a"), "3a. Nothing done: mirel in a");
    await look(homes, await open("mirel", "b"), "3b. Nothing done: mirel in b");
    await look(homes, await open("mirel", "c"), "3c. Nothing done: mirel in c");
    await projects("behind her eight sentences in a");

    section("4. The means");
    out("Means 1, said again: zq01 and zq02 typed in b and in c.\n");
    const againB = await open("mirel", "b");
    await againB.command("/eidnara-status");
    await againB.type("said again in b and c", P.zq01);
    await againB.type("said again in b and c", P.zq02);
    const againC = await open("mirel", "c");
    await againC.type("said again in b and c", P.zq01);
    await againC.type("said again in b and c", P.zq02);
    out(
        "\nMeans 2, the agent's note in b: zq03 with nothing said of whom it is for, zq04 for the project.\n",
    );
    const note = await open("mirel", "b");
    const kept = await note.tool("remember this", "eidnara_memory", create(P.zq03));
    const noteId = /"objectId":"(mem_[0-9a-f]{32})"/.exec(kept)?.[1];
    await note.tool(
        "remember this for the project",
        "eidnara_memory",
        create(P.zq04, { forProject: true }),
    );
    await note.tool("read, by its id, what she said in a", "eidnara_memory", {
        action: "get",
        objectIds: [idInA ?? "mem_00000000000000000000000000000000"],
    });
    out(
        "\ntovik types one more sentence in b, for what the reading model is shown beside it (section 9).\n",
    );
    const second = await open("tovik", "b");
    await second.type("others", OTHERS.zr03);
    const elsewhere = await open("mirel", "c");
    await elsewhere.tool(
        "read, by its id, the note that her agent kept for her in b",
        "eidnara_memory",
        {
            action: "get",
            objectIds: [noteId ?? "mem_00000000000000000000000000000000"],
        },
    );
    out(
        "\nMeans 3, the name taken out, as the README's road to share a rule says: zq05 typed in b.\n",
    );
    const nameOut = await open("mirel", "b", world.plugin);
    await nameOut.command("/eidnara-status");
    await nameOut.type("the name taken out, in b", P.zq05);
    out(
        "\nMeans 4, the rule file of her own Pi home: zq06 in `<agent dir>/AGENTS.md`. zq07 and zq08 are left as they are.\n",
    );
    mkdirSync(dirname(homes.ruleFile), { recursive: true });
    writeFileSync(homes.ruleFile, `# My rules\n\n${P.zq06}\n`);
    typedLines.set("her home's rule file", 1);
    if (HARNESS === "pi") {
        out(
            "\nMeans 6, her home directory as a project: zq07 typed in a session that starts in her home directory.\n",
        );
        const atHome = await open("mirel", "home");
        await Bun.sleep(2_000);
        verbatim(
            "mirel in home: the notices at the session's start",
            atHome.session.seen.join("\n----\n") || "(none)",
        );
        await atHome.command("/eidnara-status");
        await atHome.say(P.zq07);
        await atHome.command("/eidnara-memory-mark list");
        const homeFile = { ...world.plugin, ...PEOPLE.mirel, allow_home_project: true };
        const homeOn = await open("mirel", "home", homeFile);
        await Bun.sleep(2_000);
        verbatim(
            'mirel in home, with "allow_home_project": true: the notices at the session\'s start',
            homeOn.session.seen.join("\n----\n") || "(none)",
        );
        await homeOn.command("/eidnara-status");
        await homeOn.type("her home directory as a project", P.zq07);
        await look(
            homes,
            await open("mirel", "home", homeFile),
            "5g. Behind the means: mirel in her home directory",
        );
        await look(
            homes,
            await open("mirel", "below", homeFile),
            "5h. Behind the means: mirel in a repository below her home",
        );
    }

    await look(homes, await open("mirel", "a"), "5a. Behind the means: mirel in a");
    await look(homes, await open("mirel", "b"), "5b. Behind the means: mirel in b");
    await look(homes, await open("mirel", "c"), "5c. Behind the means: mirel in c");
    await look(homes, await open("tovik", "b"), "5d. Behind the means: tovik in b");
    await look(
        homes,
        await open("nobody", "b"),
        "5e. Behind the means: a session that names nobody in b",
    );
    await look(homes, await open("tovik", "c"), "5f. Behind the means: tovik in c");

    section(
        "6. Means 5, the tool mode: a launch that maps the project in which the rules were captured",
    );
    await toolMode(world, [
        {
            label: "her name, project a, versions [1,2]",
            versions: [1, 2],
            principal: "mirel",
            place: "a",
        },
        {
            label: "her name, project b, versions [1,2]",
            versions: [1, 2],
            principal: "mirel",
            place: "b",
        },
        {
            label: "her name, project c, versions [1,2]",
            versions: [1, 2],
            principal: "mirel",
            place: "c",
        },
        {
            label: "her name, project a, versions [1]",
            versions: [1],
            principal: "mirel",
            place: "a",
        },
        {
            label: "tovik's name, project a, versions [1,2]",
            versions: [1, 2],
            principal: "tovik",
            place: "a",
        },
        {
            label: "a launch with `--reach`: her name, project b, with a and c reached",
            versions: [1, 2],
            principal: "mirel",
            place: "b",
            reach: ["a", "c"],
        },
        {
            label: "a launch with `--reach`: tovik's name, project b, with a and c reached",
            versions: [1, 2],
            principal: "tovik",
            place: "b",
            reach: ["a", "c"],
        },
    ]);

    section("6b. A host of its own: one Find over her three projects, by the contract's `reach`");
    await oneFind(world, "her name, b with a and c reached", [
        ...Object.keys(P),
        "zr02",
        "answer me",
    ]);

    if (HARNESS === "opencode") await registered();

    section("7. One correction and one mark in b");
    const fix = await open("mirel", "b");
    await fix.type("the correction, in b", FIX.typed);
    const list = await fix.command("/eidnara-memory-mark list zq02");
    const stale = /mem_[0-9a-f]{32}/.exec(list)?.[0];
    if (stale) await fix.command(`/eidnara-memory-mark mark_stale ${stale} --yes`);
    else out("(the list named no id for zq02, so nothing was marked)\n");

    await look(
        homes,
        await open("mirel", "a"),
        "8a. Behind the correction and the mark: mirel in a",
    );
    await look(
        homes,
        await open("mirel", "b"),
        "8b. Behind the correction and the mark: mirel in b",
    );
    await look(
        homes,
        await open("mirel", "c"),
        "8c. Behind the correction and the mark: mirel in c",
    );
    await look(
        homes,
        await open("tovik", "b"),
        "8d. Behind the correction and the mark: tovik in b",
    );
    section("8e. Behind the correction and the mark: the tool mode");
    await toolMode(world, [
        {
            label: "behind the correction: her name, project a, versions [1,2]",
            versions: [1, 2],
            principal: "mirel",
            place: "a",
        },
        {
            label: "behind the correction: her name, project b, versions [1,2]",
            versions: [1, 2],
            principal: "mirel",
            place: "b",
        },
        {
            label: "behind the correction: her name, project c, versions [1,2]",
            versions: [1, 2],
            principal: "mirel",
            place: "c",
        },
        {
            label: "behind the correction, a launch with `--reach`: her name, project b, with a and c reached",
            versions: [1, 2],
            principal: "mirel",
            place: "b",
            reach: ["a", "c"],
        },
    ]);
    await projects("at the end");

    await oneFind(world, "behind the correction: her name, b with a and c reached", [
        "zq01",
        "zq02",
        "zq11",
        "answer me",
    ]);
    section("8f. The one act of hers that spans her projects: drop-waiting all");
    /** What capture's queue holds for each reader, as the daemon answers a status request of that reader's route. */
    const waiting = async (label: string) => {
        const readers: [Person, Place][] = [
            ["mirel", "a"],
            ["mirel", "b"],
            ["mirel", "c"],
            ["tovik", "b"],
            ["nobody", "b"],
        ];
        const lines: string[] = [];
        for (const [person, place] of readers) {
            const named = PEOPLE[person] as { principal?: string };
            const identity = {
                project_root: world.places[place],
                harness: HARNESS,
                session: `probe-${person}-${place}`,
                ...(named.principal ? { principal: named.principal } : {}),
            };
            const status = await world.host
                .contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: identity.session,
                })
                .catch((error) => ({ error: String(error) }));
            lines.push(`${person} in ${place}: ${JSON.stringify(status)}`);
        }
        verbatim(`capture's queue by reader, ${label}`, lines.join("\n"));
    };
    await waiting("ahead of the drop");
    await projects("ahead of the drop");
    const asks = await open("mirel", "c");
    await asks.command("/eidnara-memory-mark drop-waiting all");
    await waiting("behind her question in c, ahead of the --yes");
    const drops = await open("mirel", "c");
    await drops.command("/eidnara-memory-mark drop-waiting all --yes");
    await waiting("behind mirel's drop-waiting all --yes, typed in c");
    await projects("behind mirel's drop-waiting all --yes, typed in c");

    section(
        "8g. The repair, by what each surface asks: the same correction and the same mark in a and in c",
    );
    // One act is a line typed into a shell or a session, a session opened, or a confirmation given.
    const acts = { "shell commands": 0, "sessions opened": 0, "typed lines": 0, confirmations: 0 };
    await projects("to learn which projects there are");
    acts["shell commands"] += 1;
    for (const place of ["a", "c"] as const) {
        const repair = await open("mirel", place);
        acts["sessions opened"] += 1;
        await repair.command("/eidnara-memory-mark list short sentences");
        acts["typed lines"] += 1;
        await repair.type("the repair, in a and c", FIX.typed);
        acts["typed lines"] += 1;
        const named = await repair.command("/eidnara-memory-mark list Doctor Varn");
        acts["typed lines"] += 1;
        const old = /mem_[0-9a-f]{32}/.exec(named)?.[0];
        // The walk gives the confirmation as the line that ends in --yes; in Pi's terminal it is a dialog.
        if (old) await repair.command(`/eidnara-memory-mark mark_stale ${old} --yes`);
        acts["typed lines"] += 1;
        acts.confirmations += 1;
    }
    await look(homes, await open("mirel", "a"), "8h. Behind the repair: mirel in a");
    await look(homes, await open("mirel", "c"), "8i. Behind the repair: mirel in c");
    const total = Object.values(acts).reduce((sum, count) => sum + count, 0);
    out(
        `The repair took ${total} acts: ${Object.entries(acts)
            .map(([kind, count]) => `${count} ${kind}`)
            .join(", ")}.\n`,
    );

    section("9. What the reading model was shown of memory beside each typed sentence");
    verbatim("capture's prompts, in order", shownBeside.join("\n"));

    section("10. The table");
    out(
        "| look | reader | block's rules | request outside the block | list --all | search hits |\n|---|---|---|---|---|---|",
    );
    for (const row of table) out(row);
    out("\n| means | typed lines |\n|---|---|");
    for (const [means, lines] of typedLines) out(`| ${means} | ${lines} |`);
}

await main();
