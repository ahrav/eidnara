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
 * `round-trip.json`; the harness is registered and run by the README's own command lines, the run with its event stream
 * asked for, against the scripted model endpoint. The daemon, the harness and their files stand in one temporary
 * directory, removed at the end. The script exits 0 where every answer is the expected one and 1 otherwise. It prints
 * no handle and no key of the daemon.
 */

import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { waitFor } from "../src/harness-primitives";
import { FIXTURE_KEY, MockProvider, type MockResponse } from "../src/mock-provider/server";
import { isExecutableFile } from "../src/rust-runner/daemon-examples";
import {
    missingPayloadFiles,
    PAYLOAD_DIR_ENV,
    PayloadHost,
    payloadManifestDigest,
} from "../src/rust-runner/payload-host";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const CASE_FILE = join(REPO_ROOT, "crates/portable-conformance/fixtures/round-trip.json");
/** The version of the README's row. */
const HARNESS = "@anthropic-ai/claude-code@2.1.358";
const FIND = "mcp__eidnara__memory_find";
const READ = "mcp__eidnara__memory_read";
const COMMAND_MS = 300_000;
const SEED_MS = 30_000;

/** The members this script reads of the case's five steps. */
export interface RoundTripCase {
    put: Record<string, string>;
    bind: Record<string, unknown>;
    find: { query: string; sources: string[]; limit: number; expect: { sources: unknown[] } };
    read: { expect: { outcome: string } };
}

export function roundTripCase(): RoundTripCase {
    const { steps } = JSON.parse(readFileSync(CASE_FILE, "utf8")) as { steps: object[] };
    return Object.assign({}, ...steps) as RoundTripCase;
}

/** The JSON texts of one client's Find and Read. */
export interface Answers {
    find: string;
    read: string;
}

/** What the case expects of a Find and of the Read of its one result, for the memory seeded under `key`. */
export function expectedAnswers({ put, find, read }: RoundTripCase, key: string, revision: number) {
    return {
        find: { results: [{ source: "memory", key, revision }], sources: find.expect.sources },
        read: {
            outcome: read.expect.outcome,
            revision,
            content: { category: put.category, summary: put.summary, rationale: put.rationale },
            provenance: { source_kind: put.writer, lineage: put.lineage, scope: "workspace" },
        },
    };
}

/** Both answers parsed, with the members named in `dropped` left out at every depth. */
function parsedWithout({ find, read }: Answers, ...dropped: string[]): unknown {
    const keep = (name: string, value: unknown) => (dropped.includes(name) ? undefined : value);
    return { find: JSON.parse(find, keep), read: JSON.parse(read, keep) };
}

/** The verdict of a run. The case states no `label`, so the reference client's answers alone hold the harness's. */
export function checks(
    expected: ReturnType<typeof expectedAnswers>,
    harness: Answers,
    reference: Answers,
) {
    return {
        "the harness's results are the case's": isDeepStrictEqual(
            parsedWithout(harness, "request_id", "label"),
            expected,
        ),
        "the reference client gave the same answers": isDeepStrictEqual(
            parsedWithout(reference, "request_id"),
            parsedWithout(harness, "request_id"),
        ),
    };
}

interface Block {
    type: string;
    name?: string;
    input?: unknown;
    tool_use_id?: string;
    content?: unknown;
}

function blocks(messages: unknown): Block[] {
    const list = (messages ?? []) as { content?: string | Block[] }[];
    return list.flatMap(({ content }) => (Array.isArray(content) ? content : []));
}

