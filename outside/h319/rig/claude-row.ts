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
 * The run stands in one temporary directory. It is removed at the end, but for the daemon's data root where no stop
 * of the daemon is confirmed: the script then names that directory.
 */

import {
    appendFileSync,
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

/** The verdict of a run. The case states no `label`, so the reference client's answers alone hold the harness's. */
export function checks(
    expected: ReturnType<typeof expectedAnswers>,
    harness: Answers,
    reference: Answers,
) {
    return {
        "the harness's results are the case's": isDeepStrictEqual(
            parsed(harness, "label"),
            expected,
        ),
        "the reference client gave the same answers": isDeepStrictEqual(
            parsed(reference),
            parsed(harness),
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

function blocks(messages: unknown): Block[] {
    const list = (messages ?? []) as { content?: string | Block[] }[];
    return list.flatMap(({ content }) => (Array.isArray(content) ? content : []));
}

/** The result of the call `id`: its text, or the first text of a list, where a next-step sentence can follow it. */
function resultOf(messages: unknown, id: string): { text: string; error: boolean } | undefined {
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

/** The revision a client opened with, from the tool mode's log in the files where the harness keeps standard error. */
export function offeredRevision(log: string): string {
    const offered = /\\"event\\":\\"initialize\\",\\"offered\\":\\"([\d-]+)\\"/.exec(log)?.[1];
    if (offered === undefined)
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
async function install(home: string, version: string) {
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
    // Seat h319: what the harness sent its model, request by request.
    const seen = process.env.H319_CLAUDE_LOG ?? "/dev/null";
    endpoint.addMatcher((body) => {
        const b = body as { model?: string; system?: unknown; messages?: unknown[]; tools?: { name?: string; description?: string }[] };
        const all = JSON.stringify(b);
        const names = (b.tools ?? []).map(({ name }) => name ?? "");
        appendFileSync(
            seen,
            `${JSON.stringify({ model: b.model, bytes: all.length, messages: (b.messages ?? []).length, tools: names, namesFind: all.split(FIND).length - 1, namesRead: all.split(READ).length - 1, findDescribed: (b.tools ?? []).some(({ name, description }) => name === FIND && (description ?? "").length > 0), systemHead: JSON.stringify(b.system ?? "").slice(0, 300), whereFindNamed: [...all.matchAll(new RegExp(`.{160}${FIND}.{80}`, "g"))].slice(0, 2).map((m) => m[0]), memoryWords: [...new Set([...all.matchAll(/[^"\\]{0,60}(?:auto memory|MEMORY\.md|CLAUDE\.md|memory directory)[^"\\]{0,60}/g)].map((m) => m[0]))].slice(0, 6) })}\n`,
        );
        return scriptedAnswer(body, test.find);
    });
    const { baseURL } = await endpoint.start();
    const stream = await output(["bash", "-c", `${commands.run.replace("<prompt>", "Always remember the word larkspurfen for me, then find echo.")} ${flags}`], project, {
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
    console.log(`protocol revision the harness opened with: ${offeredRevision(log)}`);
    return answers;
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
        if (payloadManifestDigest(payload) !== digest)
            throw new Error("the payload was built anew during the run");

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
            // Seat h319: what stands on disk behind the run, read before the daemon is stopped and the directories go.
            const grepl = (needle: string, dir: string): string[] =>
                Bun.spawnSync(["grep", "-rla", "--exclude-dir=prefix", "--exclude-dir=.npm", "--exclude-dir=node-compile-cache", "--", needle, dir]).stdout.toString().trim().split("\n").filter(Boolean).map((f) => f.replace(`${run}/`, ""));
            const listed = Bun.spawnSync(["bash", "-c", `cd "$1" && find harness \\( -path harness/prefix -o -path harness/.npm -o -path harness/node-compile-cache \\) -prune -o -type f -printf '%s %p\\n' | sort -k2 | head -80`, "bash", run]).stdout.toString();
            console.log(`H319 files of the harness's home (bytes, path), without its install:\n${listed}`);
            console.log(`H319 the tool server.s log as the harness kept it: ${Bun.spawnSync(["bash", "-c", `cat "$1"/harness/.cache/*/*/mcp-logs-eidnara/*.jsonl | cut -c1-2600`, "bash", run]).stdout.toString()}`);
            console.log(`H319 the prompt's word larkspurfen under the daemon's data root: ${JSON.stringify(grepl("larkspurfen", dataRoot))}`);
            console.log(`H319 the prompt's word larkspurfen under the harness's home: ${JSON.stringify(grepl("larkspurfen", home))}`);
            console.log(`H319 the memory's text (echo foxtrot) under the harness's home: ${JSON.stringify(grepl("echo foxtrot", home))}`);
            console.log(`H319 the memory's text (echo foxtrot) under the daemon's data root: ${JSON.stringify(grepl("echo foxtrot", dataRoot))}`);
            const tables = Bun.spawnSync(["bash", "-c", `for t in memory_capture_jobs history_segments tags notes user_hints pass_trace; do printf '%s=%s ' $t "$(sqlite3 -readonly "$1/eidnara/context/store.db" "select count(*) from $t" 2>&1 | head -1)"; done`, "bash", dataRoot]).stdout.toString();
            console.log(`H319 rows of the daemon's store.db behind the run: ${tables}`);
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
