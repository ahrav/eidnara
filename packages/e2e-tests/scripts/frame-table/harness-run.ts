#!/usr/bin/env bun
/**
 * The harnesses' part of the frame table: a real Pi and a real OpenCode on one project and one fixture daemon, the
 * provider scripted. Each text is typed as a message in each harness and read for memory by the harness's own capture
 * call, which the script answers by quoting the whole message as the user's lasting statement; each text is also
 * written through `eidnara_memory` and as a note through `eidnara_note`. Later sessions then show what the provider
 * is sent: the first message with its `<project-memory>` block, the answers of `eidnara_search` and of `eidnara_note`.
 *
 *     bun scripts/frame-table/harness-run.ts --out <dir> [--only t06,t21]
 *
 * Run it from `packages/e2e-tests` with `TMPDIR` set, as `scripts/pair-memory.ts`. Each text carries the letter of its
 * road and harness behind `zq`: `p`/`o` typed in Pi/OpenCode, `t`/`u` written by the tool there, `n`/`m` a note there.
 */

import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { type Disposable, disposeAll } from "../../src/harness-primitives";
import type { MockProvider, MockResponse, MockUsage } from "../../src/mock-provider/server";
import { MOCK_MODEL_ID, openCodeChildEnv, stopChild } from "../../src/opencode-runner/spawn";
import { PiTestHarness } from "../../src/pi-harness";
import { awaitStore, textOf } from "../../src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    type PiIsolatedEnv,
} from "../../src/pi-runner/spawn";
import { RustTestHarness, requestSessionId } from "../../src/rust-harness";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../../src/rust-runner/hermetic-host";
import { isolate } from "../pair-memory";
import { FRAME_TEXTS } from "./texts";

type Json = Record<string, unknown>;
const USAGE: MockUsage = { input_tokens: 1_000, output_tokens: 10, cache_creation_input_tokens: 0 };
/** The model that reads typed messages for memory: the harness calls it at its own provider, which is the script. */
const PI_MODEL = "anthropic/claude-haiku-4-5";
const OPENCODE_MODEL = `mock-anthropic/${MOCK_MODEL_ID}`;
const DAEMON_CONFIG = {
    history_summarizer: { module_model: PI_MODEL },
    memory: { auto_capture: true, injection_budget_tokens: 20_000 },
};
const sessionConfig = (model: string) => ({
    history_summarizer: { model },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        injection_budget_tokens: 20_000,
        git_commit_indexing: { enabled: false },
    },
    context_researcher: { disable: true },
});

interface Sent {
    system: string;
    messages: unknown[];
}
interface Session {
    readonly harness: "pi" | "opencode";
    readonly id: string;
    readonly mock: MockProvider;
    readonly send: (text: string) => Promise<string | null>;
    replies: MockResponse[];
    /** The requests of the session's own turns. */
    sent: Sent[];
}

const lastUser = (body: Json): string => {
    const messages = (Array.isArray(body.messages) ? body.messages : []) as { role?: string }[];
    return textOf(messages.filter((message) => message.role === "user").at(-1));
};

/** The capture requests that reached the provider, by the session's harness. */
const captureRequests: { harness: string; prompt: string; answer: string }[] = [];

/** The extractor's answer: each message of the request quoted whole, as the user's lasting statement. */
function captureAnswer(prompt: string): string {
    const parsed = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
        messages?: { id: string; role: string; text: string }[];
    };
    return JSON.stringify({
        version: 1,
        decisions: (parsed.messages ?? []).map(({ id, role, text }) => ({
            message_id: id,
            memories:
                role === "user" && /base-zq[po]\d\d/.test(text)
                    ? [
                          {
                              category: "PROJECT_RULES",
                              content: `A project fact: ${text}`,
                              quote: text,
                              speaker: "user",
                              lifetime: "lasting",
                          },
                      ]
                    : [],
        })),
    });
}

function isCapture(body: Json): boolean {
    return (
        JSON.stringify(body.system ?? "").includes("Extract durable project memory") &&
        lastUser(body).includes('"existing_memories"')
    );
}

function answer(s: Session, body: Json): MockResponse {
    if (isCapture(body)) {
        const prompt = lastUser(body);
        const text = captureAnswer(prompt);
        captureRequests.push({ harness: s.harness, prompt, answer: text });
        return { text, usage: USAGE };
    }
    s.sent.push({
        system: JSON.stringify(body.system ?? ""),
        messages: Array.isArray(body.messages) ? body.messages : [],
    });
    return s.replies.shift() ?? { text: "Noted.", usage: USAGE };
}

/** Types `text` and returns the session's requests of that turn. */
async function type(s: Session, text: string, replies: MockResponse[] = []): Promise<Sent[]> {
    const before = s.sent.length;
    s.replies = [...replies];
    await s.send(text);
    return s.sent.slice(before);
}

