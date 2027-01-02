#!/usr/bin/env bun

/**
 * Shows a third-party harness that can only call tools, Claude Code with no integration of this product, finding and
 * reading a seeded memory through the gateway's tool mode, and the reference client giving the same answers:
 *
 *     bun packages/e2e-tests/scripts/run-tool-only-harness.ts
 *
 * It needs a built payload (`bun run payload:dev`; `EIDNARA_E2E_PAYLOAD_DIR` names another one), the reference client
 * (`cargo build --locked -p portable-conformance --example reference_client`), and `npm`, which installs the harness
 * from the public registry. The memory, the query and the expectation are those of the release's case
 * `round-trip.json`; the harness is registered and run by the README's own command lines against the scripted model
 * endpoint, the run with its event stream asked for and the servers of other directories left out. The script exits 0
 * where both clients gave the expected answers and 1 otherwise. Of an answer it prints the contract's members alone,
 * and a handle is none of them. `EIDNARA_E2E_REFERENCE_CLIENT_BIN` names another reference client than the built one.
 *
 * With `--table` it runs a table in the place of the case: for each kind of answer and for the longest records, the line
 * that a host of its own gateway is given, the texts that the harness's model is given, read from the model's own
 * requests, and each difference. It then exits 0 where the model was given each of those lines whole, and each record's
 * text as it was written. The record past the harness's own bound is printed and not judged by its whole line, but by
 * its pieces.
 *
 * The run stands in one temporary directory. It is removed at the end, but for the daemon's data root where no stop
 * of the daemon is confirmed: the script then names that directory.
 */

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { isDeepStrictEqual } from "node:util";
import {
    dataRootFitsSetupSocket,
    managedSubtreePath,
} from "@eidnara/opencode/shared/host-lifecycle/paths";
import { shellQuote } from "@eidnara/opencode/shared/shell-quote";
import { waitFor } from "../src/harness-primitives";
import { MockProvider, type MockResponse } from "../src/mock-provider/server";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import {
    missingPayloadFiles,
    PAYLOAD_DIR_ENV,
    PayloadHost,
    payloadManifestDigest,
} from "../src/rust-runner/payload-host";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const CASE_FILE = join(REPO_ROOT, "crates/portable-conformance/fixtures/round-trip.json");
const README = join(REPO_ROOT, "README.md");
const FIND = "mcp__eidnara__memory_find";
const READ = "mcp__eidnara__memory_read";
/** The harness can hold a server's tools back until this tool of its own has loaded them. */
const LOAD_CALL = { id: "load", name: "ToolSearch", input: { query: `select:${FIND},${READ}` } };
const COMMAND_MS = 300_000;
const SEED_MS = 30_000;
const PIPE_MS = 5_000;
/** Far above any output of the run. */
const OUTPUT_BYTES = 16 * 1024 * 1024;

/** Ended by a signal to this process, and every command of `output` with it. A daemon's start or stop ends first. */
const cancel = new AbortController();

/** The members this script reads of the case's five steps. */
export interface RoundTripCase {
    put: Record<string, string>;
    bind: Record<string, unknown>;
    find: { query: string; sources: string[]; limit: number; expect: { sources: unknown[] } };
    read: { expect: { outcome: string } };
}

/** The release's case, refused where it asks for anything but one memory, one Find and the Read of its result. */
export function roundTripCase(text = readFileSync(CASE_FILE, "utf8")): RoundTripCase {
    const { steps } = JSON.parse(text) as { steps: object[] };
    const { put, bind, find, read } = Object.assign({}, ...steps);
    const known =
        isDeepStrictEqual(
            steps.map((step) => Object.keys(step)),
            [["workspace"], ["put"], ["bind"], ["find"], ["read"]],
        ) &&
        isDeepStrictEqual(find.expect, {
            count: 1,
            includes: [put.memory],
            sources: find.expect.sources,
        }) &&
        isDeepStrictEqual(read.key, { latest: put.memory }) &&
        isDeepStrictEqual(read.expect, { outcome: "content", memory: put.memory });
    if (!known) throw new Error("round-trip.json asks for more than this script runs");
    return { put, bind, find, read };
}

/** The JSON texts of one client's Find and Read. */
export interface Answers {
    find: string;
    read: string;
}

/** What the case expects of a Find and of the Read of its one result, for the memory seeded under `key`. */
export function expectedAnswers({ put, find, read }: RoundTripCase, key: string, revision: number) {
    return {
        find: {
            request_id: true,
            results: [{ source: "memory", key, revision }],
            sources: find.expect.sources,
        },
        read: {
            request_id: true,
            outcome: read.expect.outcome,
            revision,
            content: { category: put.category, summary: put.summary, rationale: put.rationale },
            provenance: { source_kind: put.writer, lineage: put.lineage, scope: "workspace" },
        },
    };
}

