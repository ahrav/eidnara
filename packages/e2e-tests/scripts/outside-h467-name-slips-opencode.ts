#!/usr/bin/env bun
/**
 * Outside seat h467 (use, ergonomics; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. "The name that did not take", in OpenCode: the forms of `outside-h467-name-slips.ts` that a Pi
 * session took in silence or refused, each with a server of its own, started over the files that the slip left.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H467_OUT=<file> [H467_ONLY=id,id] bun scripts/outside-h467-name-slips-opencode.ts
 */

import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { type BedrockProduct, startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    openCodeChildEnv,
    type SpawnOptions,
    spawnOpencode,
    userEidnaraConfigPath,
    writeConfigs,
} from "../src/opencode-runner/spawn";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor, scriptedCaptures } from "../src/standing-rules";
import { isolate } from "./pair-memory";

const OUT = process.env.H467_OUT ?? "h467-name-slips-opencode.md";
const TABLE = `${OUT}.tsv`;
const ONLY = (process.env.H467_ONLY ?? "").split(",").filter(Boolean);
const REPO = realpathSync(join(import.meta.dir, "..", "..", ".."));
const MEANT = "mirel";
const SECOND = "bren";

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);
const cut = (text: string, at = 260): string => text.replace(/\s+/g, " ").trim().slice(0, at);

interface Ctx {
    readonly env: IsolatedEnv;
    readonly home: string;
    readonly project: string;
    readonly base: Record<string, unknown>;
    readonly userFile: string;
}

interface Form {
    readonly id: string;
    readonly what: string;
    readonly user?: (ctx: Ctx) => string;
    readonly files?: (ctx: Ctx) => void;
    readonly env?: Record<string, string>;
    readonly lookAs?: readonly string[];
    readonly secondWrites?: string;
}

const withKey = (ctx: Ctx, extra: Record<string, unknown>): string =>
    JSON.stringify({ ...ctx.base, ...extra }, null, 2);

const FORMS: readonly Form[] = [
    {
        id: "ok",
        what: 'control: "principal": "mirel" in the user file',
        user: (c) => withKey(c, { principal: MEANT }),
    },
    { id: "none", what: "control: no name written anywhere" },
    {
        id: "project-file",
        what: 'the key in the project\'s .eidnara/eidnara.jsonc: {"principal": "mirel"}',
        files: (c) => {
            mkdirSync(join(c.project, ".eidnara"), { recursive: true });
            writeFileSync(
                join(c.project, ".eidnara", "eidnara.jsonc"),
                JSON.stringify({ principal: MEANT }, null, 2),
            );
        },
    },
    {
        id: "json-beside-jsonc",
        what: "the key in eidnara/eidnara.json while an eidnara.jsonc with no name stands beside it",
        files: (c) =>
            writeFileSync(
                join(dirname(c.userFile), "eidnara.json"),
                withKey(c, { principal: MEANT }),
            ),
    },
    {
        id: "home-config",
        what: "the key in $HOME/.config/eidnara/eidnara.jsonc while XDG_CONFIG_HOME names another directory, whose file has no name",
        files: (c) => {
            mkdirSync(join(c.home, ".config", "eidnara"), { recursive: true });
            writeFileSync(
                join(c.home, ".config", "eidnara", "eidnara.jsonc"),
                withKey(c, { principal: MEANT }),
            );
        },
    },
    { id: "number", what: '"principal": 7', user: (c) => withKey(c, { principal: 7 }) },
    { id: "misspelled", what: '"pricipal": "mirel"', user: (c) => withKey(c, { pricipal: MEANT }) },
    {
        id: "env-unset",
        what: '"principal": "{env:H467_NAME}", the variable unset',
        user: (c) => withKey(c, { principal: "{env:H467_NAME}" }),
    },
    {
        id: "env-upper",
        what: '"principal": "{ENV:H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)',
        user: (c) => withKey(c, { principal: "{ENV:H467_NAME}" }),
        env: { H467_NAME: MEANT },
        lookAs: ["{ENV:H467_NAME}"],
        secondWrites: "{ENV:H467_NAME}",
    },
    {
        id: "dollar-brace",
        what: '"principal": "${H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)',
        user: (c) => withKey(c, { principal: "${H467_NAME}" }),
        env: { H467_NAME: MEANT },
        lookAs: ["${H467_NAME}"],
        secondWrites: "${H467_NAME}",
    },
];
const WALKED = FORMS.filter(({ id }) => ONLY.length === 0 || ONLY.includes(id));
const markerOf = (id: string): string =>
    `zr${String(FORMS.findIndex((form) => form.id === id) + 11)}mk`;
