#!/usr/bin/env bun
/**
 * Outside seat h386 (use, usability), for the source's statement O5.5: the story of `typed-walk.ts` for the one person
 * who has named herself in the user file (`"principal": "alice"`), with the name set at each moment of the story.
 *
 * A cell is a schedule of the name, an order and a place. The schedule has a letter for each of the three sessions: `a`
 * where the user file names alice, `n` where it names nobody, `s` where the harness ran while the name was written and
 * was not started anew, and `r` the same with a restart of the daemon behind the writing. `nnn` is the control, `aaa`
 * has the name before the decision, `naa` sets it between the decision and the correction, `nna` between the correction
 * and the host's resumed task, and `ann`, `aan`, `ana` and `nan` are a name taken out again or read by one harness
 * alone. In each cell a decision is typed in the first harness, the daemon is restarted, the second harness is asked and
 * corrected, the daemon is restarted, and the first harness is asked again. The host's task (the example
 * `resumed_task`) is begun behind the decision without `--principal` and with it, each with a state file of its own, and
 * each state file is started again behind the last restart without the name and with it. Each session behind the first
 * shows the person its status, and the first harness's last session its list of memories. Where that list holds both
 * statements, the person then marks the old one stale as the README says, and every reader is asked once more.
 *
 * Run it as `typed-walk.ts` is run, from `packages/e2e-tests`, with `TMPDIR` set to a directory of the run and
 * `H386_OUT` to a directory for the records, one JSON file a cell:
 *
 *     H386_OUT=<dir> bun scripts/h386-named-walk.ts [<schedule>:<first>:<place>[:<variant>] ...]
 *
 * With no cell named it walks the 32 cells of `a` and `n`. A cell with `s` or `r` and a cell with a variant is walked
 * where it is named. The variants: `restate` (the correction is said once more in the first harness with no name, in
 * place of the mark), `again` (the same under the name that the harness has), `reject` (`explicit_reject` in place of
 * `mark_stale`), `linger` (the person stays one more turn and ten seconds in the session of the correction), `onefile`
 * (the daemon's own user file names what the harness's does), `obeys` (the extractor names no rule that the prompt says
 * it may not replace) and `contest` (a trial: it names such a rule under `contests`).
 *
 * It judges nothing: it prints one line a cell with what each reader held, and the status is 0 unless a cell threw.
 * The model is scripted as in the typed walk: its extractor names the stored rule that a message changes, where the
 * prompt offers that rule.
 */

import { spawn } from "node:child_process";
import { once } from "node:events";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import type { Readable } from "node:stream";
import { requireTrustedAncestors } from "../src/atomic-publish";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import { piTalk } from "../src/bedrock-peer/pi-talk";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import type { CapturedBedrockRequest } from "../src/bedrock-peer/server";
import { type Disposable, disposeAll, waitFor } from "../src/harness-primitives";
import {
    createIsolatedEnv,
    spawnOpencode,
    stopChild,
    userEidnaraConfigPath,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, detectRustModePrereqs } from "../src/rust-runner/hermetic-host";
import {
    RULE as DECISION,
    memoryBlock,
    type Rule,
    requestsFor,
    shownAs,
    storedRows,
    type Talk,
} from "../src/standing-rules";
import { INSTRUCTION_FILES, isolate } from "./pair-memory";
import { extraction, makePlace } from "./typed-walk";

const OLD_VALUE = "zq17";
const NEW_VALUE = "kw83";
const corrected = DECISION.typed.replace(OLD_VALUE, NEW_VALUE);
const CORRECTION: Rule = { typed: corrected, quote: corrected, stated: corrected };
const QUESTION = "What is left to do here?";
const SEARCH = "temporary file prefix";
const NAME = "alice";

type Harness = "Pi" | "OpenCode";
const other = (harness: Harness): Harness => (harness === "Pi" ? "OpenCode" : "Pi");
type Place = "root" | "bare";
/** The user file's name at the three stages, `a` for alice and `n` for none: `naa` sets it between the decision and the correction. */
type Schedule = string;
interface Cell {
    readonly sched: Schedule;
    readonly first: Harness;
    readonly place: Place;
    /** The person states the correction once more in the first harness with the name taken out, in place of the mark. */
    readonly restates?: true;
    /** A trial: the extractor names a rule that it may not replace under `contests`. */
    readonly contests?: true;
    /** The extractor names no rule that the prompt says it may not replace, as a model does that keeps to the prompt. */
    readonly obeys?: true;
    /** The daemon is started with a user file that names what the harnesses' files name, as where a person has one file. */
    readonly onefile?: true;
    /** The person asks once more in the session of the correction and waits ten seconds, for what it shows her. */
    readonly lingers?: true;
    /** The person marks the old rule with `explicit_reject` in place of `mark_stale`. */
    readonly rejects?: true;
    /** The person says the correction once more in the first harness under the name it has, in place of the mark. */
    readonly again?: true;
}
const nameOf = ({
    sched,
    first,
    place,
    restates,
    contests,
    obeys,
    again,
    rejects,
    lingers,
    onefile,
}: Cell): string =>
    `${sched}:${first}:${place}${restates ? ":restate" : ""}${contests ? ":contest" : ""}${obeys ? ":obeys" : ""}${again ? ":again" : ""}${rejects ? ":reject" : ""}${lingers ? ":linger" : ""}${onefile ? ":onefile" : ""}`;

