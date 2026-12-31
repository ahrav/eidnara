/**
 * Outside seat h390: what the rig's test files share: the gateway and the tool server as child processes, the three
 * roads asked the repository's 24 questions, and the report's shapes. `retrieval-roads.test.ts` says what is run.
 */
import { expect } from "bun:test";
import { type ChildProcessWithoutNullStreams, spawn } from "node:child_process";
import { attachStrictJsonlReader } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { waitForChildExit } from "../../../packages/e2e-tests/src/process-exit";
import { PAYLOAD_DIR_ENV } from "../../../packages/e2e-tests/src/rust-runner/payload-host";
import { QUESTIONS } from "./paraphrase-set";

export const PAYLOAD_DIR = process.env[PAYLOAD_DIR_ENV];
export const OUT = process.env.H390_OUT;
export const SUITE_TIMEOUT_MS = 1_500_000;
export const ADMISSION_TIMEOUT_MS = 300_000;
export const CATCH_UP_TIMEOUT_MS = 300_000;
export const ANSWER_TIMEOUT_MS = 30_000;
export const NOT_SET_UP = "ranked search is not set up on this installation";
export const FALLBACK = "results come from the legacy snapshot scan";

/** The four capabilities of O5.2, each switched off in the user's file: what is left is tool access. */
export const FOUR_OFF = {
    memory: { auto_capture: false, auto_inject: { enabled: false } },
    compaction: { enabled: false, edits: false },
};

export type Json = Record<string, unknown>;

/** The memory ids a rendered `eidnara_search` result lists, in rank order. */
export function rankedIds(result: string): string[] {
    return [...result.matchAll(/^\[\d+\] \[memory\] .* id=(mem_[0-9a-f]{32}) /gm)].map(
        (match) => match[1] as string,
    );
}

export function headerFor(result: string, objectId: string): string | undefined {
    return result.split("\n").find((line) => line.includes(` id=${objectId} `));
}

export function rankOf(ids: readonly string[], target: string): number | null {
    const at = ids.indexOf(target);
    return at < 0 ? null : at + 1;
}

/** Lines of a child's standard output, one answer for each line written, with its standard error kept for a failure. */
export class Lines {
    private readonly lines: string[] = [];
    private ended = false;
    private wake: (() => void) | undefined;
    stderr = "";

