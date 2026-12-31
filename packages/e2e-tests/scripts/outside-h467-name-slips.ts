#!/usr/bin/env bun
/**
 * Outside seat h467 (use, ergonomics; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. "The name that did not take": each form is one ordinary slip in writing `principal`, the one
 * switch between "kept for you alone" and "the project's". For each form a person (meant name: mirel) starts Pi in a
 * project of its own, reads `/eidnara-status` and the list, types one marked sentence about herself, and the script
 * then reads where the sentence stands and what a second person (bren, named correctly) and a session with no name
 * are given.
 *
 *     cd packages/e2e-tests && TMPDIR=<short dir> H467_OUT=<file> [H467_ONLY=id,id] bun scripts/outside-h467-name-slips.ts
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
import { dirname, join } from "node:path";
import { captureAnswer } from "../src/bedrock-peer/answers";
import { startBedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, MODEL, MODEL_REF, type Peers } from "../src/bedrock-peer/scenario";
import { userEidnaraConfigPath } from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import {
    childEnv,
    createPiIsolatedEnv,
    PI_CLI,
    type PiIsolatedEnv,
    type PiRunnerOptions,
    writeConfigs,
} from "../src/pi-runner/spawn";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, type HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor, scriptedCaptures } from "../src/standing-rules";

const OUT = process.env.H467_OUT ?? join(tmpdir(), "h467-name-slips.md");
const TABLE = `${OUT}.tsv`;
const ONLY = (process.env.H467_ONLY ?? "").split(",").filter(Boolean);
const REPO = realpathSync(join(import.meta.dir, "..", "..", ".."));
const MEANT = "mirel";
const SECOND = "bren";

const out = (text: string): void => appendFileSync(OUT, `${text}\n`);
const verbatim = (label: string, text: string): void =>
    out(`**${label}**\n\n~~~text\n${text}\n~~~\n`);

interface Ctx {
    readonly env: PiIsolatedEnv;
    readonly project: string;
    /** The user's file as the rig wrote it, with no name. */
    readonly base: Record<string, unknown>;
    readonly userFile: string;
}

interface Form {
    readonly id: string;
    /** What the person did, in one line. */
    readonly what: string;
    /** The text of the user's file; the rig's own, with no name, where absent. */
    readonly user?: (ctx: Ctx) => string;
    /** Further files that the slip writes. */
    readonly files?: (ctx: Ctx) => void;
    /** What the person's shell has beside. */
    readonly env?: (ctx: Ctx) => Record<string, string>;
    /** Names under which the script looks for the sentence beside mirel, bren and none. */
    readonly lookAs?: readonly string[];
    /** The second person's `principal` as written in her own file, where she makes the same slip. */
    readonly secondWrites?: string;
}

const withKey = (ctx: Ctx, extra: Record<string, unknown>): string =>
    JSON.stringify({ ...ctx.base, ...extra }, null, 2);