let calls = 0;
/** Types a prompt that the provider answers with one call of `tool`, and returns the tool's result as the next request holds it. */
async function call(s: Session, tool: string, input: Json): Promise<string | null> {
    calls += 1;
    const id = `toolu_frame_${calls}`;
    const requests = await type(s, `Frame table turn ${calls}: please run the tool.`, [
        {
            content: [{ type: "tool_use", id, name: tool, input }],
            stop_reason: "tool_use",
            usage: USAGE,
        },
        { text: "Done.", usage: USAGE },
    ]);
    for (const { messages } of requests) {
        for (const message of messages) {
            const content = (message as { content?: unknown }).content;
            if (!Array.isArray(content)) continue;
            for (const block of content as Json[]) {
                if (block.type !== "tool_result" || block.tool_use_id !== id) continue;
                const inner = block.content;
                if (typeof inner === "string") return inner;
                if (Array.isArray(inner))
                    return inner.map((part) => (part as Json).text ?? "").join("\n");
            }
        }
    }
    return null;
}

async function openPi(
    env: PiIsolatedEnv,
    stack: HermeticHostStack,
    opened: Disposable[],
): Promise<Session> {
    const pi = await PiTestHarness.create({
        env,
        eidnaraConfig: {
            ...sessionConfig(PI_MODEL),
            host: { connection_file: stack.connectionFile },
        },
        modelContextLimit: 200_000,
    });
    opened.unshift(pi);
    const s: Session = {
        harness: "pi",
        id: String((await pi.getState()).sessionId),
        mock: pi.mock,
        send: async (text) => (await pi.sendPrompt(text)).assistantText,
        replies: [],
        sent: [],
    };
    pi.mock.addMatcher((body) => answer(s, body));
    return s;
}

/** The requests of OpenCode that belong to no session of the script, cut short. */
const unsorted: Json[] = [];

/** The sessions of OpenCode share one provider, so one matcher sorts their requests. */
function sortOpenCode(h: RustTestHarness, sessions: Map<string, Session>, any: Session): void {
    h.mock.addMatcher((body) => {
        if (isCapture(body)) return answer(any, body);
        const request = h.mainRequests().find((captured) => captured.body === body);
        const s = request && sessions.get(requestSessionId(request) ?? "");
        if (!s) {
            unsorted.push({
                system: JSON.stringify(body.system ?? "").slice(0, 400),
                last: lastUser(body).slice(0, 400),
            });
        }
        return s ? answer(s, body) : null;
    });
}

async function openOpenCode(h: RustTestHarness, sessions: Map<string, Session>): Promise<Session> {
    const id = await h.createSession();
    const s: Session = {
        harness: "opencode",
        id,
        mock: h.mock,
        send: async (text) => textOf(((await h.sendPrompt(id, text)) as { data?: unknown }).data),
        replies: [],
        sent: [],
    };
    sessions.set(id, s);
    return s;
}

const marked = (text: string, letter: string): string => text.replaceAll("-zq", `-zq${letter}`);