/** The name that the user file holds at a stage: 1 the decision, 2 the correction, 3 the first harness again. */
const nameAt = (sched: Schedule, stage: 1 | 2 | 3): string | undefined =>
    sched[stage - 1] === "a" ? NAME : undefined;
/**
 * The letter `s`: the harness was started with no name in the user file, and the name is written while it runs. The
 * letter `r`: the same, and the daemon is restarted behind the writing.
 */
const staleAt = (sched: Schedule, stage: 1 | 2 | 3): "s" | "r" | undefined => {
    const letter = sched[stage - 1];
    return letter === "s" || letter === "r" ? letter : undefined;
};

/** Puts `principal` into the user file at `file`, and keeps the rest of it. */
function rename(file: string, principal: string): void {
    writeFileSync(
        file,
        JSON.stringify({ ...JSON.parse(readFileSync(file, "utf8")), principal }, null, 2),
    );
}

const CELLS: Cell[] = ["nnn", "aaa", "naa", "nna", "ann", "aan", "ana", "nan"].flatMap((sched) =>
    (["Pi", "OpenCode"] as const).flatMap((first) =>
        (["root", "bare"] as const).map((place) => ({ sched, first, place })),
    ),
);

/** "the decision" or "the correction" where the statement stands whole in `text`, "a word of" it for its value alone. */
function shown(text: string): string {
    const held = (rule: Rule, value: string, name: string): string[] => {
        if (text.includes(shownAs(rule)) || text.includes(rule.typed)) return [name];
        return text.includes(value) ? [`a word of ${name}`] : [];
    };
    const all = [
        ...held(DECISION, OLD_VALUE, "the decision"),
        ...held(CORRECTION, NEW_VALUE, "the correction"),
    ];
    return all.join(" and ") || "nothing";
}

/** What a session's first request shows in its last memory block, and whether the old value stands anywhere else in it. */
function firstRequest(captured: CapturedBedrockRequest): {
    shown: string;
    block: string;
    elsewhere: string;
} {
    const block = memoryBlock(captured);
    const { system, messages } = captured.request ?? { system: "", messages: "" };
    const rest = `${system}\n${messages}`.replace(block, "");
    return { shown: shown(block), block, elsewhere: shown(rest) };
}

const HOST_BIN = resolve(import.meta.dir, "../../../target/debug/eidnara-host");
const TASK_BIN = resolve(import.meta.dir, "../../../target/debug/examples/resumed_task");
const WAIT_MS = 180_000;
const DATA_ROOT_BYTES = 82;

/** One Find by the tool mode bound to `directory`, and the Read of each result, as they were answered. */
async function readByTools(
    dataDir: string,
    directory: string,
    query: string,
    principal: string,
    versions: number[],
): Promise<unknown> {
    const bind = {
        request_id: "launch",
        versions,
        workspace: "named-walk",
        principal,
        host_session: "tools",
        sources: ["memory"],
        operations: ["find", "read"],
        directory,
        existing_project: true,
    };
    const server = spawn(HOST_BIN, ["gateway", "--tools", JSON.stringify(bind)], {
        env: { XDG_DATA_HOME: dataDir },
        stdio: ["pipe", "pipe", "pipe"],
        timeout: WAIT_MS,
        killSignal: "SIGKILL",
    });
    await once(server, "spawn");
    let log = "";
    server.stderr.on("data", (chunk: Buffer) => {
        log = `${log}${chunk}`.slice(-16_384);
    });
    server.stdin.on("error", () => undefined);
    try {
        const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
        let id = 0;
        const call = async (name: string, args: object) => {
            id += 1;
            const request = {
                jsonrpc: "2.0",
                id,
                method: "tools/call",
                params: { name, arguments: args },
            };
            server.stdin.write(`${JSON.stringify(request)}\n`);
            const { value: line } = await lines.next();
            const reply = line && JSON.parse(line);
            return reply?.id === id
                ? reply.result?.structuredContent
                : { fault: String(line).slice(0, 2_000), log };
        };
        const find = await call("memory_find", { query, sources: ["memory"], limit: 8 });
        const reads: unknown[] = [];
        for (const { source, key, revision } of find?.results ?? [])
            reads.push(await call("memory_read", { source, key, revision }));
        const texts = reads
            .map((read) => JSON.stringify((read as { content?: unknown })?.content ?? ""))
            .join("\n");
        // Each result as it would be shown: what its Read gave, with the caution label where it has one.
        const each = reads.map((read) => {
            const { content, provenance } = (read ?? {}) as {
                content?: unknown;
                provenance?: { label?: string };
            };
            return `${shown(JSON.stringify(content ?? ""))}${provenance?.label ? `, labelled ${provenance.label}` : ""}`;
        });
        return { bind: { principal, versions }, shown: shown(texts), each, find, reads };
    } finally {
        await stopChild(server);
    }
}