const nameFile = (ctx: Ctx): string => join(ctx.env.baseDir, "name.txt");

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
        id: "under-memory",
        what: 'the key under "memory": {"memory": {"principal": "mirel"}}',
        user: (c) => withKey(c, { memory: { ...(c.base.memory as object), principal: MEANT } }),
    },
    { id: "misspelled", what: '"pricipal": "mirel"', user: (c) => withKey(c, { pricipal: MEANT }) },
    { id: "capital", what: '"Principal": "mirel"', user: (c) => withKey(c, { Principal: MEANT }) },
    { id: "word-user", what: '"user": "mirel"', user: (c) => withKey(c, { user: MEANT }) },
    { id: "word-name", what: '"name": "mirel"', user: (c) => withKey(c, { name: MEANT }) },
];
const FORMS_2: readonly Form[] = [
    { id: "number", what: '"principal": 7', user: (c) => withKey(c, { principal: 7 }) },
    { id: "null", what: '"principal": null', user: (c) => withKey(c, { principal: null }) },
    { id: "empty", what: '"principal": ""', user: (c) => withKey(c, { principal: "" }) },
    { id: "list", what: '"principal": ["mirel"]', user: (c) => withKey(c, { principal: [MEANT] }) },
    {
        id: "object",
        what: '"principal": {"name": "mirel"}',
        user: (c) => withKey(c, { principal: { name: MEANT } }),
    },
    {
        id: "too-long",
        what: '"principal": a name of 257 bytes',
        user: (c) => withKey(c, { principal: "m".repeat(257) }),
        lookAs: ["m".repeat(257), "m".repeat(256)],
    },
    {
        id: "env-unset",
        what: '"principal": "{env:H467_NAME}", the variable unset',
        user: (c) => withKey(c, { principal: "{env:H467_NAME}" }),
        lookAs: ["{env:H467_NAME}"],
    },
    {
        id: "env-empty",
        what: '"principal": "{env:H467_NAME}", the variable set and empty',
        user: (c) => withKey(c, { principal: "{env:H467_NAME}" }),
        env: () => ({ H467_NAME: "" }),
        lookAs: ["{env:H467_NAME}"],
    },
    {
        id: "env-space",
        what: '"principal": "{env:H467_NAME}", the variable two spaces',
        user: (c) => withKey(c, { principal: "{env:H467_NAME}" }),
        env: () => ({ H467_NAME: "  " }),
        lookAs: ["  ", "{env:H467_NAME}"],
    },
    {
        id: "file-missing",
        what: '"principal": "{file:<home>/name.txt}", no such file',
        user: (c) => withKey(c, { principal: `{file:${nameFile(c)}}` }),
        lookAs: ["{file:name.txt}"],
    },
    {
        id: "file-empty",
        what: '"principal": "{file:<home>/name.txt}", the file of 0 bytes',
        user: (c) => withKey(c, { principal: `{file:${nameFile(c)}}` }),
        files: (c) => writeFileSync(nameFile(c), ""),
    },
    {
        id: "file-space",
        what: '"principal": "{file:<home>/name.txt}", the file one line feed',
        user: (c) => withKey(c, { principal: `{file:${nameFile(c)}}` }),
        files: (c) => writeFileSync(nameFile(c), "\n"),
    },
    {
        id: "file-dir",
        what: '"principal": "{file:<home>/name.txt}", a directory of that name',
        user: (c) => withKey(c, { principal: `{file:${nameFile(c)}}` }),
        files: (c) => mkdirSync(nameFile(c)),
    },
    {
        id: "file-tilde",
        what: '"principal": "{file:~/name.txt}", the file holds mirel',
        user: (c) => withKey(c, { principal: "{file:~/name.txt}" }),
        files: (c) => writeFileSync(nameFile(c), `${MEANT}\n`),
        lookAs: ["{file:~/name.txt}"],
    },
    {
        id: "file-relative",
        what: '"principal": "{file:name.txt}", the file beside the user file holds mirel',
        user: (c) => withKey(c, { principal: "{file:name.txt}" }),
        files: (c) => writeFileSync(join(dirname(c.userFile), "name.txt"), `${MEANT}\n`),
        lookAs: ["{file:name.txt}"],
    },
    {
        id: "home-config",
        what: "the key in $HOME/.config/eidnara/eidnara.jsonc while XDG_CONFIG_HOME names another directory, whose file has no name",
        files: (c) => {
            mkdirSync(join(c.env.baseDir, ".config", "eidnara"), { recursive: true });
            writeFileSync(
                join(c.env.baseDir, ".config", "eidnara", "eidnara.jsonc"),
                withKey(c, { principal: MEANT }),
            );
        },
    },
    {
        id: "env-var",
        what: "EIDNARA_PRINCIPAL=mirel in the shell, no key in the file",
        env: () => ({ EIDNARA_PRINCIPAL: MEANT }),
    },
    {
        id: "twice",
        what: 'the key written twice: "principal": "mirel" at the top and "principal": "" at the end',
        user: (c) =>
            `${withKey(c, { principal: MEANT }).replace(/\n}\s*$/, "")},\n  "principal": ""\n}`,
    },
    {
        id: "twice-names",
        what: 'the key written twice: "principal": "mirel" at the top and "principal": "team" at the end',
        user: (c) =>
            `${withKey(c, { principal: MEANT }).replace(/\n}\s*$/, "")},\n  "principal": "team"\n}`,
        lookAs: ["team"],
    },
    {
        id: "pi-settings",
        what: 'the key in Pi\'s own settings.json: "principal": "mirel" and "eidnara": {"principal": "mirel"}',
        files: (c) => {
            const path = join(c.env.agentDir, "settings.json");
            const settings = JSON.parse(readFileSync(path, "utf8"));
            writeFileSync(
                path,
                JSON.stringify(
                    { ...settings, principal: MEANT, eidnara: { principal: MEANT } },
                    null,
                    2,
                ),
            );
        },
    },
    {
        id: "dollar-user",
        what: '"principal": "$USER" (a shell\'s form), written by both people',
        user: (c) => withKey(c, { principal: "$USER" }),
        lookAs: ["$USER"],
        secondWrites: "$USER",
    },
    {
        id: "env-spaced",
        what: '"principal": "{env: H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)',
        user: (c) => withKey(c, { principal: "{env: H467_NAME}" }),
        env: () => ({ H467_NAME: MEANT }),
        lookAs: ["{env: H467_NAME}", " H467_NAME"],
        secondWrites: "{env: H467_NAME}",
    },
    {
        id: "env-upper",
        what: '"principal": "{ENV:H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)',
        user: (c) => withKey(c, { principal: "{ENV:H467_NAME}" }),
        env: () => ({ H467_NAME: MEANT }),
        lookAs: ["{ENV:H467_NAME}"],
        secondWrites: "{ENV:H467_NAME}",
    },
    {
        id: "comment-syntax",
        what: 'a line "principal" = "mirel" (an equals sign), so the file is no JSON',
        user: (c) => withKey(c, {}).replace(/^\{\n/, '{\n  "principal" = "mirel",\n'),
    },
    {
        id: "single-quotes",
        what: "'principal': 'mirel' in single quotes",
        user: (c) => withKey(c, {}).replace(/^\{\n/, "{\n  'principal': 'mirel',\n"),
    },
];

const FORMS_3: readonly Form[] = [
    {
        id: "dollar-brace",
        what: '"principal": "${USER}", written by both people',
        user: (c) => withKey(c, { principal: "${USER}" }),
        lookAs: ["${USER}"],
        secondWrites: "${USER}",
    },
    {
        id: "whoami",
        what: '"principal": "$(whoami)", written by both people',
        user: (c) => withKey(c, { principal: "$(whoami)" }),
        lookAs: ["$(whoami)"],
        secondWrites: "$(whoami)",
    },
    {
        id: "percent",
        what: '"principal": "%USERNAME%", written by both people',
        user: (c) => withKey(c, { principal: "%USERNAME%" }),
        lookAs: ["%USERNAME%"],
        secondWrites: "%USERNAME%",
    },
    {
        id: "env-dot",
        what: '"principal": "{env.H467_NAME}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)',
        user: (c) => withKey(c, { principal: "{env.H467_NAME}" }),
        env: () => ({ H467_NAME: MEANT }),
        lookAs: ["{env.H467_NAME}"],
        secondWrites: "{env.H467_NAME}",
    },
    {
        id: "env-double",
        what: '"principal": "{{env:H467_NAME}}" with H467_NAME=mirel, written by both people (bren: H467_NAME=bren)',
        user: (c) => withKey(c, { principal: "{{env:H467_NAME}}" }),
        env: () => ({ H467_NAME: MEANT }),
        lookAs: ["{{env:H467_NAME}}", "{mirel}"],
        secondWrites: "{{env:H467_NAME}}",
    },
    {
        id: "env-unclosed",
        what: '"principal": "{env:H467_NAME" (no closing brace) with H467_NAME=mirel',
        user: (c) => withKey(c, { principal: "{env:H467_NAME" }),
        env: () => ({ H467_NAME: MEANT }),
        lookAs: ["{env:H467_NAME"],
    },
    {
        id: "placeholder",
        what: '"principal": "<your name>", written by both people',
        user: (c) => withKey(c, { principal: "<your name>" }),
        lookAs: ["<your name>"],
        secondWrites: "<your name>",
    },
    {
        id: "file-home-var",
        what: '"principal": "{file:$HOME/name.txt}", the file holds mirel',
        user: (c) => withKey(c, { principal: "{file:$HOME/name.txt}" }),
        files: (c) => writeFileSync(nameFile(c), `${MEANT}\n`),
        lookAs: ["{file:$HOME/name.txt}"],
    },
    {
        id: "json-alone",
        what: "control: the key in eidnara/eidnara.json and no eidnara.jsonc beside it",
        files: (c) => {
            writeFileSync(
                join(dirname(c.userFile), "eidnara.json"),
                withKey(c, { principal: MEANT }),
            );
            rmSync(c.userFile);
        },
    },
    {
        id: "bom",
        what: 'the user file begins with a byte-order mark; "principal": "mirel"',
        user: (c) => `\uFEFF${withKey(c, { principal: MEANT })}`,
    },
    {
        id: "project-over-user",
        what: 'the user file says "principal": "mirel" and the project\'s file says "principal": "team"',
        user: (c) => withKey(c, { principal: MEANT }),
        files: (c) => {
            mkdirSync(join(c.project, ".eidnara"), { recursive: true });
            writeFileSync(
                join(c.project, ".eidnara", "eidnara.jsonc"),
                JSON.stringify({ principal: "team" }, null, 2),
            );
        },
        lookAs: ["team"],
    },
];
const [PART, PARTS] = (process.env.H467_PART ?? "0/1").split("/").map(Number) as [number, number];
const ALL_FORMS = [...FORMS, ...FORMS_2, ...FORMS_3].filter(
    ({ id }, index) => (ONLY.length === 0 || ONLY.includes(id)) && index % PARTS === PART,
);
const marker = (index: number): string => `zq${String(index + 11)}mk`;
const sentenceOf = (index: number): string =>
    `Answer me in short plain sentences without emoji, marked ${marker(index)}.`;
const FULL = [...FORMS, ...FORMS_2, ...FORMS_3];
const markerOf = (id: string): string => marker(FULL.findIndex((form) => form.id === id));
const sentenceFor = (id: string): string => sentenceOf(FULL.findIndex((form) => form.id === id));

const piOptions = (
    peers: Peers,
    env: PiIsolatedEnv,
    host: HermeticHostStack,
    principal?: string,
): PiRunnerOptions => ({
    mockProviderURL: peers.sentinel.http1Url,
    env,
    ...(PI_CLI === null ? {} : { command: PI_CLI }),
    promptTemplates: true,
    modelContextLimit: 30_000,
    bedrock: {
        baseUrl: peers.live.h2Url,
        model: MODEL,
        env: AWS_ENV,
        anthropicSentinelUrl: peers.sentinel.http1Url,
    },
    eidnaraConfig: {
        ...(principal === undefined ? {} : { principal }),
        host: { connection_file: host.connectionFile },
        execute_threshold_percentage: 25,
        history_summarizer: { model: MODEL_REF },
        memory: {
            enabled: true,
            auto_capture: true,
            auto_search: { enabled: false },
            git_commit_indexing: { enabled: false },
        },
    },
});

/** One Pi over its RPC mode, with everything that it showed its user since its start. */
class Session {
    readonly ui: string[] = [];
    private constructor(readonly rpc: PiRpcClient) {}

    static async start(
        options: PiRunnerOptions,
        extraEnv: Record<string, string>,
    ): Promise<Session> {
        const rpc = new PiRpcClient({
            ...options,
            keepsConfigs: true,
            extraEnv: { PWD: options.env?.workdir ?? "", ...extraEnv },
        });
        const session = new Session(rpc);
        rpc.onEvent((event) => {
            if (event.type !== "extension_ui_request") return;
            const method = String(event.method);
            if (method === "setWidget" || method === "setTitle") return;
            if (method === "setStatus")
                session.ui.push(
                    `[setStatus] ${JSON.stringify({ ...event, id: undefined, type: undefined, method: undefined })}`,
                );
            else
                session.ui.push(
                    `[${method}${event.notifyType ? ` ${String(event.notifyType)}` : ""}] ${String(event.message ?? event.title ?? "")}`,
                );
        });
        await rpc.start();
        return session;
    }

    async id(): Promise<string> {
        return String(
            (await this.rpc.sendCommand<{ sessionId?: string }>("get_state")).data?.sessionId,
        );
    }

    /** Everything that Pi sends for `line` but the model's stream, until nothing has come for `quietMs`. */
    async shown(line: string, quietMs = 2_000, firstMs = 20_000): Promise<string> {
        const got: string[] = [];
        let last = 0;
        const stop = this.rpc.onEvent((event) => {
            const kind = String(event.type);
            if (kind === "extension_ui_request") {
                const method = String(event.method);
                if (method === "setWidget" || method === "setTitle" || method === "setStatus")
                    return;
                got.push(`[${method}] ${String(event.message ?? event.title ?? "")}`);
            } else if (kind === "message_end") {
                const message = event.message as
                    | { role?: string; customType?: string; content?: unknown }
                    | undefined;
                if (message?.role === "assistant" || message?.role === "user") return;
                got.push(
                    `[entry ${String(message?.role)} ${String(message?.customType ?? "")}] ${JSON.stringify(message?.content).slice(0, 6_000)}`,
                );
            } else return;
            last = Date.now();
        });
        const began = Date.now();
        void this.rpc.sendCommand("prompt", { message: line }).catch(() => undefined);
        while (Date.now() - began < firstMs) {
            await Bun.sleep(100);
            if (got.length > 0 && Date.now() - last > quietMs) break;
        }
        stop();
        return got.join("\n---\n") || "(nothing was shown)";
    }

    async prompt(text: string): Promise<void> {
        const timeoutMs = 120_000;
        const end = this.rpc.waitForEvent((event) => event.type === "agent_end", {
            timeoutMs,
            label: "agent_end",
        });
        end.catch(() => undefined);
        const response = await this.rpc.sendCommand("prompt", { message: text }, { timeoutMs });
        if (response.success === false)
            throw new Error(`prompt failed: ${JSON.stringify(response)}`);
        await end;
    }

    async close(): Promise<void> {
        await this.rpc.shutdown().catch(() => undefined);
    }
}

let probes = 0;
/** The rows of the project's memory that a route of `principal` reads, each with its id's head, visibility and text. */
async function rowsAs(
    host: HermeticHostStack,
    project: string,
    principal: string | undefined,
): Promise<{ lines: string[]; raw: unknown[] }> {
    probes += 1;
    const identity = {
        project_root: project,
        harness: "pi",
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
            return {
                lines: [`(not read: ${JSON.stringify(read.state ?? read).slice(0, 300)})`],
                raw: [],
            };
        const rows = read.rows as {
            object?: { domain_id?: unknown; object_id: string };
            visibility?: unknown;
            decision?: { payload?: { summary?: unknown } } | null;
        }[];
        const memory = rows.filter(
            ({ object, decision }) =>
                object?.domain_id === "memory" && typeof decision?.payload?.summary === "string",
        );
        return {
            lines: memory.map(
                ({ object, visibility, decision }) =>
                    `${String(object?.object_id).slice(0, 12)} ${String(visibility)} ${String(decision?.payload?.summary)}`,
            ),
            raw: memory,
        };
    } catch (error) {
        return { lines: [`(refused: ${String(error).slice(0, 300)})`], raw: [] };
    }
}

const cut = (text: string, at = 260): string => text.replace(/\s+/g, " ").trim().slice(0, at);
const namedLines = (text: string): string =>
    text
        .split(/\\n|\n/)
        .filter((line) =>
            /principal|\bName:|reads as|alone|yours|the project's|whose|kept (for|under)|names? (you|nobody|no one)/i.test(
                line,
            ),
        )
        .map((line) => line.trim())
        .join(" / ");

async function walk(
    form: Form,
    peers: Peers,
    host: HermeticHostStack,
    hostRoot: string,
): Promise<void> {
    const mark = markerOf(form.id);
    const sentence = sentenceFor(form.id);
    out(`\n# Form ${form.id}: ${form.what}\n`);
    console.log(`== ${form.id}`);
    const project = join(hostRoot, `p-${form.id}`);
    Bun.spawnSync(["git", "init", "--quiet", project], { env: { PATH: process.env.PATH } });
    await awaitStore(host, project);
    const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
    noteFixtureRoot(env.baseDir);
    const options = piOptions(peers, env, host);
    writeConfigs(env, options);
    const userFile = userEidnaraConfigPath(env);
    const ctx: Ctx = { env, project, base: JSON.parse(readFileSync(userFile, "utf8")), userFile };
    if (form.user) writeFileSync(userFile, form.user(ctx));
    form.files?.(ctx);
    const extraEnv = form.env?.(ctx) ?? {};
    verbatim(
        "the user's file, its lines that name a person",
        (existsSync(userFile) ? readFileSync(userFile, "utf8") : "(no eidnara.jsonc)")
            .split("\n")
            .filter((line) => /princ|"user"|"name"|memory"/i.test(line))
            .join("\n") || "(none)",
    );

    const row: string[] = [form.id];
    let session: Session | undefined;
    try {
        session = await Session.start(options, extraEnv);
        await Bun.sleep(4_000);
        const atStart = session.ui.filter((line) => !line.startsWith("[setStatus]"));
        verbatim(
            "shown at the start, before anything is typed",
            atStart.join("\n---\n") || "(nothing)",
        );
        verbatim(
            "the footer's status at the start",
            session.ui
                .filter((line) => line.startsWith("[setStatus]"))
                .slice(-2)
                .join("\n") || "(none)",
        );
        row.push(cut(atStart.join(" | ")) || "(nothing)");
        const status = await session.shown("/eidnara-status");
        verbatim("/eidnara-status", status);
        row.push(cut(namedLines(status), 400) || "(no line on a name)");
        const list = await session.shown("/eidnara-memory-mark list");
        verbatim("/eidnara-memory-mark list", list);
        row.push(cut(list, 300));
        const before = session.ui.length;
        await session.prompt(sentence);
        const [request] = requestsFor(peers.live, sentence).slice(-1);
        await Bun.sleep(2_500);
        const told = session.ui.slice(before).filter((line) => !line.startsWith("[setStatus]"));
        verbatim(
            "typed the sentence",
            `${sentence}\nnotices while it was typed and answered: ${told.join("\n---\n") || "(no notice)"}\nblock of its request: ${request ? memoryBlock(request) || "(no block)" : "(no request reached the model)"}`,
        );
        row.push(cut(told.join(" | ")) || "(no notice)");
        const id = await session.id();
        const statuses: string[] = [];
        const deadline = Date.now() + (status.includes("Eidnara Status") ? 45_000 : 5_000);
        for (;;) {
            statuses.length = 0;
            let isRead = false;
            for (const principal of [undefined, MEANT, ...(form.lookAs ?? [])]) {
                const identity = {
                    project_root: project,
                    harness: "pi",
                    session: id,
                    ...(principal ? { principal } : {}),
                };
                const status = await host
                    .contextRequest(identity, { method: "memory.capture.status", session_id: id })
                    .catch((error) => ({ refused: String(error).slice(0, 160) }));
                statuses.push(`as ${principal ?? "no name"}: ${JSON.stringify(status)}`);
                if (
                    (status as { pending?: number }).pending === 0 &&
                    Number((status as { completed?: number }).completed) >= 1
                )
                    isRead = true;
            }
            if (isRead || Date.now() > deadline) break;
            await Bun.sleep(500);
        }
        await Bun.sleep(1_500);
        verbatim("the capture queue of the session, asked under each name", statuses.join("\n"));
        const afterStatus = await session.shown("/eidnara-status");
        verbatim("/eidnara-status, behind the sentence", afterStatus);
        const afterList = await session.shown("/eidnara-memory-mark list");
        verbatim("/eidnara-memory-mark list, behind the sentence", afterList);
        row.push(cut(afterList, 300));
    } catch (error) {
        out(
            `\nERROR in the person's session: ${String(error instanceof Error ? error.stack : error).slice(0, 3_000)}\n`,
        );
        row.push(`ERROR ${cut(String(error), 200)}`);
    }
    verbatim("Pi's standard error, its end", session?.rpc.getStderr().slice(-1_500) || "(empty)");
    const log = join(env.baseDir, "eidnara.log");
    verbatim(
        "the plugin's log, its lines on a name or the configuration",
        existsSync(log)
            ? readFileSync(log, "utf8")
                  .split("\n")
                  .filter((line) => /principal|\[config\]|Ignoring|name /i.test(line))
                  .slice(0, 12)
                  .join("\n")
                  .slice(0, 4_000) || "(no such line)"
            : "(no log file)",
    );
    const doctor = Bun.spawnSync(
        ["bun", join(REPO, "packages/cli/src/index.ts"), "doctor", "--harness", "pi"],
        {
            cwd: project,
            env: { ...childEnv(env, options), ...extraEnv, NO_COLOR: "1" },
            timeout: 60_000,
        },
    );
    const doctorText = Bun.stripANSI(
        `${doctor.stdout.toString()}\n--- standard error ---\n${doctor.stderr.toString()}\n--- exit ${doctor.exitCode}`,
    );
    verbatim("eidnara doctor --harness pi, run in the person's shell", doctorText.slice(0, 6_000));
    row.push(cut(namedLines(doctorText), 300) || `(no line on a name; exit ${doctor.exitCode})`);
    await session?.close();

    const stores: string[] = [];
    const seen = new Map<string, number>();
    for (const principal of [undefined, MEANT, SECOND, ...(form.lookAs ?? [])]) {
        const { lines, raw } = await rowsAs(host, project, principal);
        const hits = lines.filter((line) => line.includes(mark));
        seen.set(principal ?? "", hits.length);
        stores.push(
            `a route of ${principal === undefined ? "no name" : JSON.stringify(principal.slice(0, 40))} reads ${lines.length} row(s), ${hits.length} with ${mark}: ${hits.join(" | ") || lines.slice(0, 2).join(" | ") || "(nothing)"}`,
        );
        if (form.id === "ok" && principal === MEANT && raw.length > 0)
            verbatim(
                "one row as the daemon answers it, cut",
                JSON.stringify(raw[0]).slice(0, 3_000),
            );
    }
    verbatim("the store, read under each name", stores.join("\n"));
    row.push(
        [...seen]
            .map(([name, count]) => `${name === "" ? "none" : name.slice(0, 18)}=${count}`)
            .join(" "),
    );

    const second = form.secondWrites ?? SECOND;
    const secondEnv: Record<string, string> =
        form.secondWrites && form.env ? { H467_NAME: SECOND } : {};
    if ((seen.get(SECOND) ?? 0) > 0 || form.secondWrites) {
        const block = await given(
            peers,
            host,
            project,
            mark,
            second,
            secondEnv,
            `What is left to do here? (${form.id}, second person)`,
        );
        verbatim(
            `the second person's new session (her file: "principal": ${JSON.stringify(second)}), its first request`,
            block,
        );
        row.push(cut(block, 200));
    } else {
        out(
            "The second person's session was not opened: a route of her name reads 0 rows with the marker.\n",
        );
        row.push("0 (not opened: her route reads 0 rows with the marker)");
    }
    if ((seen.get("") ?? 0) > 0) {
        const block = await given(
            peers,
            host,
            project,
            mark,
            undefined,
            {},
            `What is left to do here? (${form.id}, no name)`,
        );
        verbatim("a new session with no name, its first request", block);
        row.push(cut(block, 200));
    } else {
        out(
            "A session with no name was not opened: a route with no name reads 0 rows with the marker.\n",
        );
        row.push("0 (not opened)");
    }
    appendFileSync(TABLE, `${row.join("\t")}\n`);
    if (process.env.H467_REPAIR) await repair(form, ctx, peers, host, extraEnv);
}

const cutList = (list: string, mark: string): string =>
    list
        .split("\n")
        .filter(
            (line) =>
                line.includes(mark) || /reads as|memor(y|ies) of|no memory to list/.test(line),
        )
        .map((line) => line.trim())
        .join(" / ") || "(no line)";

/**
 * The way back from a name that did not take, by the README's means: the name into the file that is read, a new start,
 * a mark on the project's copy, and the sentence said once more. Behind each of two states it reads what the second
 * person and a session with no name are given and can list.
 */
async function repair(
    form: Form,
    ctx: Ctx,
    peers: Peers,
    host: HermeticHostStack,
    extraEnv: Record<string, string>,
): Promise<void> {
    const mark = markerOf(form.id);
    const sentence = sentenceFor(form.id);
    const { env, project, userFile } = ctx;
    const options = piOptions(peers, env, host);
    out(`\n## The way back for ${form.id}\n`);
    writeFileSync(userFile, withKey(ctx, { principal: MEANT }));
    const readers = async (state: string): Promise<void> => {
        const stores: string[] = [];
        for (const principal of [undefined, MEANT, SECOND]) {
            const { lines } = await rowsAs(host, project, principal);
            const hits = lines.filter((line) => line.includes(mark));
            stores.push(
                `a route of ${principal ?? "no name"} reads ${hits.length} row(s) with ${mark}: ${hits.join(" | ") || "(none)"}`,
            );
        }
        verbatim(`${state}: the store, read under each name`, stores.join("\n"));
        for (const [who, written] of [
            ["the second person", SECOND],
            ["a session with no name", undefined],
        ] as const)
            verbatim(
                `${state}: ${who}, a new session's first request and its list`,
                await given(
                    peers,
                    host,
                    project,
                    mark,
                    written,
                    {},
                    `What is left to do here? (${form.id}, ${who}, ${state})`,
                    true,
                ),
            );
    };
    let session: Session | undefined;
    try {
        session = await Session.start(options, extraEnv);
        await Bun.sleep(4_000);
        verbatim(
            "act 1 and 2: the name written into the user's file, Pi started anew; shown at the start",
            session.ui.filter((line) => !line.startsWith("[setStatus]")).join("\n---\n") ||
                "(nothing)",
        );
        verbatim(
            "act 3: /eidnara-status, its line on a name",
            namedLines(await session.shown("/eidnara-status")) || "(none)",
        );
        const list = await session.shown("/eidnara-memory-mark list");
        verbatim("act 4: /eidnara-memory-mark list", cutList(list, mark));
        const [, id] = new RegExp(`^- (\\S+)\\n {2}[^\\n]*${mark}`, "m").exec(list) ?? [];
        if (id === undefined) throw new Error("the list holds no memory with the marker");
        verbatim(
            `act 5: /eidnara-memory-mark mark_stale ${id}`,
            await session.shown(`/eidnara-memory-mark mark_stale ${id}`, 2_000, 10_000),
        );
        verbatim(
            `act 6: /eidnara-memory-mark mark_stale ${id} --yes`,
            await session.shown(`/eidnara-memory-mark mark_stale ${id} --yes`, 2_000, 10_000),
        );
        await session.prompt(sentence);
        const sessionId = await session.id();
        const identity = {
            project_root: project,
            harness: "pi",
            session: sessionId,
            principal: MEANT,
        };
        let queue = "";
        for (const deadline = Date.now() + 45_000; Date.now() < deadline; await Bun.sleep(500)) {
            const status = await host
                .contextRequest(identity, {
                    method: "memory.capture.status",
                    session_id: sessionId,
                })
                .catch((error) => ({ refused: String(error).slice(0, 160) }));
            queue = JSON.stringify(status);
            if (
                (status as { pending?: number }).pending === 0 &&
                Number((status as { completed?: number }).completed) >= 1
            )
                break;
        }
        await Bun.sleep(1_500);
        verbatim(
            "act 7: the sentence typed once more; the capture queue of the session, read as mirel",
            queue,
        );
        verbatim(
            "her list behind it",
            cutList(await session.shown("/eidnara-memory-mark list"), mark),
        );
        await readers("behind the mark and the sentence said again");
        verbatim(
            `act 8: /eidnara-memory-mark explicit_reject ${id} --yes`,
            await session.shown(`/eidnara-memory-mark explicit_reject ${id} --yes`, 2_000, 10_000),
        );
        verbatim(
            "her list behind it",
            cutList(await session.shown("/eidnara-memory-mark list"), mark),
        );
        await readers("behind the reject");
    } catch (error) {
        out(
            `\nERROR in the way back: ${String(error instanceof Error ? error.stack : error).slice(0, 3_000)}\n`,
        );
    } finally {
        await session?.close();
    }
}

/** What a new session of `written` is given in its first request: the lines of its block that hold `mark`. */
async function given(
    peers: Peers,
    host: HermeticHostStack,
    project: string,
    mark: string,
    written: string | undefined,
    extraEnv: Record<string, string>,
    question: string,
    withList = false,
): Promise<string> {
    const env: PiIsolatedEnv = { ...createPiIsolatedEnv(), workdir: project };
    noteFixtureRoot(env.baseDir);
    const options = piOptions(peers, env, host, written);
    writeConfigs(env, options);
    let session: Session | undefined;
    try {
        session = await Session.start(options, extraEnv);
        await Bun.sleep(1_500);
        await session.prompt(question);
        const [request] = requestsFor(peers.live, question).slice(-1);
        const block = request ? memoryBlock(request) : "";
        const lines = block.split("\n").filter((line) => line.includes(mark));
        const listed = withList
            ? `\nits list: ${cutList(await session.shown("/eidnara-memory-mark list"), mark)}`
            : "";
        return `${lines.length} line(s) with ${mark}: ${lines.join(" | ") || "(none)"}\n(block of ${block.length} bytes${request ? "" : "; no request reached the model"})${listed}`;
    } catch (error) {
        return `ERROR ${String(error).slice(0, 600)}`;
    } finally {
        await session?.close();
    }
}

async function main(): Promise<void> {
    writeFileSync(OUT, `# h467: the name that did not take, Pi, ${new Date().toISOString()}\n`);
    if (!existsSync(TABLE))
        writeFileSync(
            TABLE,
            "form\tshown at the start\t/eidnara-status on a name\tthe list, before\tnotices at the sentence\tthe list, behind\tdoctor on a name\tstore rows with the marker\tsecond person's block\tno-name block\n",
        );
    const product = await startBedrockProduct();
    const captures = scriptedCaptures(
        FULL.map(({ id }) => ({
            typed: sentenceFor(id),
            quote: sentenceFor(id),
            stated: sentenceFor(id),
        })),
    );
    product.peers.live.says = (caller, { lastUser }) =>
        caller === "memory_capture" ? captureAnswer(lastUser, captures) : undefined;
    const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h467-"))));
    const dataDir = join(hostRoot, "data");
    mkdirSync(dataDir);
    const host = await product.startHost(dataDir, await buildDirectHostFixture());
    try {
        for (const form of ALL_FORMS) {
            await walk(form, product.peers, host, hostRoot).catch((error) => {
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