    constructor(readonly child: ChildProcessWithoutNullStreams) {
        attachStrictJsonlReader(child.stdout, (line) => {
            this.lines.push(line);
            this.wake?.();
        });
        child.stdout.on("end", () => this.end());
        child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString()).slice(-16_384);
        });
        child.on("error", (error) => {
            this.stderr = `${this.stderr}spawn failed: ${error.message}`;
            this.end();
        });
        child.stdin.on("error", () => undefined);
    }

    async next(timeoutMs = ANSWER_TIMEOUT_MS): Promise<string | null> {
        const deadline = Date.now() + timeoutMs;
        while (this.lines.length === 0 && !this.ended) {
            const left = deadline - Date.now();
            if (left <= 0) throw new Error(`no answer line; standard error: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wake = () => {
                    clearTimeout(timer);
                    resolve();
                };
            });
            this.wake = undefined;
        }
        return this.lines.shift() ?? null;
    }

    write(line: string): void {
        this.child.stdin.write(`${line}\n`);
    }

    async dispose(): Promise<void> {
        if (this.child.pid === undefined) return;
        this.child.stdin.end();
        if (await waitForChildExit(this.child, ANSWER_TIMEOUT_MS)) return;
        this.child.kill("SIGKILL");
        await waitForChildExit(this.child, ANSWER_TIMEOUT_MS);
    }

    private end(): void {
        this.ended = true;
        this.wake?.();
    }
}

/** One gateway process: a request line in, its answer line out, with the answer's bytes and the wall time between. */
export class Gateway {
    private readonly io: Lines;

    constructor(child: ChildProcessWithoutNullStreams) {
        this.io = new Lines(child);
    }

    async exchange(
        operation: string,
        body: Json,
    ): Promise<{ answer: Json; bytes: number; ms: number }> {
        const started = performance.now();
        this.io.write(JSON.stringify({ [operation]: body }));
        const line = await this.io.next();
        const ms = performance.now() - started;
        if (line === null) throw new Error(`the gateway ended; standard error: ${this.io.stderr}`);
        const answer = JSON.parse(line) as Json;
        expect(answer.request_id).toBe(body.request_id);
        return { answer, bytes: Buffer.byteLength(line), ms };
    }

    /** Bind, sent again on the contract's two retryable refusals alone. */
    async bind(request: Json): Promise<string> {
        let refusal: unknown;
        for (let attempt = 1; attempt <= 50; attempt++) {
            const { answer } = await this.exchange("bind", {
                ...request,
                request_id: `b-${attempt}`,
            });
            if (answer.refusal === undefined && typeof answer.handle === "string")
                return answer.handle;
            refusal = answer.refusal;
            if (refusal !== "daemon_unreachable" && refusal !== "daemon_busy") {
                throw new Error(`Bind was refused: ${JSON.stringify(answer)}`);
            }
            await Bun.sleep(10);
        }
        throw new Error(`Bind stayed ${refusal}; standard error: ${this.io.stderr}`);
    }

    /** What the gateway wrote on its standard error so far, its last 16,384 characters. */
    get standardError(): string {
        return this.io.stderr;
    }

    dispose(): Promise<void> {
        return this.io.dispose();
    }
}

/** `eidnara-host gateway --tools`: the Model Context Protocol on standard input and output. */
export class ToolServer {
    private readonly io: Lines;
    private id = 0;

    constructor(child: ChildProcessWithoutNullStreams) {
        this.io = new Lines(child);
    }

    async request(method: string, params: Json): Promise<{ result: Json; bytes: number }> {
        const id = ++this.id;
        this.io.write(JSON.stringify({ jsonrpc: "2.0", id, method, params }));
        const line = await this.io.next();
        if (line === null) throw new Error(`the server ended; standard error: ${this.io.stderr}`);
        const message = JSON.parse(line) as { id?: number; result?: Json; error?: unknown };
        expect(message.id).toBe(id);
        if (message.result === undefined) throw new Error(`${method} failed: ${line}`);
        return { result: message.result, bytes: Buffer.byteLength(line) };
    }

    async open(): Promise<string[]> {
        await this.request("initialize", {
            protocolVersion: "2025-11-25",
            capabilities: {},
            clientInfo: { name: "h390-rig", version: "0" },
        });
        this.io.write(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }));
        const listed = await this.request("tools/list", {});
        return (listed.result.tools as { name: string }[]).map((tool) => tool.name);
    }

    dispose(): Promise<void> {
        return this.io.dispose();
    }
}

export interface PluginRoad {
    /** The rank of each question's memory in the answer, or null where the answer does not hold it. */
    ranks: (number | null)[];
    /** The bytes of each tool result as the model is handed it. */
    bytes: number[];
    /** How many answers said that ranked search is not set up, and how many named the snapshot scan as a fallback. */
    not_set_up: number;
    fallback: number;
    /** The `lanes=` of the wanted memory's row, where the row is there and names lanes. */
    lanes: (string | null)[];
}

export async function askPlugin(
    search: (query: string, limit: number) => Promise<string>,
    ids: readonly string[],
    limit: number,
    questions: readonly (readonly [string, number])[] = QUESTIONS,
): Promise<PluginRoad> {
    const road: PluginRoad = { ranks: [], bytes: [], not_set_up: 0, fallback: 0, lanes: [] };
    for (const [question, target] of questions) {
        const result = await search(question, limit);
        const id = ids[target] as string;
        road.ranks.push(rankOf(rankedIds(result), id));
        road.bytes.push(Buffer.byteLength(result));
        if (result.includes(NOT_SET_UP)) road.not_set_up += 1;
        if (result.includes(FALLBACK)) road.fallback += 1;
        road.lanes.push(/ lanes=([a-z,]+) /.exec(headerFor(result, id) ?? "")?.[1] ?? null);
    }
    return road;
}

export interface FindRoad {
    /** The rank of each question's memory among the keys of a Find at limit 32, or null. */
    ranks: (number | null)[];
    /** How many results each Find at limit 32 answered. */
    results: number[];
    /** The reports of `memory`, as `outcome/gap/freshness`, with their counts. */
    reports: Record<string, number>;
    /** Whether the keys of a Find at limit 8 are the first eight of the Find at limit 32. */
    prefix_holds: boolean[];
    find32_ms: number[];
    find8_ms: number[];
    find8_bytes: number[];
    /** The Reads of the results of the Find at limit 8: their answers' bytes and their time, summed a question. */
    read8_bytes: number[];
    read8_ms: number[];
    /** The keys of each Find at limit 32, for the tool mode's answers to be held against. */
    keys: string[][];
}

/** The environment of a gateway process: the data root, and the prototype's order where the run names one. */
export function gatewayEnv(
    dataDir: string,
    order: string | undefined,
    more: Record<string, string> = {},
): Record<string, string> {
    return {
        PATH: process.env.PATH ?? "/usr/bin:/bin",
        XDG_DATA_HOME: dataDir,
        ...(order === undefined ? {} : { EIDNARA_H390_FIND_ORDER: order }),
        ...more,
    };
}

export async function askFind(
    launcher: string,
    dataDir: string,
    directory: string,
    ids: readonly string[],
    order?: string,
    versions: readonly number[] = [1],
    questions: readonly (readonly [string, number])[] = QUESTIONS,
) {
    const gateway = new Gateway(spawn(launcher, ["gateway"], { env: gatewayEnv(dataDir, order) }));
    const road: FindRoad = {
        ranks: [],
        results: [],
        reports: {},
        prefix_holds: [],
        find32_ms: [],
        find8_ms: [],
        find8_bytes: [],
        read8_bytes: [],
        read8_ms: [],
        keys: [],
    };
    try {
        const handle = await gateway.bind({
            versions,
            workspace: "ws-h390",
            principal: "p-1",
            host_session: "s-1",
            sources: ["memory"],
            operations: ["find", "read"],
            directory,
            existing_project: true,
        });
        for (const [index, [question, target]] of questions.entries()) {
            const find = (limit: number) =>
                gateway.exchange("find", {
                    request_id: `f${limit}-${index}`,
                    handle,
                    query: question,
                    sources: ["memory"],
                    limit,
                    deadline_ms: 5_000,
                });
            const wide = await find(32);
            const narrow = await find(8);
            const keysOf = (answer: Json) =>
                (answer.results as { key: string }[]).map((result) => result.key);
            const keys = keysOf(wide.answer);
            const report = (wide.answer.sources as Json[])[0] as Json;
            const word = [report.outcome, report.gap, report.freshness]
                .filter((part) => part !== undefined)
                .join("/");
            road.reports[word] = (road.reports[word] ?? 0) + 1;
            road.keys.push(keys);
            road.ranks.push(rankOf(keys, ids[target] as string));
            road.results.push(keys.length);
            road.prefix_holds.push(
                JSON.stringify(keysOf(narrow.answer)) === JSON.stringify(keys.slice(0, 8)),
            );
            road.find32_ms.push(wide.ms);
            road.find8_ms.push(narrow.ms);
            road.find8_bytes.push(narrow.bytes);
            let bytes = 0;
            let ms = 0;
            for (const [at, result] of (
                narrow.answer.results as { source: string; key: string; revision: number }[]
            ).entries()) {
                const read = await gateway.exchange("read", {
                    request_id: `r-${index}-${at}`,
                    handle,
                    source: result.source,
                    key: result.key,
                    revision: result.revision,
                    deadline_ms: 5_000,
                });
                expect(read.answer.outcome).toBe("content");
                bytes += read.bytes;
                ms += read.ms;
            }
            road.read8_bytes.push(bytes);
            road.read8_ms.push(ms);
        }
    } finally {
        await gateway.dispose();
    }
    return road;
}

/** The wall time of each Find at limit 8, in milliseconds: `passes` passes of the 24 questions through one gateway. */
export async function timeFind(
    launcher: string,
    dataDir: string,
    directory: string,
    order: string | undefined,
    passes = 5,
): Promise<{ ms: number[][]; same_keys_as_first_pass: boolean }> {
    const gateway = new Gateway(spawn(launcher, ["gateway"], { env: gatewayEnv(dataDir, order) }));
    const times: number[][] = [];
    // The keys of each question's answer in the first pass, and whether every later pass answered the same ones in order.
    const first: string[] = [];
    let same = true;
    try {
        const handle = await gateway.bind({
            versions: [1],
            workspace: "ws-h390",
            principal: "p-1",
            host_session: "s-1",
            sources: ["memory"],
            operations: ["find", "read"],
            directory,
            existing_project: true,
        });
        for (let pass = 0; pass < passes; pass++) {
            const row: number[] = [];
            for (const [index, [question]] of QUESTIONS.entries()) {
                const found = await gateway.exchange("find", {
                    request_id: `t-${pass}-${index}`,
                    handle,
                    query: question,
                    sources: ["memory"],
                    limit: 8,
                    deadline_ms: 5_000,
                });
                row.push(found.ms);
                const keys = JSON.stringify(
                    (found.answer.results as { key: string }[]).map((result) => result.key),
                );
                if (pass === 0) first.push(keys);
                else same &&= keys === first[index];
            }
            times.push(row);
        }
    } finally {
        await gateway.dispose();
    }
    return { ms: times, same_keys_as_first_pass: same };
}

export interface ToolRoad {
    /** The tools the server lists. */
    listed: string[];
    ranks: (number | null)[];
    /** Whether `memory_find` at limit 32 answered the keys of the gateway's Find at limit 32, in order. */
    equals_find: boolean[];
    /** The bytes of each `tools/call` answer line, which holds the contract's answer twice and the guidance. */
    bytes: number[];
}

export async function askTool(
    launcher: string,
    dataDir: string,
    directory: string,
    ids: readonly string[],
    find: FindRoad,
    order?: string,
): Promise<ToolRoad> {
    const bind = {
        request_id: "launch",
        versions: [1],
        workspace: "ws-h390",
        principal: "p-1",
        host_session: "tools-1",
        sources: ["memory"],
        operations: ["find", "read"],
        directory,
        existing_project: true,
    };
    const server = new ToolServer(
        spawn(launcher, ["gateway", "--tools", JSON.stringify(bind)], {
            env: gatewayEnv(dataDir, order),
        }),
    );
    const road: ToolRoad = { listed: [], ranks: [], equals_find: [], bytes: [] };
    try {
        road.listed = await server.open();
        for (const [index, [question, target]] of QUESTIONS.entries()) {
            const called = await server.request("tools/call", {
                name: "memory_find",
                arguments: { query: question, sources: ["memory"], limit: 32 },
            });
            const answer = called.result.structuredContent as Json;
            const keys = (answer.results as { key: string }[]).map((result) => result.key);
            road.ranks.push(rankOf(keys, ids[target] as string));
            road.equals_find.push(JSON.stringify(keys) === JSON.stringify(find.keys[index]));
            road.bytes.push(called.bytes);
        }
    } finally {
        await server.dispose();
    }
    return road;
}

/** The eidnara_* tool names of the newest request that the mock provider was sent. */
export function publishedTools(mock: { requests(): { body: { tools?: unknown } }[] }): string[] {
    const tools = mock.requests().at(-1)?.body.tools;
    if (!Array.isArray(tools)) return [];
    return tools
        .map((tool) => (tool as { name?: unknown }).name)
        .filter((name): name is string => typeof name === "string" && name.startsWith("eidnara"))
        .sort();
}