/**
 * Both answers parsed, without the members named in `dropped`. A `request_id` reads as whether it is a valid one, since
 * each client has its own, and a text that is no JSON equals nothing.
 */
function parsed({ find, read }: Answers, ...dropped: string[]): unknown {
    const member = (name: string, value: unknown) => {
        if (dropped.includes(name)) return undefined;
        if (name !== "request_id") return value;
        const bytes = typeof value === "string" ? Buffer.byteLength(value) : 0;
        return bytes >= 1 && bytes <= 128;
    };
    const parse = (text: string): unknown => {
        try {
            return JSON.parse(text, member);
        } catch {
            return Symbol("no JSON");
        }
    };
    return { find: parse(find), read: parse(read) };
}

/** The one member that the tool mode's answer holds beside the contract's, in either form of a result. */
const NEXT_STEPS = "next_steps";

/** The verdict of a run. The case states no `label`, so the reference client's answers alone hold the harness's. */
export function checks(
    expected: ReturnType<typeof expectedAnswers>,
    harness: Answers,
    reference: Answers,
) {
    return {
        "the harness's results are the case's": isDeepStrictEqual(
            parsed(harness, "label", NEXT_STEPS),
            expected,
        ),
        "the reference client gave the same answers": isDeepStrictEqual(
            parsed(reference),
            parsed(harness, NEXT_STEPS),
        ),
    };
}

export function passes(verdict: ReturnType<typeof checks>): boolean {
    return Object.values(verdict).every(Boolean);
}

/** The members of a Find's and a Read's answer. A handle is a Bind's. */
const ANSWER_MEMBERS = [
    ...["request_id", "refusal", "results", "source", "key", "revision", "label", "sources"],
    ...["outcome", "freshness", "gap", "content", "category", "summary", "rationale"],
    ...["provenance", "source_kind", "lineage", "scope"],
];

/** An answer as the script prints it: the members above alone, in their order. */
export function shown(answer: string): string {
    try {
        return JSON.stringify(JSON.parse(answer), ANSWER_MEMBERS);
    } catch {
        return "no JSON";
    }
}

interface Block {
    type: string;
    id?: string;
    name?: string;
    input?: unknown;
    tool_use_id?: string;
    is_error?: boolean;
    content?: string | Block[];
    text?: string;
}

export function blocks(messages: unknown): Block[] {
    const list = (messages ?? []) as { content?: string | Block[] }[];
    return list.flatMap(({ content }) => (Array.isArray(content) ? content : []));
}

/** The result of the call `id`: its text, or the first text of a list, where a next-step sentence can follow it. */
export function resultOf(
    messages: unknown,
    id: string,
): { text: string; error: boolean } | undefined {
    const result = blocks(messages).find(
        ({ type, tool_use_id }) => type === "tool_result" && tool_use_id === id,
    );
    if (result === undefined) return undefined;
    const { content = "", is_error = false } = result;
    const text =
        typeof content === "string" ? content : content.find(({ type }) => type === "text")?.text;
    return { text: text ?? "", error: is_error };
}

/** The first result a Find's text names, as Read takes it; `undefined` where the text is a refusal or names none. */
function firstResult(found: string): object | undefined {
    try {
        const { source, key, revision } = JSON.parse(found).results[0];
        return { source, key, revision };
    } catch {
        return undefined;
    }
}

/** The model's call of Find for the case. */
export function findCall({ query, sources, limit }: RoundTripCase["find"]) {
    return { id: "find", name: FIND, input: { query, sources, limit } };
}

/**
 * The model's scripted answer to one request, chosen by what the request holds. A request without the two names gets
 * the call that loads them first. A request that needs no further call, such as one of the harness's own, gets a text.
 */
export function scriptedAnswer(
    { messages, tools }: Record<string, unknown>,
    find: RoundTripCase["find"],
): MockResponse {
    const usage = { input_tokens: 1, output_tokens: 1 };
    const call = (tool: object): MockResponse => ({
        content: [{ type: "tool_use", ...tool }],
        stop_reason: "tool_use",
        usage,
    });
    const text = { text: "Done.", usage };
    const results = blocks(messages).filter(({ type }) => type === "tool_result");
    if (results.some(({ tool_use_id }) => tool_use_id === "read")) return text;
    const found = resultOf(messages, "find");
    if (found !== undefined) {
        const first = found.error ? undefined : firstResult(found.text);
        return first ? call({ id: "read", name: READ, input: first }) : text;
    }
    if (results.some(({ tool_use_id }) => tool_use_id !== LOAD_CALL.id)) return text;
    const offered = ((tools ?? []) as { name?: string }[]).map(({ name }) => name);
    if (offered.includes(FIND) && offered.includes(READ)) return call(findCall(find));
    return offered.includes(LOAD_CALL.name) && results.length === 0 ? call(LOAD_CALL) : text;
}