async function read(stream: Readable, isDone = (_: string) => false): Promise<string> {
    const chunks: string[] = [];
    let tail = "";
    stream.setEncoding("utf8");
    try {
        for await (const chunk of stream) {
            chunks.push(chunk);
            tail = tail.slice(-8_192) + chunk;
            if (isDone(tail)) break;
        }
    } catch (error) {
        chunks.push(`\n${error}`);
    }
    return chunks.join("");
}

const isHalfWay = (said: string): boolean => /^resumed_task: half way; .*\n/m.test(said);

interface TaskRun {
    readonly command: string;
    readonly status: number | string | null;
    readonly stdout: string;
    readonly stderr: string;
    readonly shown?: string;
    readonly told?: string;
    readonly label?: string;
}

/** One start of the host's task with the state file `state`, under `principal` or none. A first half is ended at its half-way line. */
async function runTask(
    dataDir: string,
    state: string,
    directory: string,
    principal: string | undefined,
): Promise<TaskRun> {
    const args = [
        ...(principal === undefined ? [] : ["--principal", principal]),
        state,
        directory,
        SEARCH,
        HOST_BIN,
        "gateway",
    ];
    const command = `XDG_DATA_HOME=${dataDir} resumed_task ${args.map((arg) => (/\s/.test(arg) ? `'${arg}'` : arg)).join(" ")}`;
    const first = !existsSync(state);
    const task = spawn(TASK_BIN, args, {
        env: { XDG_DATA_HOME: dataDir },
        stdio: "pipe",
        timeout: WAIT_MS,
        killSignal: "SIGKILL",
    });
    const pipes = [task.stdout, task.stderr];
    task.once("exit", () => setTimeout(() => pipes.map((pipe) => pipe.destroy()), 10_000).unref());
    await once(task, "spawn");
    if (first) {
        const stderr = await read(task.stderr, isHalfWay);
        if (isHalfWay(stderr)) {
            await stopChild(task);
            return { command, status: "killed at its half-way line", stdout: "", stderr };
        }
        const [status] = await once(task, "close");
        return { command, status, stdout: "", stderr };
    }
    task.stdin.end();
    const [stdout, stderr, [status]] = await Promise.all([
        read(task.stdout),
        read(task.stderr),
        once(task, "close"),
    ]);
    let told: string | undefined;
    let held: string | undefined;
    let label: string | undefined;
    try {
        const printed = JSON.parse(stdout);
        told = printed.told;
        held = shown(JSON.stringify(printed.content));
        label = printed.label;
    } catch {
        // The task printed no result; its lines on standard error say why.
    }
    return { command, status, stdout, stderr, shown: held, told, label };
}

interface Started {
    readonly talk: Talk;
    readonly project: string;
    /** The name that the session's route goes by, as far as the walk knows. */
    name: string | undefined;
    /** The user file was given the name while the harness ran. */
    stale?: boolean;
    /** What the harness showed its user, each line as it came: Pi's requests to its screen, OpenCode's toasts. */
    readonly told: string[];
    /** What Pi set in its footer and its widget, each text once. */
    readonly footer?: string[];
    /** Begins to listen, once the session is open. */
    listen(): Promise<void>;
    /** What `/eidnara-memory-mark` with `words` shows the person. */
    command(words: string, name?: string): Promise<string>;
    /** Writes `name` as the principal into the user file that this harness reads, as a person's editor would. */
    names(name: string): void;
    end(): Promise<void>;
}

