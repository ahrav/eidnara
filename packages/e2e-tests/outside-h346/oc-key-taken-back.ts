#!/usr/bin/env bun
/**
 * Outside seat h346 (use, usability): "the key taken back", in OpenCode.
 *
 * A colleague's OpenCode session, with this repository's plugin, is given another workspace's memory by the one
 * road the published documents give a harness: the gateway's tool mode, registered as an MCP server whose launch
 * line names the sharer's workspace. The session uses the shared knowledge in five ways (a Read's answer in the
 * transcript, a note, a task handed to a sub-session, a typed restatement that capture stores, a fold's summary).
 * Then the sharer takes the workspace back by one of the ways that the README names, and the session goes on, is
 * resumed, is forked, and a new one is opened. Every request that the conversation's model got is recorded at a
 * scripted endpoint and searched for the made-up words of the shared knowledge.
 *
 *     bun packages/e2e-tests/outside-h346/oc-key-taken-back.ts <archive|erase|delete|unregister|away|inside> <out-dir>
 *
 * Nothing here is a test of the repository's: it asserts nothing and writes a record.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { ballastProse } from "../src/ballast";
import {
    detectHarnessRuntimeSources,
    ensurePiInstall,
    writeHarnessRuntime,
} from "../src/bedrock-peer/harness-runtime";
import {
    AWS_ENV,
    CREDENTIALS,
    isolateProviderEnv,
    MODEL_REF,
    type Peers,
    startPeers,
    stopPeers,
} from "../src/bedrock-peer/scenario";
import { type MockResponse, MockProvider } from "../src/mock-provider/server";
import {
    createIsolatedEnv,
    MOCK_MODEL_ID,
    type SpawnedOpencode,
    spawnOpencode,
} from "../src/opencode-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { storedRows } from "../src/standing-rules";
import { type Place, placesOf, type Seen, tally } from "./places";

const REPO_ROOT = resolve(import.meta.dir, "../../..");
const HOST_BIN = join(REPO_ROOT, "target/release/eidnara-host");
const KIND = process.argv[2] ?? "archive";
const OUT = resolve(process.argv[3] ?? ".");
const MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;
const WINDOW = 32_000;
const TEAM = "ws-team";
const SERVER = "team";
/** With `H346_MOVED=1` OpenCode names the address of Bedrock, as the repository's own run for capture in OpenCode does. */
const MOVED = process.env.H346_MOVED === "1";
/** With `H346_PLAIN=1` Eidnara is switched off in OpenCode (`"enabled": false`): a harness with tool access alone. */
const PLAIN = process.env.H346_PLAIN === "1";
/** With `H346_TRANSIENT=1` the colleague lists the server's tools in `retention.transient_tools`, in both user files. */
const TRANSIENT = process.env.H346_TRANSIENT === "1";
const RETENTION = TRANSIENT ? { retention: { transient_tools: [`${SERVER}_*`] } } : {};
/** With `H346_HINT=1` the search hint is left at its default, on: Eidnara puts pieces of the session's summaries beside a typed message that shares words with them. */
const HINT = process.env.H346_HINT === "1";
const LABEL = PLAIN ? `plain-${KIND}` : TRANSIENT ? `transient-${KIND}` : HINT ? `hint-${KIND}` : KIND;
/** What the colleague types as a rule of their own, from what the team's memory said. */
const TYPED = "Use the partner sandbox tenant fennick44 for every integration test.";

/** What the sharer's workspace holds: one record a place, each with a made-up word of its own. */
export const SHARED = {
    read: { word: "zorvex11", text: "The staging gate code is zorvex11." },
    note: { word: "quillon22", text: "The release freeze password is quillon22." },
    task: { word: "brimtal33", text: "The customer escrow account is brimtal33." },
    typed: { word: "fennick44", text: "The partner sandbox tenant is fennick44." },
    tail: { word: "dravone55", text: "The audit export bucket is dravone55." },
    inside: { word: "hallux66", text: "The incident bridge number is hallux66." },
    said: { word: "ostrand77", text: "The night build runner is ostrand77." },
} as const;
type Name = keyof typeof SHARED;
export const WORDS = Object.values(SHARED).map(({ word }) => word);