interface Call {
    id: string;
    name: string;
    input: unknown;
}

/** What one headless run's event stream shows, and what of it is not as it must be. */
export function readRun(stream: string, find: Call, read: Call) {
    const [first, ...events] = stream
        .trim()
        .split("\n")
        .map((line) => JSON.parse(line));
    const problems: string[] = [];
    const server = { name: "eidnara", status: "connected", source: "local" };
    if (!isDeepStrictEqual(first.mcp_servers, [server]))
        problems.push("the first event does not read the one registered server as connected");
    const messages = events.flatMap(({ message }) => (message ? [message] : []));
    // Each call and each reply in the stream's order, with the side it stands on.
    const steps = messages.flatMap(({ role, content }) =>
        blocks([{ content }]).flatMap(({ type, id, name, input, tool_use_id }): unknown[] => {
            if (type === "tool_use") return [{ role, id, name, input }];
            return type === "tool_result" ? [{ role, id: tool_use_id }] : [];
        }),
    );
    const answered = (...calls: Call[]) =>
        calls.flatMap((call) => [
            { role: "assistant", ...call },
            { role: "user", id: call.id },
        ]);
    const calls = [
        [find, read],
        [LOAD_CALL, find, read],
    ].find((list) => isDeepStrictEqual(steps, answered(...list)));
    if (calls === undefined)
        problems.push("the harness did not make and answer the two calls once and in order");
    const answer = (id: string) => {
        const result = resultOf(messages, id);
        if (result?.error)
            problems.push(
                `the harness marks the ${id}'s result as an error, as it does a denied call`,
            );
        return result?.text ?? "";
    };
    const answers: Answers = { find: answer("find"), read: answer("read") };
    return { servers: first.mcp_servers, calls: calls ?? [], answers, problems };
}

/**
 * The revision a client opened with, from the tool mode's log in the files where the harness keeps standard error.
 * `undefined` where no `initialize` line stands there: the harness can write its file ahead of that line. Throws where
 * any such line names no revision.
 */
export function offeredRevision(log: string): string | undefined {
    const offered = /\\"event\\":\\"initialize\\",\\"offered\\":\\"([\d-]+)\\"/.exec(log)?.[1];
    if (/\\"event\\":\\"initialize\\"(?!,\\"offered\\":\\"[\d-]+\\")/.test(log))
        throw new Error("the tool server logged no revision of the client's");
    return offered;
}

/** What fills each place of the README's registration line, in the line's order. */
export interface LaunchValues {
    "data root": string;
    "eidnara-host": string;
    bind: string;
}

/** The harness's version and the two command lines, as the README has them. */
export function readmeCommands(values: LaunchValues, readme = readFileSync(README, "utf8")) {
    const line = (start: string): string => {
        const [found, ...more] = readme.split("\n").filter((text) => text.startsWith(start));
        if (found === undefined || more.length > 0)
            throw new Error(`README.md holds no single line that begins with \`${start}\``);
        return found;
    };
    const version = /`(\d+\.\d+\.\d+)`/.exec(line("| Claude Code ("))?.[1];
    if (version === undefined) throw new Error("the README's row of Claude Code names no version");
    const places: string[] = [];
    // Each value goes into the line's own quotes, escaped for the kind they are.
    const register = line("claude mcp add eidnara ").replace(
        /(["'])<(data root|eidnara-host|bind)>\1/g,
        (_whole, quote: string, place: keyof LaunchValues) => {
            places.push(place);
            if (quote === "'") return shellQuote(values[place]);
            return `"${values[place].replace(/["\\$`]/g, "\\$&")}"`;
        },
    );
    if (!isDeepStrictEqual(places, Object.keys(values)))
        throw new Error("the README's registration line does not hold its three places once");
    return { version, register, run: line("claude -p ") };
}

/** The whole text of a pipe. Past `most` bytes it ends the command and throws. */
async function textOf(pipe: ReadableStream<Uint8Array>, most: number, command: Bun.Subprocess) {
    const chunks: Uint8Array[] = [];
    let size = 0;
    for await (const chunk of pipe) {
        size += chunk.byteLength;
        if (size > most) {
            command.kill("SIGKILL");
            throw new Error(`a command wrote more than ${most} bytes`);
        }
        chunks.push(chunk);
    }
    return Buffer.concat(chunks).toString();
}

/**
 * Runs `command` to its end and returns its standard output, which no error text holds. An exit other than 0 throws,
 * and so does output that is larger than `most` bytes or that a program left behind keeps open for `pipeMs`.
 */