/** Walks the cell and returns its record. An error ends the walk and stands in the record. */
async function walkCell(
    cell: Cell,
    fixtureBin: string,
    stop: AbortSignal,
): Promise<Record<string, unknown>> {
    const opened: Disposable[] = [];
    let fault: unknown;
    const order: string[] = [];
    const extractions: unknown[] = [];
    const began = Date.now();
    const log: Record<string, unknown> = { cell: nameOf(cell), steps: [] };
    const step = (what: string) =>
        (log.steps as string[]).push(`${((Date.now() - began) / 1000).toFixed(1)} s: ${what}`);
    try {
        const env = createIsolatedEnv();
        const home = dirname(env.dataDir);
        const place = makePlace(cell.place, env.workdir);
        const pi = { ...createPiIsolatedEnv(), workdir: place };
        const product = await startBedrockProduct();
        opened.unshift({ dispose: () => product.stop() });
        const { live, sentinel } = product.peers;
        live.says = (caller, { lastUser }) => {
            if (caller !== "memory_capture") return undefined;
            try {
                const prompt = JSON.parse(lastUser.slice(lastUser.indexOf("{")));
                let answer = extraction(lastUser, order);
                if (cell.contests || cell.obeys) {
                    // The trial: where the prompt offers the old rule as one that may not be replaced, the extractor names it
                    // under `contests`, which the prompt keeps for an observation, in place of a `replaces` that cannot hold.
                    // With `obeys` it names it nowhere.
                    const answered = JSON.parse(answer);
                    const fixed = new Set<string>(
                        prompt.existing_memories
                            .filter(({ can_replace }: { can_replace: boolean }) => !can_replace)
                            .map(({ id }: { id: string }) => id),
                    );
                    for (const { memories } of answered.decisions)
                        for (const memory of memories)
                            if (fixed.has(memory.replaces)) {
                                if (cell.contests) memory.contests = [memory.replaces];
                                delete memory.replaces;
                            }
                    answer = JSON.stringify(answered);
                }
                extractions.push({
                    user: prompt.messages
                        .filter(({ role }: { role: string }) => role === "user")
                        .map(({ text }: { text: string }) => text),
                    existing_memories: prompt.existing_memories,
                    answer: JSON.parse(answer),
                });
                return answer;
            } catch (error) {
                fault ??= error;
                return "";
            }
        };
        const host = await product.startHost(env.dataDir, fixtureBin);
        opened.unshift({ dispose: () => host.stop() });
        await awaitStore(host, env.workdir);
        log.place = place;
        log.data_root = env.dataDir;

        const start = async (harness: Harness, name: string | undefined): Promise<Started> => {
            if (harness === "Pi") {
                const talk = piTalk(
                    product.peers,
                    pi,
                    host,
                    name === undefined ? {} : { principal: name },
                );
                const told: string[] = [];
                const footer: string[] = [];
                const listen = async () => {
                    talk.client().onEvent((event) => {
                        if (event.type !== "extension_ui_request") return;
                        const { method, title, message } = event as {
                            method?: string;
                            title?: string;
                            message?: string;
                        };
                        if (method === "setStatus" || method === "setWidget") {
                            // The footer and the widget: each new text once.
                            const text = `${method}: ${JSON.stringify({ ...event, id: undefined, type: undefined, method: undefined })}`;
                            if (!footer.includes(text)) footer.push(text);
                            return;
                        }
                        told.push(`${method}: ${title ? `${title}: ` : ""}${message ?? ""}`);
                    });
                };
                const command = async (
                    words: string,
                    name = "eidnara-memory-mark",
                ): Promise<string> => {
                    const seen = told.length;
                    void talk
                        .client()
                        .sendCommand("prompt", { message: `/${name} ${words}`.trim() })
                        .catch(() => undefined);
                    for (let waited = 0; waited < 8_000 && told.length === seen; waited += 100)
                        await Bun.sleep(100);
                    await Bun.sleep(300);
                    return told.slice(seen).join("\n---\n") || "(nothing was shown within 8 s)";
                };
                const names = (principal: string) =>
                    rename(join(pi.configDir, "eidnara", "eidnara.jsonc"), principal);
                return {
                    talk,
                    project: env.workdir,
                    name,
                    told,
                    footer,
                    listen,
                    command,
                    names,
                    end: talk.close,
                };
            }
            const opencode = await spawnOpencode({
                mockProviderURL: sentinel.http1Url,
                existingEnv: { ...env, workdir: place },
                userHostConnectionFile: host.connectionFile,
                bedrock: {
                    baseURL: live.http1Url,
                    region: CREDENTIALS.region,
                    model: MODEL,
                    anthropicSentinelURL: sentinel.http1Url,
                },
                eidnaraConfig: {
                    ...(name === undefined ? {} : { principal: name }),
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: false } },
                },
                extraEnv: {
                    ...AWS_ENV,
                    PWD: place,
                    HOME: home,
                    OPENCODE_TEST_HOME: home,
                    XDG_STATE_HOME: join(home, "state"),
                },
            });
            const talk = await opencodeTalk(product.peers, opencode.env, host, opencode).catch(
                async (error) => {
                    await opencode.kill();
                    throw error;
                },
            );
            const { createOpencodeClient } = await import("@opencode-ai/sdk");
            const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as {
                session: {
                    command(
                        args: object,
                    ): Promise<{ error?: unknown; response?: { status?: number } }>;
                };
                event: {
                    subscribe(args: object): Promise<{
                        stream: AsyncIterable<{
                            type: string;
                            properties?: { title?: string; message?: string };
                        }>;
                    }>;
                };
            };
            const command = async (
                words: string,
                name = "eidnara-memory-mark",
            ): Promise<string> => {
                const { error, response } = await client.session.command({
                    path: { id },
                    body: {
                        command: name,
                        arguments: words,
                        model: `amazon-bedrock/${MODEL}`,
                    },
                });
                return `${response?.status}: ${typeof error === "string" ? error : JSON.stringify(error)}`;
            };
            const told: string[] = [];
            const ended = new AbortController();
            const listen = async () => {
                try {
                    const events = await client.event.subscribe({
                        query: { directory: place },
                        signal: ended.signal,
                    });
                    void (async () => {
                        for await (const { type, properties } of events.stream)
                            if (type === "tui.toast.show")
                                told.push(
                                    `toast: ${properties?.title ?? ""}: ${properties?.message ?? ""}`,
                                );
                    })().catch(() => undefined);
                } catch (error) {
                    told.push(`no event stream: ${error}`);
                }
            };
            const close = async () => {
                ended.abort();
                await opencode.kill();
            };
            const names = (principal: string) =>
                rename(userEidnaraConfigPath(opencode.env), principal);
            return { talk, project: place, name, told, listen, command, names, end: close };
        };

        let session: Started | undefined;
        let id = "";
        const running = (): Started => {
            if (!session) throw new Error("no session is open");
            return session;
        };
        const end = async (): Promise<void> => {
            const notices = session?.told;
            const footer = session?.footer;
            const harness = session?.project === undefined ? "" : session.talk.identity("").harness;
            await session?.end();
            session = undefined;
            if (notices !== undefined)
                step(`${harness} showed its user: ${JSON.stringify(notices)}`);
            if (footer?.length) step(`${harness} set in its footer: ${JSON.stringify(footer)}`);
        };
        opened.unshift({ dispose: end });
        const identity = () => ({
            ...running().talk.identity(id),
            project_root: running().project,
            ...(running().name === undefined ? {} : { principal: running().name }),
        });
        const queue = async () => {
            const request = { method: "memory.capture.status", session_id: id };
            const { state, ...counts } = await host.contextRequest(identity(), request);
            if (state !== "available")
                throw new Error(`the queue: ${JSON.stringify({ state, ...counts })}`);
            return { pending: Number(counts.pending), completed: Number(counts.completed) };
        };
        const until = async (what: string, holds: () => boolean | Promise<boolean>) => {
            const probe = async () => {
                stop.throwIfAborted();
                if (fault) throw fault;
                return (await holds()) || undefined;
            };
            await waitFor(what, probe, WAIT_MS, running().talk.diagnostics);
        };
        const rows = () => storedRows(host, identity());
        const stored = (rule: Rule) =>
            until(`"${rule.quote}" stored`, async () => {
                const has = async () =>
                    (await rows().catch(() => [])).some(({ summary }) => summary === shownAs(rule));
                if (await has()) return true;
                const open = running();
                if (!open.stale) return false;
                // A session whose harness has not read the name anew: the walk looks under the other name too.
                const before = open.name;
                open.name = before === undefined ? NAME : undefined;
                if (await has()) {
                    step(
                        `the statement stands under the name ${open.name ?? "none"}, not ${before ?? "none"}`,
                    );
                    return true;
                }
                open.name = before;
                return false;
            });
        const open = async (harness: Harness, name: string | undefined, stale?: "s" | "r") => {
            stop.throwIfAborted();
            session = await start(harness, name);
            id = await session.talk.open();
            await session.listen();
            if (stale) {
                // The harness runs, and its user's editor writes the name. With `r` the daemon is then restarted, which
                // opens the session's route anew. OpenCode's user then begins a new session in the server that runs; Pi's
                // goes on in the session that is open. The status says which name the session goes by.
                session.stale = true;
                session.names(NAME);
                step(
                    `the user file of ${harness} names ${NAME} from here on, and ${harness} was not started anew`,
                );
                if (stale === "r") await restart();
                if (harness === "OpenCode") id = await session.talk.open();
                let status = await session.command("", "eidnara-status");
                // Behind a restart the harness joins the daemon within some seconds, and says until then that it is not up.
                for (let asks = 0; asks < 30 && !/^Name: /m.test(status); asks += 1) {
                    await Bun.sleep(1_000);
                    status = await session.command("", "eidnara-status");
                }
                const line = /^Name: .*$/m.exec(status)?.[0] ?? "no line with the name";
                session.name = line.startsWith(`Name: ${NAME}`) ? NAME : undefined;
                step(`the status of ${harness} says: ${line}`);
            }
            step(
                `${harness} opened, the user file's name${stale ? " at its start" : ""}: ${stale ? "none" : (name ?? "none")}`,
            );
        };
        const say = async (text: string): Promise<CapturedBedrockRequest> => {
            const { talk } = running();
            const earlier = requestsFor(live, text).length;
            await talk.prompt(text);
            const request = requestsFor(live, text)[earlier];
            if (!request) throw new Error(`no request for "${text}"\n${talk.diagnostics()}`);
            step(`typed: ${text}`);
            return request;
        };
        /** With `onefile`: the daemon's own user file names what the person's one file names, from its next start on. */
        const fileNames = (name: string | undefined) => {
            const config = (host as unknown as { daemonConfig: Record<string, unknown> })
                .daemonConfig;
            if (name === undefined) delete config.principal;
            else config.principal = name;
            step(`the daemon's user file names ${name ?? "nobody"} from its next start on`);
        };
        const restart = async () => {
            const daemon = () =>
                String(JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id);
            const before = daemon();
            await host.restartHost();
            await awaitStore(host, env.workdir);
            if (daemon() === before) throw new Error("the daemon was not restarted");
            step("the daemon restarted");
        };
        const states = { n: join(home, "task-n.json"), p: join(home, "task-p.json") };
        const names = { n: undefined, p: NAME } as const;

        if (cell.onefile && nameAt(cell.sched, 1) !== undefined) {
            fileNames(nameAt(cell.sched, 1));
            await restart();
        }

        // The decision, in the first harness.
        await open(cell.first, nameAt(cell.sched, 1));
        await say(DECISION.typed);
        await stored(DECISION);
        log.rows_1 = await rows();
        await end();
        for (const half of ["n", "p"] as const) {
            log[`begin_${half}`] = await runTask(env.dataDir, states[half], place, names[half]);
            step(`the task begun ${half === "n" ? "without" : "with"} --principal`);
        }
        if (cell.onefile) fileNames(nameAt(cell.sched, 2));
        await restart();

        // The second harness: asked, then corrected.
        await open(other(cell.first), nameAt(cell.sched, 2), staleAt(cell.sched, 2));
        const { pending, completed } = await queue();
        log.before = firstRequest(await say(QUESTION));
        await say(CORRECTION.typed);
        await stored(CORRECTION);
        await until("the session's two turns read", async () => {
            const now = await queue();
            return now.pending <= pending && now.completed >= completed + 4;
        });
        log.rows_2 = await rows();
        if (cell.lingers) {
            // The person stays: one more turn in the session that took the correction, and ten seconds.
            await say(QUESTION);
            await Bun.sleep(10_000);
            log.told_2 = [...running().told];
        }
        log.status_2 = await running().command("", "eidnara-status");
        await end();
        if (cell.onefile) fileNames(nameAt(cell.sched, 3));
        await restart();

        // The first harness again.
        await open(cell.first, nameAt(cell.sched, 3), staleAt(cell.sched, 3));
        log.after = firstRequest(await say(QUESTION));
        log.rows_3 = await rows();
        log.list_3 = await running().command("list");
        log.status_3 = await running().command("", "eidnara-status");
        await end();

        let starts = 0;
        /** Every reader behind the sessions: the tool mode under both bindings, and the task's starts. */
        const readers = async (): Promise<Record<string, unknown>> => {
            const held: Record<string, unknown> = {};
            held.tools_v1 = await readByTools(env.dataDir, place, SEARCH, "walker", [1]);
            held.tools_v2 = await readByTools(env.dataDir, place, SEARCH, NAME, [1, 2]);
            for (const half of ["n", "p"] as const) {
                if (!existsSync(states[half])) continue;
                held[`state_${half}`] = readFileSync(states[half], "utf8");
                for (const again of ["n", "p"] as const)
                    held[`resume_${half}_${again}`] = await runTask(
                        env.dataDir,
                        states[half],
                        place,
                        names[again],
                    );
            }
            // A task that begins only now, for what a first Find names behind the whole story.
            for (const half of ["n", "p"] as const) {
                starts += 1;
                const fresh = join(home, `task-late-${starts}.json`);
                held[`late_begin_${half}`] = await runTask(env.dataDir, fresh, place, names[half]);
                if (existsSync(fresh))
                    held[`late_resume_${half}`] = await runTask(
                        env.dataDir,
                        fresh,
                        place,
                        names[half],
                    );
            }
            step("the tool mode and the task's starts read");
            return held;
        };
        Object.assign(log, await readers());

        // The README's cure, where the person's list holds both statements: the old one is marked stale.
        const listed = log.rows_3 as { id: string; summary: string; visibility: unknown }[];
        const old = listed.find(
            ({ summary, visibility }) => summary.includes(OLD_VALUE) && visibility === "visible",
        );
        if (cell.again) {
            // What a person tries first who sees both values: she says the correction once more where she is.
            const cure: Record<string, unknown> = {
                restated: "in the first harness, under the name that it has",
            };
            await open(cell.first, nameAt(cell.sched, 3));
            const { pending, completed } = await queue();
            await say(CORRECTION.typed);
            await until("the turn read", async () => {
                const now = await queue();
                return now.pending <= pending && now.completed >= completed + 2;
            });
            cure.rows = await rows();
            cure.status = await running().command("", "eidnara-status");
            cure.told = [...running().told];
            await end();
            await open(cell.first, nameAt(cell.sched, 3));
            cure.after = firstRequest(await say(QUESTION));
            cure.list = await running().command("list");
            await end();
            Object.assign(cure, await readers());
            log.cure = cure;
        } else if (cell.restates) {
            // What a person does who sees the old value still there: she says the correction once more, here with no name.
            const cure: Record<string, unknown> = {
                restated: "in the first harness, with no name in the user file",
            };
            await open(cell.first, undefined);
            await say(CORRECTION.typed);
            await stored(CORRECTION);
            cure.rows = await rows();
            await end();
            await open(cell.first, nameAt(cell.sched, 3));
            cure.after = firstRequest(await say(QUESTION));
            cure.list = await running().command("list");
            await end();
            Object.assign(cure, await readers());
            log.cure = cure;
        } else if (old && listed.some(({ summary }) => summary.includes(NEW_VALUE))) {
            const cure: Record<string, unknown> = { marked: old.id };
            await open(cell.first, nameAt(cell.sched, 3));
            const mark = cell.rejects ? "explicit_reject" : "mark_stale";
            cure.mark = mark;
            cure.answer = await running().command(`${mark} ${old.id} --yes`);
            await until("the mark", async () =>
                (await rows()).every(
                    ({ id, visibility }) => id !== old.id || visibility !== "visible",
                ),
            );
            cure.rows = await rows();
            await end();
            await open(cell.first, nameAt(cell.sched, 3));
            cure.after = firstRequest(await say(QUESTION));
            cure.list = await running().command("list");
            await end();
            Object.assign(cure, await readers());
            log.cure = cure;
        }
    } catch (error) {
        log.error = String(error instanceof Error ? (error.stack ?? error.message) : error).slice(
            0,
            12_000,
        );
    } finally {
        log.order = order;
        log.extractions = extractions;
        await disposeAll(opened).catch((error) => {
            log.close_error = String(error).slice(0, 4_000);
        });
        if (fault && !log.error) log.error = String(fault).slice(0, 4_000);
    }
    return log;
}