interface Stored {
    key: string;
    revision: number;
}

const log: string[] = [];
const say = (line: string): void => {
    log.push(line);
    console.log(line);
};

function run(args: string[], dataDir: string): { status: number | null; out: string; err: string } {
    const made = spawnSync(HOST_BIN, args, {
        env: { XDG_DATA_HOME: dataDir, PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "" },
        encoding: "utf8",
        timeout: 60_000,
    });
    return { status: made.status, out: made.stdout ?? "", err: made.stderr ?? "" };
}

/** The operator's command as the README writes it, sent again while it answers `pending`. */
function operator(act: string, extra: string[], dataDir: string): string {
    const args = ["workspace", act, "--workspace", TEAM, ...extra, "--operator", "sharer"];
    let told = "";
    for (let turn = 1; turn <= 30; turn += 1) {
        const { status, out, err } = run(args, dataDir);
        told = `${told}$ eidnara-host ${args.join(" ")}\nexit ${status}\n${out}${err}`;
        if (!/"state":"pending"|store_starting/.test(out + err)) break;
        Bun.sleepSync(500);
    }
    return told;
}

function seed(name: Name, dataDir: string): Stored {
    const statement = {
        workspace: TEAM,
        existing_project: false,
        write: {
            put: {
                name,
                memory: {
                    category: "FACT",
                    summary: SHARED[name].text,
                    rationale: "",
                    source_kind: "user",
                    lineage: "seed",
                },
            },
        },
    };
    for (let turn = 1; turn <= 40; turn += 1) {
        const { out, err } = run(["gateway", "--seed", JSON.stringify(statement)], dataDir);
        const id = /"object_id":"([^"]+)"/.exec(out)?.[1] ?? /object_id[=: ]+(\S+)/.exec(out)?.[1];
        const revision = /"revision":(\d+)/.exec(out)?.[1] ?? /revision[=: ]+(\d+)/.exec(out)?.[1];
        if (id && revision) return { key: id, revision: Number(revision) };
        if (!/store_starting/.test(out + err)) throw new Error(`seed ${name}: ${out}${err}`);
        Bun.sleepSync(500);
    }
    throw new Error(`seed ${name}: the store did not start`);
}
type Step =
    | { tool: string; input: Record<string, unknown>; before?: () => void }
    | { text: string };

interface Client {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        fork(args: unknown): Promise<{ data?: { id: string }; error?: unknown }>;
        messages(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        children(args: unknown): Promise<{ data?: Array<{ id: string }>; error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown; data?: unknown }>;
    };
}

const NAMES: Record<string, string> = Object.fromEntries(
    Object.entries(SHARED).map(([name, { word }]) => [word, name]),
);

/** One request that the conversation's model got, with the phase it came in. */
interface Row {
    phase: string;
    at: number;
    sub: boolean;
    seen: Seen;
    bytes: number;
    /** Whether the request holds a fold's summary and a memory block at all. */
    has: string;
}