export async function output(
    command: string[],
    cwd: string,
    env: Record<string, string>,
    { timeout = COMMAND_MS, pipeMs = PIPE_MS, most = OUTPUT_BYTES } = {},
) {
    cancel.signal.throwIfAborted();
    const { signal } = cancel;
    const limits = { signal, timeout, killSignal: "SIGKILL" } as const;
    const child = Bun.spawn(command, { cwd, env, stdin: "ignore", stderr: "pipe", ...limits });
    const texts = Promise.all([
        textOf(child.stdout, most, child),
        textOf(child.stderr, most, child),
    ]);
    // The race below reads a rejection; until then it would count as unhandled.
    texts.catch(() => undefined);
    await child.exited;
    const read = await Promise.race([texts, Bun.sleep(pipeMs)]);
    cancel.signal.throwIfAborted();
    const ended = `${command.join(" ")} ended with ${child.exitCode ?? child.signalCode}`;
    if (!read) throw new Error(`${ended}, and its output stayed open`);
    if (child.exitCode !== 0) throw new Error(`${ended}: ${read[1]}`);
    return read[0];
}

/**
 * Seeds the case's memory through the seeding mode. The statement is sent again while the launcher says that the store
 * starts (`SeedError::Unknown` in `crates/portable-gateway/src/seed.rs`, printed behind `eidnara-host gateway: seeding`),
 * and no send runs past `SEED_MS`; one that its limit ended is not sent again.
 */
function seed(host: PayloadHost, launcher: string, dataRoot: string, { put }: RoundTripCase) {
    writeFileSync(join(managedSubtreePath(dataRoot), "portable-seeding.marker"), "");
    const { workspace, category, summary, rationale, writer, lineage } = put;
    const memory = { category, summary, rationale, source_kind: writer, lineage };
    const statement = JSON.stringify({ workspace, write: { put: { name: put.memory, memory } } });
    const deadline = Date.now() + SEED_MS;
    const send = async () => {
        const limits = { timeout: Math.max(1, deadline - Date.now()) };
        const command = [launcher, "gateway", "--seed", statement];
        try {
            const receipt = await output(command, dataRoot, { XDG_DATA_HOME: dataRoot }, limits);
            return JSON.parse(receipt) as { object_id: string; revision: number };
        } catch (error) {
            const starting =
                / ended with 1: .*outcome unknown \(unavailable: store_starting\); sending the statement again replays it/s;
            if (error instanceof Error && starting.test(error.message)) return undefined;
            throw error;
        }
    };
    return waitFor("the seeding", send, SEED_MS, () => host.hostLog());
}

/** Installs the harness under `home`, which is its home and temporary directory too, and returns its environment. */
export async function install(home: string, version: string) {
    const prefix = join(home, "prefix");
    mkdirSync(join(home, "project"), { recursive: true });
    const env = {
        PATH: `${join(prefix, "bin")}:${process.env.PATH}`,
        HOME: home,
        TMPDIR: home,
        CLAUDE_CONFIG_DIR: join(home, "config"),
        CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: "1",
    };
    const harness = `@anthropic-ai/claude-code@${version}`;
    await output(["npm", "install", "--global", "--prefix", prefix, harness], home, env);
    if (Bun.which("claude", { PATH: env.PATH }) !== join(prefix, "bin/claude"))
        throw new Error("`claude` does not name the harness this run installed");
    const printed = (await output(["claude", "--version"], home, env)).trim();
    if (printed !== `${version} (Claude Code)`)
        throw new Error(`the harness is not of the README's version ${version}`);
    console.log(`harness: ${printed}`);
    return env;
}

/** Registers the tool server in the harness, runs the harness once, prints that run and returns its two results. */
async function harnessAnswers(
    env: Awaited<ReturnType<typeof install>>,
    commands: ReturnType<typeof readmeCommands>,
    test: RoundTripCase,
    read: object,
): Promise<Answers> {
    const project = join(env.HOME, "project");
    await output(["bash", "-c", commands.register], project, env);
    // Without its first flag the harness also starts the servers of any `.mcp.json` in a directory above the project.
    const flags = "--setting-sources local --output-format stream-json --verbose";
    const endpoint = new MockProvider();
    endpoint.addMatcher((body) => scriptedAnswer(body, test.find));
    const { baseURL } = await endpoint.start();
    const stream = await output(["bash", "-c", `${commands.run} ${flags}`], project, {
        ...env,
        ANTHROPIC_BASE_URL: baseURL,
        ANTHROPIC_API_KEY: `placeholder-${crypto.randomUUID()}`,
    }).finally(() => endpoint.stop());

    const { servers, calls, answers, problems } = readRun(stream, findCall(test.find), {
        id: "read",
        name: READ,
        input: read,
    });
    if (problems.length > 0) throw new Error(problems.join("; "));
    console.log(`servers at the first event: ${JSON.stringify(servers)}`);
    for (const { name, input } of calls) console.log(`call: ${name} ${JSON.stringify(input)}`);
    const glob = new Bun.Glob(".cache/**/mcp-logs-eidnara/*.jsonl");
    const files = [...glob.scanSync({ cwd: env.HOME, dot: true, absolute: true })];
    const log = files.map((file) => readFileSync(file, "utf8")).join("");
    const offered = offeredRevision(log);
    console.log(
        offered === undefined
            ? "the harness's log holds no `initialize` line of the tool server's"
            : `protocol revision the harness opened with: ${offered}`,
    );
    return answers;
}