const sentenceFor = (id: string): string =>
    `Answer me in short plain sentences without emoji, marked ${markerOf(id)}.`;

interface Client {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{ type: string; properties?: Record<string, unknown> }>;
        }>;
    };
}

interface World {
    readonly product: BedrockProduct;
    readonly host: HermeticHostStack;
    readonly hostRoot: string;
}

const options = (
    world: World,
    env: IsolatedEnv,
    extraEnv: Record<string, string>,
    principal?: string,
): SpawnOptions => ({
    mockProviderURL: world.product.peers.sentinel.http1Url,
    existingEnv: env,
    userHostConnectionFile: world.host.connectionFile,
    bedrock: {
        baseURL: world.product.peers.live.http1Url,
        region: CREDENTIALS.region,
        model: MODEL,
        anthropicSentinelURL: world.product.peers.sentinel.http1Url,
    },
    eidnaraConfig: {
        ...(principal === undefined ? {} : { principal }),
        history_summarizer: { model: MODEL_REF },
        memory: { auto_capture: true, auto_search: { enabled: false } },
    },
    extraEnv,
});

const homeEnv = (
    env: IsolatedEnv,
    project: string,
    more: Record<string, string> = {},
): Record<string, string> => {
    const home = dirname(env.dataDir);
    return {
        ...AWS_ENV,
        PWD: project,
        HOME: home,
        OPENCODE_TEST_HOME: home,
        XDG_STATE_HOME: join(home, "state"),
        EIDNARA_LOG_PATH: join(home, "plugin.log"),
        ...more,
    };
};

/** One server of OpenCode with a session in it, and every toast since the server answered. */
async function serve(spawned: Awaited<ReturnType<typeof spawnOpencode>>, project: string) {
    const { createOpencodeClient } = await import("@opencode-ai/sdk");
    const client = createOpencodeClient({ baseUrl: spawned.url }) as unknown as Client;
    const told: string[] = [];
    const ended = new AbortController();
    const events = await client.event.subscribe({
        query: { directory: project },
        signal: ended.signal,
    });
    void (async () => {
        for await (const { type, properties } of events.stream)
            if (type === "tui.toast.show")
                told.push(
                    `[toast ${String(properties?.variant ?? "")}] ${String(properties?.title ?? "")}: ${String(properties?.message ?? "")}`,
                );
    })().catch(() => undefined);
    const { data } = await client.session.create({
        query: { directory: project },
        signal: AbortSignal.timeout(60_000),
    });
    if (!data) throw new Error(`OpenCode began no session\n${spawned.stderr().slice(-2_000)}`);
    const id = data.id;
    return {
        id,
        told,
        async command(line: string): Promise<string> {
            const [name = "", ...rest] = line.replace(/^\//, "").split(" ");
            const { error } = await client.session
                .command({
                    path: { id },
                    query: { directory: project },
                    body: { command: name, arguments: rest.join(" "), model: MODEL_REF },
                    signal: AbortSignal.timeout(60_000),
                })
                .catch((thrown) => ({
                    error: `(the call threw: ${String(thrown).slice(0, 300)})`,
                }));
            return typeof error === "string" ? error : JSON.stringify(error);
        },
        async prompt(text: string): Promise<string> {
            const { error } = await client.session.prompt({
                path: { id },
                query: { directory: project },
                signal: AbortSignal.timeout(180_000),
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                },
            });
            return error ? `prompt failed: ${JSON.stringify(error).slice(0, 600)}` : "";
        },
        async end(): Promise<void> {
            ended.abort();
            await spawned.kill().catch(() => undefined);
        },
    };
}

