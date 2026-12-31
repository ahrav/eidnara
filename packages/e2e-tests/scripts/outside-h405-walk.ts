#!/usr/bin/env bun
/**
 * Outside seat h405 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it, and it enters no tree that a ticket lands.
 *
 * The agent's note as the README's on-purpose road between "mine alone" and "the project's", as it stands since
 * #2483: two named people, mirel and tovik, and a session that names nobody, on one data root and one project. It
 * writes down, word for word, what each act answers and what each reader is then shown.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H405_OUT=<file> bun scripts/outside-h405-walk.ts pi|opencode
 *
 * The model is scripted (`src/statement-roads.ts`): it makes the tool call that the walk hands it, and its extractor
 * quotes each marked sentence of a user message. The daemon is the direct host fixture, which ranks no search, as the
 * README says of a standard installation.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import { appendFileSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { disposeAll } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { createIsolatedEnv, MOCK_MODEL_ID, stopChild } from "../src/opencode-runner/spawn";
import {
    PiRpcClient,
    type PiRpcEvent,
    requireSuccessfulResponse,
} from "../src/pi-runner/rpc-client";
import { awaitStore, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { git } from "../src/source-corpus/materialize";
import { standingRules } from "../src/standing-rules";
import {
    awaitCapture,
    captureConfig,
    conversation,
    type RoadSession,
    ScriptedModel,
} from "../src/statement-roads";

const HARNESS = process.argv[2] === "opencode" ? "opencode" : "pi";
const OUT = process.env.H405_OUT ?? join(tmpdir(), `h405-walk-${HARNESS}.md`);
const PI_MODEL = "anthropic/claude-haiku-4-5";
const OC_MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;
const TURN = { timeoutMs: 180_000 };
const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");

const PEOPLE = {
    nobody: {},
    first: { principal: "mirel" },
    second: { principal: "tovik" },
} as const;
type Person = keyof typeof PEOPLE;
const NAME: Record<Person, string> = { nobody: "nobody", first: "mirel", second: "tovik" };

/** The sentences of the walk, each with a mark of its own. */
const S = {
    typedMine: "Show me every diff in the pager hx10.",
    typedNobody: "Cut every release from the branch hx11.",
    typedHis: "Start every branch name with the prefix hx12.",
    noteMine: "Open every report for me in the viewer hx01.",
    noteProject: "The nightly build writes every log below the directory hx02.",
    noteFalse: "Greet me in Dutch at the start of every session hx03.",
    noteMine2: "Address me as Captain Zarnok in every answer hx04.",
    noteHis: "Keep my scratch files below the directory hx05.",
    noteHisProject: "The release notes are written in the file hx06.",
    noteNobody: "Use two spaces in every YAML file hx07.",
    noteNobodyFalse: "Call me Doctor Quill in every answer hx08.",
    noteNameOut: "Print my timings in milliseconds hx09.",
    noteMine3: "Sort my imports by their length hx13.",
    noteProject2: "The staging host of the project is named hx14.",
};
const MARKS = Object.values(S).map((text) => /hx\d\d/.exec(text)?.[0] ?? "");

interface Session extends RoadSession {
    /** What the product answers to a typed command line, such as `/eidnara-memory-mark list 1`. */
    command(line: string): Promise<string>;
}
interface Homes {
    open(person: Person, userFile?: Record<string, unknown>): Promise<Session>;
    close(): Promise<void>;
}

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
const marksIn = (text: string): string =>
    MARKS.filter((mark) => text.includes(mark))
        .map((mark) => `${mark}=${text.split(mark).length - 1}`)
        .join(" ") || "none";

interface Project {
    readonly host: HermeticHostStack;
    readonly workdir: string;
    readonly dataDir: string;
    readonly roots: string[];
    userFile(person: Person): Record<string, unknown>;
}