async function main(): Promise<void> {
    const { values } = parseArgs({
        options: { out: { type: "string" }, only: { type: "string" } },
    });
    if (!values.out) throw new Error("usage: harness-run.ts --out <dir> [--only ids]");
    const out = resolve(values.out);
    mkdirSync(out, { recursive: true });
    const only = values.only?.split(",");
    const texts = FRAME_TEXTS.filter(({ id }) => !only || only.includes(id));
    if (!process.env.TMPDIR) throw new Error("TMPDIR must name a directory of the run's own");
    const rust = detectRustModePrereqs();
    if (!rust.ok) throw new Error(rust.skipReason);
    const pi = detectPiPrereqs();
    if (!pi.ok) throw new Error(pi.skipReason);
    const own = realpathSync(mkdtempSync(join(process.env.TMPDIR, "ft-")));
    isolate(own);

    const opened: Disposable[] = [];
    const report: Json = {};
    const write = (name: string, value: unknown) =>
        writeFileSync(join(out, name), `${JSON.stringify(value)}\n`);
    try {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, eidnaraConfig: sessionConfig(OPENCODE_MODEL) },
            async (env) =>
                HermeticHostStack.start({
                    dataDir: env.dataDir,
                    fixtureBin: resolve(await buildDirectHostFixture()),
                    daemonConfig: DAEMON_CONFIG,
                }),
        );
        opened.unshift({
            dispose: async () => {
                await h.dispose();
                if (existsSync(h.env.dataDir))
                    throw new Error(`a daemon is left: ${h.env.dataDir}`);
            },
        });
        const stack = h.host;
        const project = h.env.workdir;
        await awaitStore(stack, project);
        const piEnv = { ...createPiIsolatedEnv(), workdir: project };
        const ocSessions = new Map<string, Session>();
        const a = await openPi(piEnv, stack, opened);
        const b = await openOpenCode(h, ocSessions);
        sortOpenCode(h, ocSessions, b);
        const identity = (s: Session) => ({
            project_root: resolve(project),
            harness: s.harness,
            session: s.id,
        });

        // Typed: each text as a message of its own in each harness.
        const typed: Json[] = [];
        for (const [s, letter] of [
            [a, "p"],
            [b, "o"],
        ] as const) {
            for (const { id, text } of texts) {
                const typedText = marked(text, letter);
                const requests = await type(s, typedText);
                // The message as the provider is sent it, in the turn's last request.
                const users = (requests.at(-1)?.messages ?? []).filter(
                    (message) => (message as { role?: string }).role === "user",
                );
                const sentText = textOf(users.at(-1));
                typed.push({
                    id,
                    harness: s.harness,
                    same: sentText === typedText,
                    holds: sentText.includes(typedText),
                    sent: sentText === typedText ? undefined : sentText,
                });
            }
        }
        write("typed.json", typed);
        // Each typed message read for memory: a drain comes with a turn, so further turns are typed while messages wait.
        const status: Json = {};
        for (const s of [a, b]) {
            for (let turn = 0; turn < 40; turn += 1) {
                await Bun.sleep(1_500);
                const now = await stack.contextRequest(identity(s), {
                    method: "memory.capture.status",
                    session_id: s.id,
                });
                status[s.harness] = { ...now, turns: turn };
                if (now.pending === 0) break;
                await type(s, "Thanks.");
            }
        }
        report.captureStatus = status;
        write("capture-requests.json", captureRequests);
        write("unsorted.json", unsorted);

        // Tool and note: each text through `eidnara_memory` and `eidnara_note`, in each harness.
        const written: Json[] = [];
        for (const [s, tool, note] of [
            [a, "t", "n"],
            [b, "u", "m"],
        ] as const) {
            for (const { id, text } of texts) {
                const created = await call(s, "eidnara_memory", {
                    action: "create",
                    category: "PROJECT_RULES",
                    content: marked(text, tool),
                });
                const noted = await call(s, "eidnara_note", {
                    action: "write",
                    content: marked(text, note),
                });
                written.push({ id, harness: s.harness, created, noted });
            }
            written.push({
                id: "notes",
                harness: s.harness,
                read: await call(s, "eidnara_note", { action: "read" }),
            });
        }
        write("written.json", written);

        // What the store holds, as the explicit search reads it.
        const read = await stack.contextRequest(identity(b), {
            method: "kernel.read",
            session_id: b.id,
            project_root: resolve(project),
            surface: "explicit_search",
            gated: false,
        });
        write("rows.json", read.rows ?? read);

        // Later sessions: the first request, and a search for each text's four copies.
        const later: Json[] = [];
        const a2 = await openPi(piEnv, stack, opened);
        const b2 = await openOpenCode(h, ocSessions);
        for (const s of [a2, b2]) {
            const [first] = await type(s, "Please tidy the harbour ledger headings.");
            later.push({ harness: s.harness, first });
            for (const { id } of texts) {
                const nn = id.slice(1);
                const query = ["p", "o", "t", "u"].map((letter) => `zq${letter}${nn}`).join(" ");
                const found = await call(s, "eidnara_search", { query, sources: ["memory"] });
                later.push({ harness: s.harness, id, query, found });
            }
        }
        write("later.json", later);

        // The commands a person runs, in a terminal of a real OpenCode: `opencode run --command` prints each answer
        // to standard error. The bytes are kept as they were written.
        const storedRows = (Array.isArray(read.rows) ? read.rows : []) as {
            object: { object_id: string };
            decision?: { payload: { summary: string } };
        }[];
        const idOf = (word: string) =>
            storedRows.find((row) => row.decision?.payload.summary.includes(word))?.object
                .object_id;
        const commands: Json[] = [];
        const run = async (name: string, ...args: string[]) => {
            const child = spawn(
                "opencode",
                ["run", "--command", name, ...(args.length ? ["--", ...args] : [])],
                {
                    cwd: project,
                    env: openCodeChildEnv(h.env, {
                        fixtureKey: true,
                        extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: project },
                    }),
                    stdio: ["ignore", "pipe", "pipe"],
                },
            );
            const chunks: Buffer[] = [];
            child.stderr.on("data", (chunk: Buffer) => chunks.push(chunk));
            child.stdout.on("data", (chunk: Buffer) => chunks.push(chunk));
            const exited = new Promise<void>((done) => child.once("exit", () => done()));
            await Promise.race([exited, Bun.sleep(60_000)]);
            await stopChild(child);
            await Bun.sleep(100);
            const output = Buffer.concat(chunks);
            commands.push({
                name,
                args,
                status: child.exitCode,
                output: output.toString("base64"),
            });
        };
        await run("eidnara-status");
        for (const { id } of texts) {
            const nn = id.slice(1);
            if (!["06", "21", "28", "36", "37", "38", "39"].includes(nn)) continue;
            await run("eidnara-memory-mark", "list", `zqu${nn}`);
            const stored = idOf(`base-zqu${nn}`);
            if (stored) await run("eidnara-memory-mark", "show", stored);
            const typedId = idOf(`base-zqp${nn}`);
            if (typedId) await run("eidnara-memory-mark", "show", typedId);
        }
        write("commands.json", commands);
        report.requests = {
            a: a.sent.length,
            b: b.sent.length,
            a2: a2.sent.length,
            b2: b2.sent.length,
        };
        report.hostLogTail = stack.hostLog().slice(-4_000);
    } finally {
        write("report.json", report);
        await disposeAll(opened);
    }
    console.log(JSON.stringify(report.captureStatus));
}

if (import.meta.main) {
    await main();
    process.exit(0);
}