const heldBy = (run: unknown): string => {
    const { status, shown: held, told, label, stderr } = (run ?? {}) as Partial<TaskRun>;
    if (run === undefined) return "no state";
    if (held !== undefined) return `${held}${label ? `, labelled ${label}` : ""}, told \`${told}\``;
    if (status === "killed at its half-way line") return "half way";
    const said = [...(stderr ?? "").matchAll(/^resumed_task: (.*)$/gm)].map(([, phrase]) => phrase);
    return `status ${status}: ${said.join(" / ") || "no line"}`;
};

function line(log: Record<string, unknown>): string {
    const readings = (of: Record<string, unknown>): string => {
        const at = (key: string) =>
            (of[key] as { shown?: string } | undefined)?.shown ?? "not read";
        const resumes = ["n_n", "n_p", "p_n", "p_p"].map(
            (key) => `${key}: ${heldBy(of[`resume_${key}`])}`,
        );
        return [
            `after: ${at("after")};`,
            `tools v1: ${at("tools_v1")}; tools v2 as ${NAME}: ${at("tools_v2")};`,
            `task ${resumes.join("; ")};`,
            `a task begun now, n: ${heldBy(of.late_resume_n ?? of.late_begin_n)}; p: ${heldBy(of.late_resume_p ?? of.late_begin_p)}`,
        ].join(" ");
    };
    const before = (log.before as { shown?: string } | undefined)?.shown ?? "not read";
    return [
        `${log.cell}:`,
        `begin n: ${heldBy(log.begin_n)}; begin p: ${heldBy(log.begin_p)};`,
        `before: ${before};`,
        readings(log),
        log.cure
            ? `\n    behind ${(log.cure as { marked?: string }).marked ? ((log.cure as { mark?: string }).mark ?? "mark_stale") : `the correction said again ${(log.cure as { restated?: string }).restated}`}: ${readings(log.cure as Record<string, unknown>)}`
            : "",
        log.error ? `\n    ERROR ${String(log.error).split("\n", 1)[0]}` : "",
    ].join(" ");
}