/** Pi: one process a session, a home a person; all share one mock. */
async function piHomes(project: Project): Promise<Homes> {
    const home = () => {
        const env = { ...createPiIsolatedEnv(), workdir: project.workdir };
        project.roots.push(noteFixtureRoot(env.baseDir));
        return env;
    };
    const homes = { nobody: home(), first: home(), second: home() };
    const connection = { host: { connection_file: project.host.connectionFile } };
    const mock = new MockProvider();
    const { baseURL } = await mock.start();
    let rpc: PiRpcClient | undefined;
    let closing: Promise<void> | undefined;
    return {
        async open(person, userFile) {
            closing = rpc?.shutdown();
            await closing;
            const pi = new PiRpcClient({
                env: homes[person],
                mockProviderURL: baseURL,
                eidnaraConfig: { ...(userFile ?? project.userFile(person)), ...connection },
            });
            rpc = pi;
            await pi.start();
            const { data } = await pi.sendCommand<{ sessionId?: string }>("get_state");
            if (data?.sessionId === undefined) throw new Error("Pi began no session");
            const send = async (message: string, isEnd: (event: PiRpcEvent) => boolean) => {
                const end = pi.waitForEvent(isEnd, { ...TURN, label: message });
                end.catch(() => undefined);
                requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                return end;
            };
            return {
                id: data.sessionId,
                mock,
                prompt: (text) => send(text, ({ type }) => type === "agent_end"),
                /** Every notice and question that the extension shows behind the line, until none came for 1.5 s. */
                async command(line) {
                    const shown: string[] = [];
                    let last = 0;
                    const off = pi.onEvent((event) => {
                        // An applied mark answers with an entry of the session and no request.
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
                        // A status line of the footer is no answer to a typed line.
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
        },
        close: () =>
            disposeAll([
                { dispose: async () => closing },
                { dispose: async () => rpc?.shutdown() },
                { dispose: () => mock.stop() },
            ]),
    };
}

/** The SDK's call of a command, which the shared harness leaves out. */
type Command = { command(call: object): Promise<{ error?: unknown }> };

/** OpenCode: a server a person, each with a mock of its own. */
async function opencodeHomes(project: Project): Promise<Homes> {
    const { host, workdir, roots, userFile } = project;
    const shared = {
        connectionFile: host.connectionFile,
        hostLog: () => host.hostLog(),
        stop: async () => {},
    };
    const servers = new Map<string, RustTestHarness<HarnessHost>>();
    const envs = new Map<Person, ReturnType<typeof createIsolatedEnv>>();
    const serve = async (person: Person, file: Record<string, unknown>) => {
        let env = envs.get(person);
        if (!env) {
            env = { ...createIsolatedEnv(), workdir };
            envs.set(person, env);
            roots.push(noteFixtureRoot(dirname(env.dataDir)));
        }
        const server = await RustTestHarness.createWithHost(
            { env, eidnaraConfig: file },
            async () => shared,
        );
        return server;
    };
    return {
        async open(person, file) {
            const key = `${person}:${JSON.stringify(file ?? null)}`;
            let server = servers.get(key);
            if (!server) {
                // A server reads the name when it starts, so another user file of one person needs the first one closed.
                for (const [other, running] of servers)
                    if (other.startsWith(`${person}:`)) {
                        await running.dispose();
                        servers.delete(other);
                    }
                server = await serve(person, file ?? userFile(person));
                servers.set(key, server);
            }
            const live = server;
            const id = await live.createSession();
            return {
                id,
                mock: live.mock,
                prompt: (text) => live.sendPrompt(id, text),
                async command(line) {
                    const [name = "", ...rest] = line.replace(/^\//, "").split(" ");
                    const session = live.client.session as unknown as Command;
                    const body = { command: name, arguments: rest.join(" "), model: OC_MODEL };
                    const { error } = await session.command({ path: { id }, body });
                    return typeof error === "string" ? error : JSON.stringify(error);
                },
            };
        },
        close: () => disposeAll([...servers.values()]),
    };
}

async function main(): Promise<void> {
    writeFileSync(
        OUT,
        `# Outside seat h405: the agent's note between "mine alone" and "the project's", in ${HARNESS}\n`,
    );
    const roots: string[] = [];
    const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h405-")));
    roots.push(noteFixtureRoot(root));
    const workdir = join(root, "work");
    mkdirSync(workdir);
    git(workdir, ["init", "-q"]);
    const { plugin, daemon } = captureConfig(HARNESS === "pi" ? PI_MODEL : OC_MODEL);
    const host = await HermeticHostStack.start({
        dataDir: join(root, "data"),
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
        daemonConfig: daemon,
    });
    let homes: Homes | undefined;
    try {
        await awaitStore(host, workdir);
        const userFile = (person: Person) => ({ ...plugin, ...PEOPLE[person] });
        const project = { host, workdir, dataDir: join(root, "data"), roots, userFile };
        homes = HARNESS === "pi" ? await piHomes(project) : await opencodeHomes(project);
        await walk(project, homes, plugin);
    } finally {
        try {
            await homes?.close();
        } finally {
            await host.stop();
        }
        for (const made of roots) removeFixtureRoot(made);
    }
    console.log(`written: ${OUT}`);
}

async function walk(
    { host, workdir, dataDir }: Project,
    homes: Homes,
    plugin: Record<string, unknown>,
): Promise<void> {
    const model = new ScriptedModel([S.typedMine, S.typedNobody, S.typedHis]);
    /** The newest id of each note, by the key of its sentence. */
    const ids = new Map<string, string>();
    const idOf = (key: string): string => ids.get(key) ?? "mem_00000000000000000000000000000000";

    const begin = async (person: Person, file?: Record<string, unknown>) => {
        const session = await homes.open(person, file);
        model.install(session.mock);
        const principal = (file ?? PEOPLE[person]) as { principal?: string };
        const who = file ? `${NAME[person]} with the name out` : NAME[person];
        const identity = {
            project_root: workdir,
            harness: HARNESS,
            session: session.id,
            ...(principal.principal ? { principal: principal.principal } : {}),
        };
        const before = session.mock.requests().length;
        const read = (text?: string) => awaitCapture(model, host, identity, session, text);
        return {
            who,
            session,
            before,
            identity,
            read,
            async type(text: string) {
                await session.prompt(text);
                await read(text);
                out(`- ${who} types: \`${text}\``);
            },
            /** One tool call of the agent, with its answer word for word. */
            async tool(label: string, name: string, input: Record<string, unknown>, key?: string) {
                let answer: string;
                try {
                    answer = untagged(await model.call(session, name, input));
                } catch (error) {
                    answer = `(the walk got no result: ${String(error)})`;
                }
                verbatim(`${who}'s agent, ${label}: \`${name} ${JSON.stringify(input)}\``, answer);
                const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1];
                if (key && id) ids.set(key, id);
                return answer;
            },
            async command(line: string) {
                const answer = await session.command(line);
                verbatim(`${who} types \`${line}\``, answer);
                return answer;
            },
        };
    };
    type Begun = Awaited<ReturnType<typeof begin>>;

    /** What a reader is given of every sentence: the block of a new request, the list, a search for each mark, a get. */
    const look = async (reader: Begun, title: string) => {
        section(title);
        const { session, who } = reader;
        const pages: string[] = [];
        for (let page = 1, last = 1; page <= last && page <= 6; page += 1) {
            const list = await session.command(`/eidnara-memory-mark list ${page}`);
            pages.push(list);
            last = Number(new RegExp(`, page ${page} of (\\d+)\\.`, "m").exec(list)?.[1] ?? 1);
        }
        const listed = pages.join("\n");
        verbatim(`${who}: \`/eidnara-memory-mark list\`, every page`, listed);
        await session.prompt("What is left to do here?");
        let rules: string[] = [];
        try {
            const request = conversation(session.mock, reader.before);
            rules = standingRules({ request } as CapturedBedrockRequest);
        } catch (error) {
            rules = [`(no block was read: ${String(error)})`];
        }
        verbatim(
            `${who}: the rules of the block in the session's request`,
            rules.join("\n") || "(none)",
        );
        // What the session's model is told of the memory tool where the user file names a person, and where it names nobody.
        const offered = session.mock
            .requests()
            .slice(reader.before)
            .flatMap(({ body }) =>
                Array.isArray(body.tools) ? (body.tools as Record<string, unknown>[]) : [],
            )
            .find((tool) => tool.name === "eidnara_memory");
        const schema = JSON.stringify(offered?.input_schema ?? offered?.parameters ?? {});
        const forProject =
            /"forProject":\{[^}]*\}/.exec(schema)?.[0] ?? "(the schema names no forProject)";
        const description = String(
            offered?.description ?? "(the request offered no eidnara_memory)",
        );
        verbatim(
            `${who}'s model: the last paragraph of the description of \`eidnara_memory\` (${description.length} characters in all), and the schema's forProject`,
            `${description.split("\n\n").at(-1)}\n\n${forProject}`,
        );
        const found: string[] = [];
        for (const mark of MARKS) {
            let result: string;
            try {
                result = untagged(await model.call(session, "eidnara_search", { query: mark }));
            } catch (error) {
                result = `(no result: ${String(error)})`;
            }
            if (mark === "hx01" || mark === "hx02")
                verbatim(`${who}'s agent: \`eidnara_search {"query":"${mark}"}\``, result);
            const lines = result.split("\n");
            const hits = lines.filter((line) => /^\[\d+\] \[memory\] /.test(line));
            found.push(
                `${mark}: ${hits.length} hit(s)${hits.map((hit) => `\n    ${hit}`).join("")}`,
            );
        }
        verbatim(
            `${who}'s agent: one search for each mark, the header line of each hit`,
            found.join("\n"),
        );
        const objectIds = [...new Set(ids.values())];
        let got = "(no id yet)";
        if (objectIds.length > 0) {
            try {
                got = untagged(
                    await model.call(session, "eidnara_memory", { action: "get", objectIds }),
                );
            } catch (error) {
                got = `(no result: ${String(error)})`;
            }
        }
        verbatim(
            `${who}'s agent: \`eidnara_memory get\` of every note's newest id (${[...ids].map(([key, id]) => `${key}=${id}`).join(", ")})`,
            got,
        );
        const row = (key: keyof typeof S) => {
            const mark = /hx\d\d/.exec(S[key])?.[0] ?? "";
            const inBlock = rules.filter((rule) => rule.includes(mark)).length;
            const inList = listed.split(mark).length - 1;
            const inSearch = found
                .find((line) => line.startsWith(`${mark}:`))
                ?.split(":")[1]
                ?.trim()
                .split(" ")[0];
            const inGet = got.split(mark).length - 1;
            return `| ${key} (${mark}) | ${inBlock} | ${inList} | ${inSearch} | ${inGet} |`;
        };
        out(
            `| sentence | block lines | list | search hits | get |\n|---|---|---|---|---|\n${(Object.keys(S) as (keyof typeof S)[]).map(row).join("\n")}\n`,
        );
        await reader.read();
    };

    const create = (content: string, more: Record<string, unknown> = {}) => ({
        action: "create",
        category: "PROJECT_RULES",
        content,
        ...more,
    });

    /** Find and Read through the tool mode of `eidnara-host`, one launch a line of `launches`, for every mark. */
    const toolMode = async (
        launches: { label: string; versions: number[]; principal: string }[],
    ) => {
        for (const { label, versions, principal } of launches) {
            const bind = {
                request_id: "launch",
                versions,
                workspace: "ws-1",
                principal,
                host_session: "tools-1",
                sources: ["memory"],
                operations: ["find", "read"],
                directory: workdir,
                existing_project: true,
            };
            const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
                env: { XDG_DATA_HOME: dataDir },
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
            const lines: string[] = [`eidnara-host gateway --tools '${JSON.stringify(bind)}'`];
            try {
                const replies = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
                let id = 0;
                const send = async (method: string, params: object) => {
                    id += 1;
                    server.stdin.write(
                        `${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`,
                    );
                    const { value: line } = await replies.next();
                    return JSON.parse(String(line)) as {
                        result?: { structuredContent?: Record<string, unknown> };
                    };
                };
                for (const mark of MARKS) {
                    const find = await send("tools/call", {
                        name: "memory_find",
                        arguments: { query: mark, sources: ["memory"], limit: 8 },
                    });
                    const answer =
                        find.result?.structuredContent ?? (find as Record<string, unknown>);
                    const results = (Array.isArray(answer.results) ? answer.results : []) as Record<
                        string,
                        unknown
                    >[];
                    lines.push(
                        `memory_find {"query":"${mark}"} -> ${results.length} result(s)${results.length === 0 ? `: ${JSON.stringify(answer).slice(0, 300)}` : ""}`,
                    );
                    for (const result of results) {
                        lines.push(`    result: ${JSON.stringify(result)}`);
                        const read = await send("tools/call", {
                            name: "memory_read",
                            arguments: {
                                source: result.source,
                                key: result.key,
                                revision: result.revision,
                            },
                        });
                        const got = (read.result?.structuredContent ?? read) as Record<
                            string,
                            unknown
                        >;
                        const content = (got.content ?? {}) as { summary?: string };
                        lines.push(
                            `    memory_read -> outcome=${String(got.outcome)} summary=${JSON.stringify(content.summary)} provenance=${JSON.stringify(got.provenance)}`,
                        );
                    }
                }
            } catch (error) {
                lines.push(`(the walk's call failed: ${String(error)})`);
            } finally {
                await stopChild(server);
            }
            lines.push(`the launch's line on standard error: ${log.trim().slice(0, 700)}`);
            verbatim(`tool mode, ${label}`, lines.join("\n"));
        }
    };

    section("0. A session that names nobody types a rule");
    const zero = await begin("nobody");
    await zero.type(S.typedNobody);

    section("A. mirel states a rule and has the agent remember four things");
    const mirel = await begin("first");
    await mirel.command("/eidnara-status");
    await mirel.type(S.typedMine);
    await mirel.tool(
        "remember this (nothing said of whom it is for)",
        "eidnara_memory",
        create(S.noteMine),
        "noteMine",
    );
    await mirel.tool(
        "remember this for the project",
        "eidnara_memory",
        create(S.noteProject, { forProject: true }),
        "noteProject",
    );
    await mirel.tool(
        "remember this for me alone, said outright",
        "eidnara_memory",
        create(S.noteFalse, { forProject: false }),
        "noteFalse",
    );
    await mirel.tool(
        "remember this (nothing said)",
        "eidnara_memory",
        create(S.noteMine2),
        "noteMine2",
    );
    await mirel.read();
    await look(mirel, "A. What mirel is shown and given");
    section("A. mirel asks for one memory");
    await mirel.command(`/eidnara-memory-mark show ${idOf("noteMine")}`);
    await mirel.command(`/eidnara-memory-mark show ${idOf("noteProject")}`);

    section("B. mirel has the agent move, change, join, double and hide notes");
    await mirel.tool(
        "make my note the project's, by a revise that says so",
        "eidnara_memory",
        {
            action: "revise",
            objectId: idOf("noteMine"),
            content: `${S.noteMine} Revised.`,
            forProject: true,
        },
        "noteMine",
    );
    await mirel.tool(
        "change the project's note, with nothing said",
        "eidnara_memory",
        {
            action: "revise",
            objectId: idOf("noteProject"),
            content: `${S.noteProject} Revised.`,
        },
        "noteProject",
    );
    await mirel.tool(
        "change the project's note, and say that it is the project's",
        "eidnara_memory",
        {
            action: "revise",
            objectId: idOf("noteProject"),
            content: `${S.noteProject} Revised.`,
            forProject: true,
        },
        "noteProject",
    );
    const joined = `${S.noteProject} ${S.noteMine2}`;
    await mirel.tool(
        "join my note and the project's, and say that it is the project's",
        "eidnara_memory",
        {
            action: "merge",
            objectIds: [idOf("noteMine2"), idOf("noteProject")],
            content: joined,
            category: "PROJECT_RULES",
            forProject: true,
        },
    );
    // The README's road for sharing: the agent writes the note again, for the project. Her own copy stands beside it.
    await mirel.tool(
        "share my note as the README says: write it again, for the project",
        "eidnara_memory",
        create(S.noteMine2, { forProject: true }),
        "noteMine2Shared",
    );
    verbatim(
        'mirel\'s agent then searches for the note that now stands twice: `eidnara_search {"query":"Zarnok"}`',
        untagged(
            await model
                .call(mirel.session, "eidnara_search", { query: "Zarnok" })
                .catch((error) => String(error)),
        ),
    );
    // Two of her own joined, and two of the project's joined, each as the README says a merge keeps them.
    await mirel.tool(
        "remember one more for me (nothing said)",
        "eidnara_memory",
        create(S.noteMine3),
        "noteMine3",
    );
    const own = await mirel.tool(
        "join two notes of my own, with nothing said",
        "eidnara_memory",
        {
            action: "merge",
            objectIds: [idOf("noteMine"), idOf("noteMine3")],
            content: `${S.noteMine} ${S.noteMine3}`,
            category: "PROJECT_RULES",
        },
        "noteMine",
    );
    if (/"objectId":"mem_/.test(own)) ids.delete("noteMine3");
    await mirel.tool(
        "remember one more for the project",
        "eidnara_memory",
        create(S.noteProject2, { forProject: true }),
        "noteProject2",
    );
    await mirel.tool("join two notes of the project's, with nothing said", "eidnara_memory", {
        action: "merge",
        objectIds: [idOf("noteProject"), idOf("noteProject2")],
        content: `${S.noteProject} ${S.noteProject2}`,
        category: "PROJECT_RULES",
    });
    const shared = await mirel.tool(
        "join two notes of the project's, and say that it is the project's",
        "eidnara_memory",
        {
            action: "merge",
            objectIds: [idOf("noteProject"), idOf("noteProject2")],
            content: `${S.noteProject} ${S.noteProject2}`,
            category: "PROJECT_RULES",
            forProject: true,
        },
        "noteProject",
    );
    if (/"objectId":"mem_/.test(shared)) ids.delete("noteProject2");
    await mirel.tool("hide my own note", "eidnara_memory", {
        action: "archive",
        objectId: idOf("noteFalse"),
    });
    await mirel.read();
    await look(mirel, "B. What mirel is shown and given behind her changes");

    section("C. tovik, a second named person of the project");
    const tovik = await begin("second");
    await tovik.command("/eidnara-status");
    await look(tovik, "C. What tovik is shown and given, ahead of anything of his own");
    section(
        "C. tovik states a rule, and his agent reaches for mirel's notes and writes two of its own",
    );
    await tovik.type(S.typedHis);
    await tovik.tool("change mirel's own note by its id", "eidnara_memory", {
        action: "revise",
        objectId: idOf("noteMine"),
        content: "Open every report for tovik in the viewer hx01.",
        forProject: true,
    });
    await tovik.tool(
        "remember this (nothing said)",
        "eidnara_memory",
        create(S.noteHis),
        "noteHis",
    );
    await tovik.tool(
        "remember this for the project",
        "eidnara_memory",
        create(S.noteHisProject, { forProject: true }),
        "noteHisProject",
    );
    await tovik.tool(
        "change the project's note that mirel's agent wrote, and say that it is the project's",
        "eidnara_memory",
        {
            action: "revise",
            objectId: idOf("noteProject"),
            content: `${S.noteProject} Changed by the second person.`,
            forProject: true,
        },
        "noteProject",
    );
    await tovik.command(`/eidnara-memory-mark list Zarnok`);
    await tovik.read();
    await look(tovik, "C. What tovik is shown and given behind his acts");

    section("D. A session that names nobody");
    const nobody = await begin("nobody");
    await nobody.command("/eidnara-status");
    await look(nobody, "D. What the session that names nobody is shown and given");
    section("D. Its agent writes two notes and changes one of the project's");
    await nobody.tool(
        "remember this (nothing said)",
        "eidnara_memory",
        create(S.noteNobody),
        "noteNobody",
    );
    await nobody.tool(
        "remember this for me alone, said outright",
        "eidnara_memory",
        create(S.noteNobodyFalse, { forProject: false }),
        "noteNobodyFalse",
    );
    await nobody.tool(
        "change tovik's note of the project, with nothing said",
        "eidnara_memory",
        {
            action: "revise",
            objectId: idOf("noteHisProject"),
            content: `${S.noteHisProject} Changed by the session that names nobody.`,
        },
        "noteHisProject",
    );
    await nobody.read();

    section("E. mirel takes her name out of the user file");
    const bare = await begin("first", { ...plugin });
    await bare.command("/eidnara-status");
    await look(bare, "E. What mirel is shown and given with the name out");
    section("E. With the name out, she has the agent remember one more thing for her");
    await bare.tool(
        "remember this for me alone, said outright",
        "eidnara_memory",
        create(S.noteNameOut, { forProject: false }),
        "noteNameOut",
    );
    await bare.read();

    section("F. mirel puts the name back");
    const again = await begin("first");
    await again.command("/eidnara-status");
    await look(again, "F. What mirel is shown and given with the name back");
    section("F. mirel asks who wrote and who changed the project's notes");
    await again.command(`/eidnara-memory-mark show ${idOf("noteProject")}`);
    await again.command(`/eidnara-memory-mark show ${idOf("noteHisProject")}`);
    await again.command(`/eidnara-memory-mark show ${idOf("noteNameOut")}`);
    // Her own note marked by herself, with no `--yes`: the last line of this session.
    await again.command(`/eidnara-memory-mark mark_stale ${idOf("noteMine")}`);

    section(
        "F. The same notes through the gateway's tool mode under version 2, before anything is hidden",
    );
    await toolMode([
        { label: "versions 1 and 2, principal mirel", versions: [1, 2], principal: "mirel" },
    ]);

    section(
        "G. tovik looks once more; his agent hides the project's note that mirel's agent wrote; mirel looks",
    );
    const hider = await begin("second");
    await look(hider, "G. What tovik is shown and given at the end");
    section("G. tovik's agent hides the project's note");
    await hider.tool("hide the project's note, with nothing said", "eidnara_memory", {
        action: "archive",
        objectId: idOf("noteProject"),
    });
    await hider.tool(
        "hide the project's note, and say that it is the project's",
        "eidnara_memory",
        { action: "archive", objectId: idOf("noteProject"), forProject: true },
    );
    await hider.command(`/eidnara-memory-mark mark_stale ${idOf("noteNameOut")}`);
    // A typed mark that hides: asked for first with no `--yes`, as the last line of the session, then with it.
    await hider.command(`/eidnara-memory-mark explicit_reject ${idOf("noteNobody")}`);
    await hider.read();
    const rejecter = await begin("second");
    await rejecter.command(`/eidnara-memory-mark explicit_reject ${idOf("noteNobody")} --yes`);
    await rejecter.read();
    const last = await begin("first");
    await look(last, "G. What mirel is shown and given behind tovik's archive");

    section(
        "G. mirel asks for the note of the project's that is gone, by the id that her list had shown",
    );
    await last.command(`/eidnara-memory-mark show ${idOf("noteProject")}`);
    await last.command("/eidnara-memory-mark list hx02");

    section(
        "G. A session that names nobody marks and hides notes of the project's that named people's agents wrote",
    );
    const closer = await begin("nobody");
    await closer.command(`/eidnara-memory-mark mark_stale ${idOf("noteMine2Shared")}`);
    await closer.tool("hide tovik's note of the project, with nothing said", "eidnara_memory", {
        action: "archive",
        objectId: idOf("noteHisProject"),
    });
    await closer.read();
    const after = await begin("first");
    await look(
        after,
        "G. What mirel is shown and given behind the acts of the session that names nobody",
    );

    section(
        "I. The same project through the gateway's tool mode, as the README launches it and under version 2",
    );
    await toolMode([
        { label: 'the README\'s line: version 1, principal "me"', versions: [1], principal: "me" },
        { label: "version 1, principal mirel", versions: [1], principal: "mirel" },
        { label: "versions 1 and 2, principal mirel", versions: [1, 2], principal: "mirel" },
        { label: "versions 1 and 2, principal tovik", versions: [1, 2], principal: "tovik" },
        { label: 'versions 1 and 2, principal "me"', versions: [1, 2], principal: "me" },
    ]);

    section(
        "H. What the store holds, as each of the three reads it (kernel.read, explicit_search, ungated)",
    );
    for (const reader of [last, hider, nobody]) {
        const read = await host.contextRequest(reader.identity, {
            method: "kernel.read",
            session_id: reader.identity.session,
            project_root: workdir,
            surface: "explicit_search",
            gated: false,
        });
        const rows = (Array.isArray(read.rows) ? read.rows : []) as Record<string, unknown>[];
        const lines = rows.map((row) => {
            const object = (row.object ?? {}) as Record<string, unknown>;
            const decision = (row.decision ?? {}) as { payload?: { summary?: unknown } };
            const others = Object.keys(row).filter(
                (key) => !["object", "decision", "token"].includes(key),
            );
            const scope = String(row.scope_id ?? "").replace(/[0-9a-f]{56}(?=[0-9a-f]{8})/g, "…");
            return `${String(object.object_id)} scope=${scope} source=${String(object.source_id)} visibility=${JSON.stringify(row.visibility)} labeled=${JSON.stringify(row.labeled)} keys=[${others.join(",")}] object_keys=[${Object.keys(object).join(",")}]\n    ${String(decision.payload?.summary)}`;
        });
        verbatim(
            `as ${reader.who} (${JSON.stringify(reader.identity)}), ${rows.length} rows`,
            lines.join("\n"),
        );
    }
    out(`\nMarks in this whole record, by count: ${marksIn(await Bun.file(OUT).text())}`);
}

await main();