let probes = 0;
async function rowsAs(
    host: HermeticHostStack,
    project: string,
    principal: string | undefined,
): Promise<string[]> {
    probes += 1;
    const identity = {
        project_root: project,
        harness: "opencode",
        session: `h467-probe-${probes}`,
        ...(principal ? { principal } : {}),
    };
    try {
        const read = await host.contextRequest(identity, {
            method: "kernel.read",
            session_id: identity.session,
            project_root: project,
            surface: "explicit_search",
            gated: false,
        });
        if (!Array.isArray(read.rows))
            return [`(not read: ${JSON.stringify(read.state ?? read).slice(0, 300)})`];
        const rows = read.rows as {
            object?: { domain_id?: unknown; object_id: string };
            visibility?: unknown;
            decision?: {
                payload?: { summary?: unknown; author?: unknown; applies_to?: unknown };
            } | null;
        }[];
        return rows
            .filter(
                ({ object, decision }) =>
                    object?.domain_id === "memory" &&
                    typeof decision?.payload?.summary === "string",
            )
            .map(
                ({ object, visibility, decision }) =>
                    `${String(object?.object_id).slice(0, 12)} ${String(visibility)} author=${JSON.stringify(decision?.payload?.author ?? null)} applies_to=${JSON.stringify(decision?.payload?.applies_to ?? null)} ${String(decision?.payload?.summary)}`,
            );
    } catch (error) {
        return [`(refused: ${String(error).slice(0, 300)})`];
    }
}