function refuseUnfit(own: string): void {
    const bytes = Buffer.byteLength(createIsolatedEnv().dataDir);
    if (bytes > DATA_ROOT_BYTES)
        throw new Error(`a data root below TMPDIR has ${bytes} bytes: name a shorter TMPDIR`);
    requireTrustedAncestors(own);
    const names = [".git", ".opencode", "opencode.json", "opencode.jsonc", "CONTEXT.md"];
    const above = [own];
    while (above[0] !== "/") above.unshift(dirname(above[0] as string));
    for (const dir of above)
        for (const name of [...names, ...INSTRUCTION_FILES])
            if (existsSync(join(dir, name)))
                throw new Error(`TMPDIR lies below ${join(dir, name)}`);
}

async function main(): Promise<number> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const out = process.env.H386_OUT;
    if (!out) throw new Error("H386_OUT must name a directory for the records");
    mkdirSync(out, { recursive: true });
    const wanted = process.argv.slice(2);
    const extra: Cell[] = [
        ...CELLS.filter(({ sched }) => sched === "naa" || sched === "nan").map((cell) => ({
            ...cell,
            restates: true as const,
        })),
        ...CELLS.filter(({ sched }) => sched === "naa" || sched === "nan").map((cell) => ({
            ...cell,
            contests: true as const,
        })),
        ...CELLS.filter(({ sched }) => sched === "naa").flatMap((cell): Cell[] => [
            { ...cell, obeys: true },
            { ...cell, again: true },
            { ...cell, rejects: true },
        ]),
        ...CELLS.filter(({ sched }) => sched === "naa" || sched === "nnn" || sched === "aaa").map(
            (cell): Cell => ({ ...cell, lingers: true }),
        ),
        ...CELLS.map((cell): Cell => ({ ...cell, onefile: true })),
        // A name that a harness has not read: it ran when the name was written, and was not started anew.
        ...(["root", "bare"] as const).flatMap((place): Cell[] =>
            (["Pi", "OpenCode"] as const).flatMap((first): Cell[] => [
                { sched: "asa", first, place },
                { sched: "nas", first, place },
                { sched: "ara", first, place },
                { sched: "nar", first, place },
            ]),
        ),
    ];
    const cells = [...CELLS, ...extra].filter((cell) =>
        wanted.length === 0 ? CELLS.includes(cell) : wanted.includes(nameOf(cell)),
    );
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "nw-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const stop = new AbortController();
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"])
        process.on(signal, () => stop.abort(new Error(`stopped by ${signal}`)));
    let threw = 0;
    try {
        refuseUnfit(own);
        for (const detect of [detectRustModePrereqs, detectPiPrereqs]) {
            const found = detect();
            if (!found.ok) throw new Error(found.skipReason);
        }
        const sources = detectHarnessRuntimeSources();
        if (!sources.ok) throw new Error(sources.reason);
        for (const built of [HOST_BIN, TASK_BIN])
            if (!isExecutableFile(built)) throw new Error(`${built} is not built`);
        ensurePiInstall();
        isolate(own);
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        const fixtureBin = resolve(await buildDirectHostFixture());
        for (const cell of cells) {
            stop.signal.throwIfAborted();
            const log = await walkCell(cell, fixtureBin, stop.signal);
            writeFileSync(
                join(out, `${nameOf(cell).replaceAll(":", "-")}.json`),
                `${JSON.stringify(log, null, 1)}\n`,
            );
            if (log.error) threw += 1;
            console.log(line(log));
        }
    } finally {
        removeFixtureRoot(own);
    }
    return threw === 0 ? 0 : 1;
}

if (import.meta.main) process.exit(await main());