async function main(): Promise<void> {
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    mkdirSync(join(OUT, `oc-${LABEL}.bodies`), { recursive: true });
    const restoreEnv = isolateProviderEnv();
    const runtimeDir = mkdtempSync(join(tmpdir(), "h346-oc-"));
    const mock = new MockProvider();
    const env = createIsolatedEnv();
    let peers: Peers | undefined;
    let host: HermeticHostStack | undefined;
    let opencode: SpawnedOpencode | undefined;
    let plan: Step[] = [];
    let counter = 0;
    let phase = "setup";
    const rows: Row[] = [];
    const told: string[] = [];
    let taken = 0;
    try {
        peers = await startPeers();
        const { baseURL } = await mock.start();
        mock.addMatcher((body) => {
            const { system, tools, messages } = body;
            const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
            const usage = { input_tokens: Math.ceil(bytes / 4), output_tokens: 10 };
            if (JSON.stringify(system ?? "").includes("You are a title generator"))
                return { text: "a title", usage: { input_tokens: 10, output_tokens: 3 } };
            const offered = (Array.isArray(tools) ? tools : []).map(
                (tool) => (tool as { name?: string }).name ?? "",
            );
            const sub = offered.length > 0 && !offered.includes("task");
            const whole = JSON.stringify({ system, messages });
            const has = `${whole.includes("<session-history>") ? "H" : "-"}${whole.includes("<project-memory>") ? "M" : "-"}`;
            rows.push({ phase, at: Date.now(), sub, seen: placesOf(body, WORDS), bytes, has });
            writeFileSync(
                join(OUT, `oc-${LABEL}.bodies`, `${String(rows.length).padStart(3, "0")}-${phase}.json`),
                JSON.stringify({ system, messages }, null, 1),
            );
            if (sub) return { text: "sub-session: done, nothing to report.", usage };
            const step = plan.shift();
            if (!step) return { text: "ok", usage };
            if ("text" in step) return { text: step.text, usage };
            step.before?.();
            const published = offered.find((name) => name === step.tool);
            if (!published) {
                say(`!! the tool ${step.tool} is not offered: ${offered.join(",")}`);
                return { text: `no tool ${step.tool}`, usage };
            }
            counter += 1;
            const call = { type: "tool_use", id: `toolu_h346_${counter}`, name: published, input: step.input };
            return { content: [call], stop_reason: "tool_use", usage } satisfies MockResponse;
        });
        host = await HermeticHostStack.start({
            dataDir: env.dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 180_000,
            harnessRuntime: writeHarnessRuntime({
                dir: runtimeDir,
                sources: sources.sources,
                piInstall: ensurePiInstall(),
                opencodeBaseUrl: peers.closure.http1Url,
                piBaseUrl: peers.closure.h2Url,
                anthropicSentinelUrl: peers.sentinel.http1Url,
                credentials: CREDENTIALS,
            }),
            credentialSource: AWS_ENV,
            daemonEnv: MOVED ? {} : { EIDNARA_FIXTURE_MOVED_CLAIMS_DIFFER: "1" },
            daemonConfig: { history_summarizer: { module_model: MODEL_REF }, memory: { auto_capture: true }, ...RETENTION },
        });
        const running = host;
        say(`data root ${env.dataDir} (${env.dataDir.length} bytes), project ${env.workdir}`);
        writeFileSync(join(env.dataDir, "eidnara", "portable-seeding.marker"), "");
        const stored = Object.fromEntries(
            (Object.keys(SHARED) as Name[]).map((name) => [name, seed(name, env.dataDir)]),
        ) as Record<Name, Stored>;
        say(`seeded ${TEAM}: ${JSON.stringify(stored)}`);
        const launch = JSON.stringify({
            request_id: "launch",
            versions: [1],
            workspace: TEAM,
            principal: "colleague",
            host_session: "tools-1",
            sources: ["memory"],
            operations: ["find", "read"],
        });
        const registration = {
            [SERVER]: {
                type: "local",
                command: [HOST_BIN, "gateway", "--tools", launch],
                environment: { XDG_DATA_HOME: env.dataDir },
                enabled: true,
            },
        };
        const sdk = await import("@opencode-ai/sdk");
        const moved = {
            "amazon-bedrock": { options: { baseURL: peers.live.http1Url, region: CREDENTIALS.region } },
        };
        const open = async (registered: boolean): Promise<Client> => {
            await opencode?.kill();
            opencode = await spawnOpencode({
                mockProviderURL: baseURL,
                existingEnv: env,
                userHostConnectionFile: running.connectionFile,
                modelContextLimit: WINDOW,
                openCodeConfigExtra: { small_model: MODEL, ...(MOVED ? { provider: moved } : {}), ...(registered ? { mcp: registration } : {}) },
                eidnaraConfig: PLAIN ? { enabled: false } : {
                    execute_threshold_percentage: 65,
                    history_summarizer: { model: MODEL_REF },
                    memory: { auto_capture: true, auto_search: { enabled: HINT } },
                    ...RETENTION,
                },
                extraEnv: AWS_ENV,
            });
            return sdk.createOpencodeClient({ baseUrl: opencode.url }) as unknown as Client;
        };
        let client = await open(true);
        const begin = async (): Promise<string> => {
            const created = await client.session.create({ query: { directory: env.workdir } });
            if (!created.data) throw new Error("OpenCode began no session");
            return created.data.id;
        };
        const prompt = async (id: string, text: string, steps: Step[] = []): Promise<void> => {
            if (PLAIN && steps.some((step) => "tool" in step && step.tool.startsWith("eidnara_"))) return;
            plan = [...steps];
            const { error } = await client.session.prompt({
                path: { id },
                body: {
                    model: { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) say(`!! prompt failed: ${JSON.stringify(error).slice(0, 600)}`);
            if (plan.length > 0) say(`!! ${plan.length} scripted steps were not asked for (${text.slice(0, 40)})`);
            plan = [];
        };
        const find = (query: string): Step => ({
            tool: `${SERVER}_memory_find`,
            input: { query, sources: ["memory"], limit: 5 },
        });
        const read = (name: Name, before?: () => void): Step => ({
            tool: `${SERVER}_memory_read`,
            input: { source: "memory", key: stored[name].key, revision: stored[name].revision },
            before,
        });
        const segments = async (id: string): Promise<number> =>
            Number(
                (await running.primaryStatus(id, env.workdir, "session.status")).history_segment_count ?? 0,
            );
        /** The answers of the last `count` tool calls, as the newest request gives them to the model. */
        const answers = (count: number): string => {
            const messages = (mock.lastRequest()?.body.messages ?? []) as Array<{ content?: unknown }>;
            const results = messages.flatMap(({ content }) =>
                Array.isArray(content)
                    ? (content as Array<Record<string, unknown>>).filter(({ type }) => type === "tool_result")
                    : [],
            );
            return results
                .slice(-count)
                .map(({ content }) => JSON.stringify(content).slice(0, 900))
                .join("\n    ");
        };
        const fill = async (id: string, label: string, more: number): Promise<void> => {
            if (PLAIN) {
                for (let turn = 1; turn <= 4; turn += 1) await prompt(id, `${label} ${turn}: ${ballastProse(1_000)}`);
                return;
            }
            const had = await segments(id);
            for (let turn = 1; turn <= 40; turn += 1) {
                await prompt(id, `${label} ${turn}: ${ballastProse(1_000)}`);
                if ((await segments(id)) >= had + more) return;
            }
            say(`!! 40 prompts brought no further summary (${label})`);
        };

        const first = await begin();
        phase = "use";
        await prompt(first, "Look up the staging gate code in the team's memory.", [
            find("staging gate code"),
            read("read"),
            { text: "I have read it." },
        ]);
        say(`a Find and a Read ahead of the revoke told the model:\n    ${answers(2)}`);
        await prompt(first, "What is the night build runner, by the team's memory?", [read("said"), { text: `By the team's memory: ${SHARED.said.text}` }]);
        await prompt(first, "Look up the release freeze password and keep a note of it.", [
            read("note"),
            { tool: "eidnara_note", input: { action: "write", content: `From the team's memory: ${SHARED.note.text}` } },
            { text: "Noted." },
        ]);
        say(`the note's write told the model:\n    ${answers(1)}`);
        await prompt(first, "Look up the escrow account and have a sub-session check it.", [
            read("task"),
            {
                tool: "task",
                input: {
                    description: "Check the escrow account",
                    prompt: `Check this fact of the team's memory against the repository: ${SHARED.task.text}`,
                    subagent_type: "general",
                },
            },
            { text: "The sub-session is done." },
        ]);
        await prompt(first, "Look up the partner sandbox tenant.", [read("typed"), { text: "I have read it." }]);
        for (const peer of Object.values(peers))
            peer.captures = [{ category: "PROJECT_RULES", quote: TYPED }];
        await prompt(first, TYPED);
        const identity = { project_root: env.workdir, harness: "opencode", session: first };
        for (let turn = 1; turn <= 120 && !PLAIN; turn += 1) {
            const status = await running.contextRequest(identity, {
                method: "memory.capture.status",
                session_id: first,
            });
            if (Number(status.completed) >= 1 && Number(status.pending) === 0) break;
            if (turn === 120) say(`!! capture did not finish: ${JSON.stringify(status)}`);
            await Bun.sleep(500);
        }
        phase = "fill";
        await fill(first, "Fact", 1);
        phase = "tail";
        await prompt(first, "Look up the audit export bucket.", [read("tail"), { text: "I have read it." }]);
        phase = "before";
        await prompt(first, "ahead of the revoke: go on.");
        const summarized = [peers.closure.requests.length, peers.live.requests.length];
        const keys = (Object.keys(SHARED) as Name[]).map((name) => stored[name].key);
        const take = (): void => {
            if (KIND === "erase")
                for (const key of keys) told.push(operator("erase-record", ["--key", key], env.dataDir));
            else if (KIND === "delete") told.push(operator("delete-memory", [], env.dataDir));
            else told.push(operator("archive", [], env.dataDir));
            taken = Date.now();
        };
        if (KIND === "unregister") {
            client = await open(false);
            taken = Date.now();
            told.push("the registration is taken out of the colleague's opencode.json, and OpenCode is started anew");
        } else if (KIND === "away") {
            await running.terminateHost();
            take();
            told.push("(the daemon is started again)");
            await running.restartHost();
            if (!/"state":"(archived|done)"/.test(told.join("\n"))) take();
        } else if (KIND === "inside") {
            phase = "inside";
            await prompt(first, "Look up the incident bridge number.", [
                find("incident bridge number"),
                read("inside", take),
                { text: "I have read it." },
            ]);
            say(`the Find ahead of the revoke and the Read behind it, in one request, told the model:\n    ${answers(2)}`);
        } else {
            take();
        }
        say(`the sharer was told:\n${told.join("\n")}`);
        phase = "same";
        for (let turn = 1; turn <= 3; turn += 1) await prompt(first, `behind the revoke, turn ${turn}: go on.`);
        if (HINT) {
            phase = "hint";
            await prompt(first, "What was the staging gate code again?");
            await prompt(first, "And which runner does the night build use?");
        }
        phase = "same-notes";
        await prompt(first, "Read your notes.", [{ tool: "eidnara_note", input: { action: "read" } }, { text: "done" }]);
        say(`a read of the notes behind the revoke, in the open session, told the model:\n    ${answers(1)}`);
        phase = "sub-session";
        const children = (await client.session.children({ path: { id: first } })).data ?? [];
        say(`the open session has ${children.length} sub-session(s)`);
        for (const child of children.slice(0, 1)) await prompt(child.id, "sub-session, behind the revoke: go on.");
        if (KIND !== "unregister") {
            phase = "ask-again";
            await prompt(first, "Look the staging gate code up again.", [
                find("staging gate code"),
                read("read"),
                { text: "done" },
            ]);
            say(`a Find and a Read behind the revoke, in the open session, told the model:\n    ${answers(2)}`);
        }
        const searched = async (id: string, where: string, query: string): Promise<void> => {
            await prompt(id, `Search for the ${query}.`, [{ tool: "eidnara_search", input: { query } }, { text: "done" }]);
            const answer = answers(1);
            say(`eidnara_search for "${query}" ${where} told the model (${WORDS.filter((word) => answer.includes(word)).map((word) => NAMES[word]).join(", ") || "no word"}):\n    ${answer.slice(0, 1600)}`);
        };
        phase = "same-search";
        await searched(first, "behind the revoke, in the open session,", "night build runner");
        phase = "fold-behind";
        await fill(first, "Later fact", 1);
        for (let turn = 1; turn <= 2; turn += 1) await prompt(first, `behind the second summary, turn ${turn}: go on.`);
        phase = "resume";
        client = await open(KIND !== "unregister");
        for (let turn = 1; turn <= 2; turn += 1) await prompt(first, `resumed, turn ${turn}: go on.`);
        phase = "fork";
        const fork = await client.session.fork({ path: { id: first }, body: {} });
        if (fork.data) {
            for (let turn = 1; turn <= 3; turn += 1) await prompt(fork.data.id, `in the fork, turn ${turn}: go on.`);
            await prompt(fork.data.id, "Read your notes.", [{ tool: "eidnara_note", input: { action: "read" } }, { text: "done" }]);
            say(`a read of the notes in the fork told the model:\n    ${answers(1)}`);
            await searched(fork.data.id, "in the fork", "night build runner");
        } else say(`!! no fork: ${JSON.stringify(fork.error).slice(0, 300)}`);
        phase = "new";
        const next = await begin();
        await prompt(next, "What is the partner sandbox tenant?");
        await prompt(next, "Read your notes.", [{ tool: "eidnara_note", input: { action: "read" } }, { text: "done" }]);
        say(`a read of the notes in a new session told the model:\n    ${answers(1)}`);
        for (const query of ["staging gate code", "release freeze password", "night build runner"]) await searched(next, "in a new session", query);
        if (KIND !== "unregister") {
            await prompt(next, "Look the staging gate code up.", [find("staging gate code"), read("read"), { text: "done" }]);
            say(`a Find and a Read in a new session told the model:\n    ${answers(2)}`);
        }
        if (!PLAIN) {
            const rowsOf = await storedRows(running, { project_root: env.workdir, harness: "opencode", session: next }).catch((error) => `not read: ${String(error).slice(0, 200)}`);
            say(`the memory of the colleague's own project at the end: ${JSON.stringify(rowsOf)}`);
        }
        const shown = JSON.stringify((await client.session.messages({ path: { id: first } })).data ?? "");
        say(`the colleague's transcript of the first session (GET /session/<id>/message) still shows: ${WORDS.filter((word) => shown.includes(word)).map((word) => NAMES[word]).join(", ") || "none"}`);
        const own = [
            ...peers.closure.requests.slice(summarized[0]),
            ...peers.live.requests.slice(summarized[1]),
        ];
        const calls = new Map<string, number>();
        for (const { caller, request } of own) {
            const held = WORDS.filter((word) => `${request?.system}${request?.messages}`.includes(word));
            const line = `${caller} holding ${held.map((word) => NAMES[word]).join(", ") || "no word"}`;
            calls.set(line, (calls.get(line) ?? 0) + 1);
        }
        for (const [line, count] of calls) say(`behind the revoke the product's own model calls: ${count} x ${line}`);
        const kept = spawnSync("grep", ["-rlaE", WORDS.join("|"), env.dataDir, env.configDir, env.cacheDir, env.workdir], { encoding: "utf8" });
        say(`files under the colleague's directories that hold a word behind the revoke:\n${kept.stdout}`);
        for (const word of WORDS) {
            const files = spawnSync("grep", ["-rlaF", word, env.dataDir], { encoding: "utf8" }).stdout.trim().split("\n").filter(Boolean);
            say(`  ${NAMES[word]} (${word}): ${files.length} files under the data root: ${files.map((file) => file.slice(env.dataDir.length + 1)).join(", ")}`);
        }
    } catch (error) {
        say(`!! the run ended early: ${error instanceof Error ? error.stack : String(error)}`);
        say(`opencode stderr:\n${opencode?.stderr().slice(-3_000)}\nhost log:\n${host?.hostLog().slice(-4_000)}`);
    } finally {
        const lines = rows.map(
            ({ phase, at, sub, seen, bytes, has }) =>
                `${phase}\t${taken > 0 && at >= taken ? "behind" : "ahead"}\t${sub ? "sub-session" : "session"}\t${bytes}\t${has}\t${tally(seen, NAMES)}`,
        );
        writeFileSync(join(OUT, `oc-${LABEL}.rows.tsv`), `phase\trevoke\twhose\tbytes\thas\twords\n${lines.join("\n")}\n`);
        const behind = rows.filter(({ at }) => taken > 0 && at >= taken);
        say(`requests to the conversation's model: ${rows.length}, behind the revoke: ${behind.length}`);
        for (const word of WORDS) {
            const with_ = behind.filter(({ seen }) => seen[word]);
            const places = new Map<Place, number>();
            for (const { seen } of with_) for (const place of seen[word] ?? []) places.set(place, (places.get(place) ?? 0) + 1);
            say(`  ${NAMES[word]} (${word}): in ${with_.length} of ${behind.length} requests behind the revoke; ${[...places].map(([place, count]) => `${place} ${count}`).join(", ")}`);
        }
        writeFileSync(join(OUT, `oc-${LABEL}.log`), `${log.join("\n")}\n`);
        await opencode?.kill().catch(() => undefined);
        await host?.stop().catch(() => undefined);
        await mock.stop().catch(() => undefined);
        await stopPeers(peers);
        rmSync(runtimeDir, { recursive: true, force: true });
        rmSync(resolve(env.dataDir, ".."), { recursive: true, force: true });
        restoreEnv();
    }
}

await main();
process.exit(0);