/**
 * Every text of the result of the call `id`, in order, and behind them a word of ours where it is marked as an error. Of
 * an error the harness joins the texts by line feeds, and an answer's own line holds none.
 */
export function textsOf(messages: unknown, id: string): string[] {
    const { content = [], is_error } =
        blocks(messages).find(({ tool_use_id }) => tool_use_id === id) ?? {};
    const texts =
        typeof content === "string" ? [content] : content.map(({ text, type }) => text ?? type);
    return is_error ? [...texts.join("\n").split("\n"), "MARKED AS AN ERROR"] : texts;
}

/**
 * The model's answer to one request of a run of `calls`: the first that has no result yet, behind the loading call where
 * the harness holds the two tools back, or a text behind the last.
 */
export function nextCall(
    { messages, tools }: Record<string, unknown>,
    calls: Call[],
): MockResponse {
    const waits = ({ id }: Call) => !blocks(messages).some(({ tool_use_id }) => tool_use_id === id);
    const offered = ((tools ?? []) as { name?: string }[]).map(({ name }) => name);
    const loads = offered.includes(LOAD_CALL.name) ? [LOAD_CALL] : [];
    const next = (offered.includes(FIND) && offered.includes(READ) ? calls : loads).find(waits);
    const usage = { input_tokens: 1, output_tokens: 1 };
    if (next === undefined) return { text: "Done.", usage };
    return { content: [{ type: "tool_use", ...next }], stop_reason: "tool_use", usage };
}

/**
 * Whether the model was given the native host's line in the first text of a result, and what stood beside it or instead:
 * the next steps, which that text holds as a member, and each text behind it that repeats none of them.
 */
export function difference(native: string, [line = "", ...behind]: string[]) {
    const given = parsed({ find: line, read: line }, NEXT_STEPS) as Answers;
    const same = isDeepStrictEqual(given, parsed({ find: native, read: native }));
    const steps: string[] = same ? (JSON.parse(line)[NEXT_STEPS] ?? []) : [line, ...behind];
    const more = behind.filter((text) => !steps.includes(text)).map((text) => `BESIDE IT: ${text}`);
    const named = same ? [...steps, ...more] : ["NOT GIVEN", ...steps];
    return { same, named: named.map((it) => it.slice(0, 110).replace(/\s+/g, " ")) };
}

/**
 * The table's line for `row`, and whether the row holds: the model was given the native host's line, that line has the
 * word that `row` begins with, and its `content` is what was `written`, since both sides can be given one cut text.
 */
export function tableRow(row: string, native: string, texts: string[], written?: object) {
    const { same, named } = difference(native, texts);
    const isWhole = same && isDeepStrictEqual(JSON.parse(texts[0] ?? "").content, written);
    if (same && !isWhole) named.unshift("NOT THE TEXT WRITTEN");
    const { outcome, refusal, sources, results } = JSON.parse(native);
    const word: string = outcome ?? refusal ?? `${sources[0].outcome}, ${results.length} results`;
    const given = `${word}, ${Buffer.byteLength(native)} bytes`;
    const line = `| ${[row, given, isWhole ? "yes" : "NO", named.join("; ")].join(" | ")} |`;
    return { line, held: isWhole && row.startsWith(word) };
}

/**
 * The line of a row of pieces, and whether it holds: the model was given each piece that the native host was, and joined
 * text by text they are what was `written`.
 */
export function piecesRow(row: string, native: string[], given: string[][], written: object) {
    const rows = native.map((line, at) => difference(line, given[at] ?? []));
    const same = rows.filter((it) => it.same).length;
    const joined = (name: string) =>
        given.map(([line = ""]) => JSON.parse(line).piece?.[name]).join("");
    const isWhole =
        same === native.length &&
        Object.entries(written).every(([name, text]) => joined(name) === text);
    const named = [...new Set(rows.flatMap((it) => it.named))].join("; ");
    const shown = isWhole ? "yes, and joined the text written" : "NO";
    const line = `| ${row} | ${native.length} pieces | ${shown}, ${same} of them | ${named} |`;
    return { line, held: isWhole };
}

/** The texts that the model was given for the call `id`: those in the first of its requests that holds the result. */
export function givenFor(id: string, requests: unknown[]): string[] {
    const texts = requests.map((messages) => textsOf(messages, id));
    return texts.find((given) => given.length > 0) ?? [];
}