/** The text of the result of the call `id`, empty where it is no text; `undefined` where `messages` hold no result. */
function resultOf(messages: unknown, id: string): string | undefined {
    const result = blocks(messages).find((block) => block.tool_use_id === id);
    if (result === undefined) return undefined;
    return typeof result.content === "string" ? result.content : "";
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

/**
 * The model's scripted answer to one request, chosen by what the request holds. The harness can hold a server's tools
 * back until its own tool `ToolSearch` has loaded them, so a request without the two names gets that call first.
 * A request that needs no further call, such as one of the harness's own, gets a plain text.
 */
export function scriptedAnswer(
    body: Record<string, unknown>,
    { query, sources, limit }: RoundTripCase["find"],
): MockResponse {
    const usage = { input_tokens: 1, output_tokens: 1 };
    const call = (id: string, name: string, input: unknown): MockResponse => ({
        content: [{ type: "tool_use", id, name, input }],
        stop_reason: "tool_use",
        usage,
    });
    const text = { text: "Done.", usage };
    if (resultOf(body.messages, "read") !== undefined) return text;
    const found = resultOf(body.messages, "find");
    if (found !== undefined) {
        const first = firstResult(found);
        return first ? call("read", READ, first) : text;
    }
    const offered = ((body.tools ?? []) as { name?: string }[]).map(({ name }) => name);
    if (offered.includes(FIND) && offered.includes(READ))
        return call("find", FIND, { query, sources, limit });
    if (offered.includes("ToolSearch") && resultOf(body.messages, "load") === undefined)
        return call("load", "ToolSearch", { query: `select:${FIND},${READ}` });
    return text;
}

/** The README's one line that begins with `start`. */
function readmeLine(start: string): string {
    const lines = readFileSync(join(REPO_ROOT, "README.md"), "utf8").split("\n");
    const [line, ...more] = lines.filter((text) => text.startsWith(start));
    if (line === undefined || more.length > 0)
        throw new Error(`README.md holds no single line that begins with \`${start}\``);
    return line;
}

/** Runs `command` to its end and returns its standard output, which no error text holds; an exit other than 0 throws. */
async function output(command: string[], cwd: string, env: Record<string, string>) {
    const child = Bun.spawn(command, {
        cwd,
        env,
        stdin: "ignore",
        stderr: "pipe",
        timeout: COMMAND_MS,
    });
    const [stdout, stderr] = await Promise.all([
        new Response(child.stdout).text(),
        new Response(child.stderr).text(),
    ]);
    if ((await child.exited) !== 0)
        throw new Error(
            `${command.join(" ")} ended with ${child.exitCode ?? child.signalCode}: ${stderr}`,
        );
    return stdout;
}

/** Seeds the case's memory through the seeding mode, sent again for up to `SEED_MS` while the store starts. */
function seed(host: PayloadHost, dataRoot: string, { put }: RoundTripCase) {
    writeFileSync(join(managedSubtreePath(dataRoot), "portable-seeding.marker"), "");
    const { workspace, category, summary, rationale, writer, lineage } = put;
    const memory = { category, summary, rationale, source_kind: writer, lineage };
    const send = () => {
        const sent = host.seed({ workspace, write: { put: { name: put.memory, memory } } });
        if (sent.status === 0)
            return JSON.parse(sent.stdout) as { object_id: string; revision: number };
        if (sent.stderr.includes("store_starting")) return undefined;
        throw new Error(`the memory was not seeded: exit ${sent.status}: ${sent.stderr}`);
    };
    return waitFor("the seeding", send, SEED_MS, () => host.hostLog());
}

/** Installs the harness, registers the tool server, runs the harness once, prints it and returns its two results. */
async function harnessAnswers(run: string, launcher: string, test: RoundTripCase) {
    const project = join(run, "project");
    mkdirSync(project);
    const env = {
        PATH: `${join(run, "prefix/bin")}:${process.env.PATH}`,
        HOME: run,
        TMPDIR: run,
        CLAUDE_CONFIG_DIR: join(run, "config"),
        CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC: "1",
    };
    const prefix = ["--prefix", join(run, "prefix")];
    await output(["npm", "install", "--global", ...prefix, HARNESS], project, env);
    console.log(`harness: ${(await output(["claude", "--version"], project, env)).trim()}`);

    const { gateway, expect, ...launch } = test.bind;
    const register = readmeLine("claude mcp add eidnara ")
        .replace("<data root>", `'${join(run, "data")}'`)
        .replace("<eidnara-host>", `'${launcher}'`)
        .replace("<bind>", JSON.stringify({ request_id: "launch", ...launch }));
    await output(["bash", "-c", register], project, env);

    const command = `${readmeLine("claude -p ")} --output-format stream-json --verbose`;
    const endpoint = new MockProvider();
    endpoint.addMatcher((body) => scriptedAnswer(body, test.find));
    const { baseURL } = await endpoint.start();
    const stream = await output(["bash", "-c", command], project, {
        ...env,
        ANTHROPIC_BASE_URL: baseURL,
        ANTHROPIC_API_KEY: FIXTURE_KEY,
    }).finally(() => endpoint.stop());

    const [first, ...events] = stream
        .trim()
        .split("\n")
        .map((line) => JSON.parse(line));
    const servers = (first.mcp_servers ?? []) as { name: string; status: string }[];
    console.log(`servers at the first event: ${JSON.stringify(servers)}`);
    if (servers.length !== 1 || servers[0]?.name !== "eidnara" || servers[0].status !== "connected")
        throw new Error("the first event does not read the one registered server as connected");
    const messages = events.flatMap(({ message }) => (message ? [message] : []));
    const calls = blocks(messages).filter(({ type }) => type === "tool_use");
    for (const { name, input } of calls) console.log(`call: ${name} ${JSON.stringify(input)}`);
    const served = calls.map(({ name }) => name).filter((name) => name !== "ToolSearch");
    if (!isDeepStrictEqual(served, [FIND, READ]))
        throw new Error(
            `the harness did not call each tool once: ${served}; the Find's result: ${resultOf(messages, "find")}`,
        );

    // The harness keeps each server's standard error, where the tool mode logs the revision a client opened with.
    const glob = new Bun.Glob(".cache/**/mcp-logs-eidnara/*.jsonl");
    const logs = [...glob.scanSync({ cwd: run, dot: true })];
    const log = logs.map((file) => readFileSync(join(run, file), "utf8")).join("");
    const revision = /\\"event\\":\\"initialize\\",\\"offered\\":\\"([\d-]+)\\"/.exec(log)?.[1];
    console.log(`protocol revision the harness opened with: ${revision ?? "none logged"}`);
    return { find: resultOf(messages, "find") ?? "", read: resultOf(messages, "read") ?? "" };
}

async function main(): Promise<boolean> {
    const payload = resolve(
        process.env[PAYLOAD_DIR_ENV] ?? join(REPO_ROOT, "packages/host-linux-x64-gnu"),
    );
    const client = join(REPO_ROOT, "target/debug/examples/reference_client");
    const missing = missingPayloadFiles(payload).map((file) => join(payload, file));
    if (!isExecutableFile(client)) missing.push(client);
    if (missing.length > 0) throw new Error(`build these first: ${missing.join(", ")}`);
    const launcher = join(payload, "payload/bin/eidnara-host");
    console.log(`build: payload manifest SHA-256 ${payloadManifestDigest(payload)}`);

    const test = roundTripCase();
    const run = mkdtempSync(join(realpathSync(tmpdir()), "eidnara-tools-"));
    const dataRoot = join(run, "data");
    mkdirSync(dataRoot, { mode: 0o700 });
    // A first Ctrl-C ends the running command, and that failure stops the daemon below. One between two commands is
    // passed over, and a second one ends the script with no cleanup.
    process.once("SIGINT", () => {});
    let host: PayloadHost | undefined;
    try {
        host = PayloadHost.start(dataRoot, payload);
        const { object_id, revision } = await seed(host, dataRoot, test);
        const expected = expectedAnswers(test, object_id, revision);
        const harness = await harnessAnswers(run, launcher, test);

        const line = [client, test.put.workspace, test.find.query, launcher, "gateway"];
        const lines = (await output(line, run, { XDG_DATA_HOME: dataRoot })).trim().split("\n");
        // The first line answers the Bind and holds the handle, so it is never printed.
        const [, find = "", read = ""] = lines;
        const reference = { find, read };

        for (const name of ["find", "read"] as const) {
            console.log(`${name}, expected:         ${JSON.stringify(expected[name])}`);
            console.log(`${name}, harness:          ${harness[name]}`);
            console.log(`${name}, reference client: ${reference[name]}`);
        }
        const verdict = checks(expected, harness, reference);
        for (const [check, held] of Object.entries(verdict))
            console.log(`${held ? "yes" : "NO"}: ${check}`);
        return Object.values(verdict).every(Boolean);
    } finally {
        // A daemon that did not stop keeps its data root: `stop` throws ahead of the removal.
        await host?.stop();
        rmSync(run, { recursive: true, force: true });
    }
}

if (import.meta.main) process.exit((await main()) ? 0 : 1);