async function walk(form: Form, world: World): Promise<void> {
    const { product, host, hostRoot } = world;
    const mark = markerOf(form.id);
    const sentence = sentenceFor(form.id);
    out(`\n# Form ${form.id}: ${form.what}\n`);
    console.log(`== ${form.id}`);
    const project = join(hostRoot, `p-${form.id}`);
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    await awaitStore(host, project);
    const env: IsolatedEnv = { ...createIsolatedEnv(), workdir: project };
    const home = dirname(env.dataDir);
    const extraEnv = homeEnv(env, project, form.env);
    const spawnOptions = options(world, env, extraEnv);
    writeConfigs(env, spawnOptions.mockProviderURL, spawnOptions);
    const userFile = userEidnaraConfigPath(env);
    const ctx: Ctx = {
        env,
        home,
        project,
        base: JSON.parse(readFileSync(userFile, "utf8")),
        userFile,
    };
    if (form.user) writeFileSync(userFile, form.user(ctx));
    form.files?.(ctx);
    const log = join(home, "plugin.log");
    const logLines = (): string =>
        existsSync(log)
            ? readFileSync(log, "utf8")
                  .split("\n")
                  .filter((line) =>
                      /principal|\[config\]|Ignoring|Eidnara is off|name /i.test(line),
                  )
                  .slice(0, 10)
                  .join("\n")
                  .slice(0, 4_000) || "(no such line)"
            : "(no log file)";

    const row: string[] = [form.id];
    let server: Awaited<ReturnType<typeof serve>> | undefined;
    try {
        const spawned = await spawnOpencode({ ...spawnOptions, keepsConfigs: true });
        server = await serve(spawned, project).catch(async (error) => {
            await spawned.kill().catch(() => undefined);
            throw error;
        });
        await Bun.sleep(5_000);
        verbatim(
            "toasts at the start, before anything is typed",
            server.told.join("\n---\n") || "(none)",
        );
        row.push(cut(server.told.join(" | "), 500) || "(none)");
        const status = await server.command("/eidnara-status");
        verbatim("/eidnara-status", status);
        row.push(
            cut(
                status
                    .split(/\\n|\n/)
                    .filter((line) => /Name:|principal|Eidnara is off|disabled/i.test(line))
                    .join(" / "),
                400,
            ) || "(no line on a name)",
        );
        const list = await server.command("/eidnara-memory-mark list");
        verbatim("/eidnara-memory-mark list", list);
        const before = server.told.length;
        const failed = await server.prompt(sentence);
        const [request] = requestsFor(product.peers.live, sentence).slice(-1);
        verbatim(
            "typed the sentence",
            `${sentence}\n${failed}\ntoasts while it was typed and answered: ${server.told.slice(before).join("\n---\n") || "(none)"}\nblock of its request: ${request ? memoryBlock(request) || "(no block)" : "(no request reached the model)"}`,
        );
        row.push(cut(server.told.slice(before).join(" | ")) || "(none)");
        const statuses: string[] = [];
        const deadline = Date.now() + (/Name:/.test(status) ? 45_000 : 6_000);
        for (;;) {
            statuses.length = 0;
            let isRead = false;
            for (const principal of [undefined, MEANT, ...(form.lookAs ?? [])]) {
                const identity = {
                    project_root: project,
                    harness: "opencode",
                    session: server.id,
                    ...(principal ? { principal } : {}),
                };
                const queue = await host
                    .contextRequest(identity, {
                        method: "memory.capture.status",
                        session_id: server.id,
                    })
                    .catch((error) => ({ refused: String(error).slice(0, 160) }));
                statuses.push(`as ${principal ?? "no name"}: ${JSON.stringify(queue)}`);
                if (
                    (queue as { pending?: number }).pending === 0 &&
                    Number((queue as { completed?: number }).completed) >= 1
                )
                    isRead = true;
            }
            if (isRead || Date.now() > deadline) break;
            await Bun.sleep(500);
        }
        await Bun.sleep(1_500);
        verbatim("the capture queue of the session, asked under each name", statuses.join("\n"));
        const listBehind = await server.command("/eidnara-memory-mark list");
        verbatim("/eidnara-memory-mark list, behind the sentence", listBehind);
        row.push(cut(listBehind, 300));
    } catch (error) {
        out(
            `\nERROR in the person's session: ${String(error instanceof Error ? error.stack : error).slice(0, 3_000)}\n`,
        );
        row.push(`ERROR ${cut(String(error), 200)}`);
    } finally {
        await server?.end();
    }
    verbatim("the plugin's log, its lines on a name or the configuration", logLines());
    const doctor = Bun.spawnSync(
        ["bun", join(REPO, "packages/cli/src/index.ts"), "doctor", "--harness", "opencode"],
        {
            cwd: project,
            env: { ...openCodeChildEnv(env, { fixtureKey: true, extraEnv }), NO_COLOR: "1" },
            timeout: 60_000,
        },
    );
    const doctorText = Bun.stripANSI(
        `${doctor.stdout.toString()}\n--- standard error ---\n${doctor.stderr.toString()}\n--- exit ${doctor.exitCode}`,
    );
    verbatim(
        "eidnara doctor --harness opencode, run in the person's shell",
        doctorText.slice(0, 7_000),
    );
    row.push(
        cut(
            doctorText
                .split("\n")
                .filter((line) => /principal|Name:|WARN|FAIL/i.test(line))
                .join(" / "),
            400,
        ) || `(no such line; exit ${doctor.exitCode})`,
    );

    const stores: string[] = [];
    const seen = new Map<string, number>();
    for (const principal of [undefined, MEANT, SECOND, ...(form.lookAs ?? [])]) {
        const lines = await rowsAs(host, project, principal);
        const hits = lines.filter((line) => line.includes(mark));
        seen.set(principal ?? "", hits.length);
        stores.push(
            `a route of ${principal === undefined ? "no name" : JSON.stringify(principal)} reads ${lines.length} row(s), ${hits.length} with ${mark}: ${hits.join(" | ") || lines.slice(0, 2).join(" | ") || "(nothing)"}`,
        );
    }
    verbatim("the store, read under each name", stores.join("\n"));
    row.push([...seen].map(([name, count]) => `${name === "" ? "none" : name}=${count}`).join(" "));
    if ((seen.get(SECOND) ?? 0) > 0 || form.secondWrites) {
        const block = await given(
            world,
            project,
            mark,
            form.secondWrites ?? SECOND,
            form.secondWrites ? { H467_NAME: SECOND } : {},
            `What is left to do here? (${form.id}, second person)`,
        );
        verbatim(
            `the second person's new session (her file: "principal": ${JSON.stringify(form.secondWrites ?? SECOND)}), its first request`,
            block,
        );
        row.push(cut(block, 220));
    } else {
        out(
            "The second person's session was not opened: a route of her name reads 0 rows with the marker.\n",
        );
        row.push("0 (not opened)");
    }
    appendFileSync(TABLE, `${row.join("\t")}\n`);
}