/**
 * The pair of a record that a `write` of `form` stores. The write is sent again as it was while it answers
 * `unavailable`, as it does while the store opens behind the Bind.
 */
export async function writtenPair(
    ask: (operation: string, body: object) => Promise<string>,
    form: object,
) {
    const body = { source: "memory", write_id: crypto.randomUUID(), ...form };
    const decided = async () => {
        const answer = JSON.parse(await ask("write", body));
        return answer.outcome === "unavailable" ? undefined : answer;
    };
    const answer = await waitFor("a write of the table", decided, SEED_MS, () => "");
    const { outcome, key, revision } = answer;
    if (outcome !== "written") throw new Error(`a write answered ${JSON.stringify(answer)}`);
    return { key, revision };
}

/** A host's own gateway over lines, started with `options` and bound by `bind`, and what it is given for a request. */
async function nativeHost(launcher: string, dataRoot: string, bind: string, ...options: string[]) {
    const env = { XDG_DATA_HOME: dataRoot };
    const gateway = spawn(launcher, ["gateway", ...options], { env });
    const lines = createInterface({ input: gateway.stdout })[Symbol.asyncIterator]();
    let sent = 0;
    const ask = async (operation: string, body: object): Promise<string> => {
        // An id of its own for each send, of one length, so that no row's bytes turn on how many went ahead.
        const request_id = `n${String(++sent).padStart(5, "0")}`;
        const request = { [operation]: { ...body, request_id } };
        gateway.stdin.write(`${JSON.stringify(request)}\n`);
        const late = Bun.sleep(SEED_MS).then(() => ({ value: undefined }));
        const { value } = await Promise.race([lines.next(), late]);
        if (typeof value !== "string") throw new Error("the native gateway gave no answer");
        return value;
    };
    const bound = async () => JSON.parse(await ask("bind", JSON.parse(bind))).handle;
    const handle: string = await waitFor("the native Bind", bound, SEED_MS, () => "");
    const own = { handle, deadline_ms: 5_000 };
    return {
        ask: (operation: string, body: object) => ask(operation, { ...own, ...body }),
        end: () => gateway.stdin.end(),
    };
}

type Env = Awaited<ReturnType<typeof install>>;

/** What the model of one headless run is given for each of `calls`, by its own requests; `ahead` runs as it makes the first. */
async function modelIsGiven(env: Env, run: string, calls: Call[], ahead = () => {}) {
    const endpoint = new MockProvider();
    endpoint.addMatcher((body) => {
        const answer = nextCall(body, calls);
        if (isDeepStrictEqual(answer.content, [{ type: "tool_use", ...calls[0] }])) ahead();
        return answer;
    });
    const { baseURL } = await endpoint.start();
    await output(["bash", "-c", `${run} --setting-sources local`], join(env.HOME, "project"), {
        ...env,
        ANTHROPIC_BASE_URL: baseURL,
        ANTHROPIC_API_KEY: `placeholder-${crypto.randomUUID()}`,
    }).finally(() => endpoint.stop());
    const requests = endpoint.requests().map(({ body }) => body.messages);
    return calls.map(({ id }) => givenFor(id, requests));
}

const TABLE_BIND = `{"request_id":"launch","versions":[1,2],"workspace":"table","principal":"me","host_session":"table","sources":["memory"],"operations":["find","read","write"]}`;
/** The most bytes of text that a `write` stores, and those of the import, whose commit holds under 1 MiB. */
const WRITE_BYTES = 131_072;
const IMPORT_BYTES = 1_000_000;
const filled = (bytes: number, text: string) => text.padEnd(bytes, " plain words of a record.");

/** A file as `workspace export` writes one, of one live record. */
function exported({ summary, rationale }: { summary: string; rationale: string }): string {
    const texts = `"summary":"${summary}","rationale":"${rationale}"`;
    const ahead = `{"form":"eidnara-workspace-memory","version":1,"workspace":"project:${"0".repeat(64)}"}
{"object_id":"mem_table","decision_id":"dec_table","revision":0,"lineage":"eidnara_memory","source_kind":"assistant","category":"DECISION","sensitivity":"normal",${texts},"state":"live"}
`;
    return `${ahead}{"lines":1,"sha256":"${createHash("sha256").update(ahead).digest("hex")}"}\n`;
}

/**
 * An operation of the contract and its members, but for those that a host's gateway sets for itself, and the `content`
 * that was written where the answer is to hold it.
 */
type Ask = readonly [operation: string, input: object, written?: object];

/**
 * Prints the table and returns whether the model was given each line of the native host's whole. The rows of the import
 * asked whole, which is past the harness's own bound, are printed and not judged: a launch of version 1 has no pieces, so
 * neither way brings the record there. Each row begins with the word that the native host is to be given. The daemon is
 * stopped behind it.
 */
async function table(host: PayloadHost, launcher: string, dataRoot: string, env: Env) {
    const values = { "data root": dataRoot, "eidnara-host": launcher, bind: TABLE_BIND };
    const { register, run } = readmeCommands(values);
    const project = join(env.HOME, "project");
    await output(["bash", "-c", register], project, env);
    const native = await nativeHost(launcher, dataRoot, TABLE_BIND);
    const write = (form: object) => writtenPair(native.ask, form);
    const memory = (summary: string, rationale = "") => ({
        content: { category: "DECISION", summary, rationale },
    });
    const harbor = memory("a harbor opens");
    const kept = await write({ put: harbor });
    const before = await write({ put: memory("a lantern stands") });
    await write({ put: memory("a lantern hangs") });
    await write({ correct: { ...before, ...memory("a lantern stands lit") } });
    const gone = await write({ put: memory("a meadow") });
    await write({ retire: gone });
    const rest = WRITE_BYTES - "DECISION".length - "a glacier".length;
    const glacier = memory("a glacier", filled(rest, ""));
    const longest = await write({ put: glacier });
    const orchard = memory(filled(IMPORT_BYTES / 2, "an orchard"), filled(IMPORT_BYTES / 2, ""));
    const file = join(env.HOME, "memory");
    writeFileSync(file, exported(orchard.content));
    const act = ["workspace", "import", "--workspace", "table", "--operator", "me", "--from", file];
    await output([launcher, ...act], project, { XDG_DATA_HOME: dataRoot });

    const find = (query: string) => ["find", { query, sources: ["memory"], limit: 8 }] as const;
    const read = (pair: object, { content }: { content?: object } = {}): Ask => {
        return ["read", { source: "memory", ...pair }, content];
    };
    const imported = firstResult(await native.ask(...find("orchard"))) ?? {};
    console.log("| row | the native host is given | the model the same | beside it, or instead |");
    console.log("|---|---|---|---|");
    const show = (row: string, line: string, texts: string[], written?: object) => {
        const shown = tableRow(row, line, texts, written);
        console.log(shown.line);
        return shown.held;
    };
    const asked = async (rows: Record<string, Ask>, from = native, ahead?: () => void) => {
        const calls = Object.entries(rows).map(([id, [operation, input]]) => {
            return { id: id.replace(/\W/g, "-"), name: operation === "find" ? FIND : READ, input };
        });
        const given = await modelIsGiven(env, run, calls, ahead);
        for (const [at, [row, ask]] of Object.entries(rows).entries())
            held.push(show(row, await from.ask(ask[0], ask[1]), given[at] ?? [], ask[2]));
    };
    const held: boolean[] = [];
    await asked({
        "complete, 1 results: a match": find("harbor"),
        content: read(kept, harbor),
        "complete, 0 results: no match": find("zebra"),
        denied: read({ ...kept, source: "other" }),
        changed: read(before),
        missing: read(gone),
    });
    for (const time of [1, 2, 3])
        await asked({ [`content: the longest write, run ${time}`]: read(longest, glacier) });
    const past = { id: "past", name: READ, input: imported };
    const [given = []] = await modelIsGiven(env, run, [past]);
    const line = await native.ask("read", { source: "memory", ...imported });
    const isShown = tableRow("content", line, [line], orchard.content).held;
    const row = isShown ? "content: an import past the bound" : "NOTHING SHOWN of the import";
    show(row, line, given, orchard.content);
    held.push(isShown);
    // Each place is the `next` of the line that the native host was given ahead of it.
    const [places, pieces] = [[0], [] as string[]];
    for (const from of places) {
        const piece = await native.ask("read", { source: "memory", ...imported, from });
        pieces.push(piece);
        const { next } = JSON.parse(piece);
        // No record has more pieces than bytes, and a `next` that stays where it is would never end.
        if (next > from) places.push(next);
    }
    const reads = places.map((from) => {
        return { ...past, id: `from-${from}`, input: { ...imported, from } };
    });
    for (const time of [1, 2, 3]) {
        const given = await modelIsGiven(env, run, reads);
        const shown = piecesRow(`piece: that import, run ${time}`, pieces, given, orchard.content);
        console.log(shown.line);
        held.push(shown.held);
    }

    const again = async (line: string) => {
        await output(["claude", "mcp", "remove", "eidnara", "--scope", "local"], project, env);
        await output(["bash", "-c", line], project, env);
    };
    const first = (bind: string) =>
        bind.replace('"versions":[1,2]', '"versions":[1]').replace(',"write"', "");
    await again(first(register));
    const older = await nativeHost(launcher, dataRoot, first(TABLE_BIND));
    const neither = await modelIsGiven(env, run, [past, ...reads.slice(0, 1)]);
    for (const [at, input] of [imported, { ...imported, from: 0 }].entries()) {
        const word = at === 0 ? "content: that import" : "malformed_request: its piece from 0";
        const answer = await older.ask("read", { source: "memory", ...input });
        held.push(show(`${word} under version 1`, answer, neither[at] ?? []) || at === 0);
    }
    older.end();
    await again(`${register} --scan-bound 1`);
    const bounded = await nativeHost(launcher, dataRoot, TABLE_BIND, "--scan-bound", "1");
    await asked({ "partial, 1 results": find("lantern") }, bounded);
    bounded.end();
    let stopped: Promise<void> | undefined;
    await asked({ unavailable: read(kept) }, native, () => {
        stopped = host.stop();
    });
    await stopped;
    return held.every(Boolean);
}