/** What a new session of a second person, whose file says `written`, is given in its first request. */
async function given(
    world: World,
    project: string,
    mark: string,
    written: string,
    more: Record<string, string>,
    question: string,
): Promise<string> {
    const env: IsolatedEnv = { ...createIsolatedEnv(), workdir: project };
    let server: Awaited<ReturnType<typeof serve>> | undefined;
    try {
        const spawned = await spawnOpencode(
            options(world, env, homeEnv(env, project, more), written),
        );
        server = await serve(spawned, project).catch(async (error) => {
            await spawned.kill().catch(() => undefined);
            throw error;
        });
        await Bun.sleep(2_000);
        const failed = await server.prompt(question);
        const [request] = requestsFor(world.product.peers.live, question).slice(-1);
        const block = request ? memoryBlock(request) : "";
        const lines = block.split("\n").filter((line) => line.includes(mark));
        return `${failed}${lines.length} line(s) with ${mark}: ${lines.join(" | ") || "(none)"}\n(block of ${block.length} bytes${request ? "" : "; no request reached the model"})`;
    } catch (error) {
        return `ERROR ${String(error).slice(0, 600)}`;
    } finally {
        await server?.end();
    }
}

async function main(): Promise<void> {
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const own = noteFixtureRoot(realpathSync(mkdtempSync(join(process.env.TMPDIR, "os-"))));
    process.env.TMPDIR = own;
    for (const key of Object.keys(process.env)) if (key.startsWith("GIT_")) delete process.env[key];
    const sources = detectHarnessRuntimeSources();
    if (!sources.ok) throw new Error(sources.reason);
    ensurePiInstall();
    isolate(own);
    delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    writeFileSync(
        OUT,
        `# h467: the name that did not take, OpenCode, ${new Date().toISOString()}\n`,
    );
    if (!existsSync(TABLE))
        writeFileSync(
            TABLE,
            "form\ttoasts at the start\t/eidnara-status on a name\ttoasts at the sentence\tthe list, behind\tdoctor\tstore rows with the marker\tsecond person's block\n",
        );
    const product = await startBedrockProduct();
    const captures = scriptedCaptures(
        FORMS.map(({ id }) => ({
            typed: sentenceFor(id),
            quote: sentenceFor(id),
            stated: sentenceFor(id),
        })),
    );
    product.peers.live.says = (caller, { lastUser }) =>
        caller === "memory_capture" ? captureAnswer(lastUser, captures) : undefined;
    const hostRoot = join(own, "d");
    mkdirSync(hostRoot);
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const host = await product.startHost(dataDir, resolve(await buildDirectHostFixture()));
    try {
        for (const form of WALKED) {
            await walk(form, { product, host, hostRoot }).catch((error) => {
                out(
                    `\nERROR in form ${form.id}: ${String(error instanceof Error ? error.stack : error).slice(0, 4_000)}\n`,
                );
                appendFileSync(TABLE, `${form.id}\tERROR ${cut(String(error), 300)}\n`);
            });
        }
        out("\n# done\n");
    } finally {
        await host.stop().catch(() => undefined);
        await product.stop().catch(() => undefined);
    }
}

await main();
process.exit(0);