async function main(): Promise<boolean> {
    const payload = resolve(
        process.env[PAYLOAD_DIR_ENV] ?? join(REPO_ROOT, "packages/host-linux-x64-gnu"),
    );
    const client =
        process.env.EIDNARA_E2E_REFERENCE_CLIENT_BIN ??
        join(REPO_ROOT, "target/debug/examples/reference_client");
    const missing = missingPayloadFiles(payload).map((file) => join(payload, file));
    if (!isExecutableFile(client)) missing.push(client);
    if (missing.length > 0) throw new Error(`build these first: ${missing.join(", ")}`);
    const launcher = join(payload, "payload/bin/eidnara-host");
    const digest = payloadManifestDigest(payload);
    console.log(`build: payload-manifest digest ${digest} (SHA-256 without the final newline)`);
    const isTheBuild = () => {
        if (payloadManifestDigest(payload) !== digest)
            throw new Error("the payload was built anew during the run");
    };

    const test = roundTripCase();
    const parent = realpathSync(tmpdir());
    if (!dataRootFitsSetupSocket(join(parent, "eidnara-tools-XXXXXX/data")))
        throw new Error(`${parent} is too long for the daemon's data root: set a shorter TMPDIR`);
    for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"] as const)
        process.on(signal, () => cancel.abort(new Error(`ended by ${signal}`)));
    const run = mkdtempSync(join(parent, "eidnara-tools-"));
    const [dataRoot, home] = [join(run, "data"), join(run, "harness")];
    let host: PayloadHost | undefined;
    try {
        const { gateway, expect, ...launch } = test.bind;
        const commands = readmeCommands({
            "data root": dataRoot,
            "eidnara-host": launcher,
            bind: JSON.stringify({ request_id: "launch", ...launch }),
        });
        const env = await install(home, commands.version);
        mkdirSync(dataRoot, { mode: 0o700 });
        host = PayloadHost.start(dataRoot, payload);
        if (process.argv.includes("--table")) {
            const held = await table(host, launcher, dataRoot, env);
            host = undefined;
            isTheBuild();
            return held;
        }
        const { object_id: key, revision } = await seed(host, launcher, dataRoot, test);
        const expected = expectedAnswers(test, key, revision);
        const harness = await harnessAnswers(env, commands, test, {
            source: "memory",
            key,
            revision,
        });

        const line = [client, test.put.workspace, test.find.query, launcher, "gateway"];
        const lines = (await output(line, run, { XDG_DATA_HOME: dataRoot })).trim().split("\n");
        // The first line answers the Bind and holds the handle.
        const [, find, read] = lines;
        if (lines.length !== 3 || find === undefined || read === undefined)
            throw new Error(`the reference client wrote ${lines.length} lines in place of 3`);
        const reference = { find, read };
        isTheBuild();

        for (const name of ["find", "read"] as const) {
            const { request_id, ...answer } = expected[name];
            console.log(`${name}, expected:         ${JSON.stringify(answer)}`);
            console.log(`${name}, harness:          ${shown(harness[name])}`);
            console.log(`${name}, reference client: ${shown(reference[name])}`);
        }
        const verdict = checks(expected, harness, reference);
        for (const [check, held] of Object.entries(verdict))
            console.log(`${held ? "yes" : "NO"}: ${check}`);
        cancel.signal.throwIfAborted();
        return passes(verdict);
    } catch (error) {
        // Said here, since a stop that fails below throws an error of its own.
        console.error(error);
        return false;
    } finally {
        try {
            await host?.stop();
        } finally {
            rmSync(home, { recursive: true, force: true });
            // A confirmed stop has removed the data root. A start that failed can have left a daemon behind.
            if (existsSync(dataRoot))
                console.error(`${dataRoot} is kept, since no stop of its daemon is confirmed`);
            else rmSync(run, { recursive: true, force: true });
        }
    }
}

if (import.meta.main) process.exit((await main()) ? 0 : 1);
