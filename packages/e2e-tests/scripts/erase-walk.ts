#!/usr/bin/env bun
/**
 * A person's seat over an installed build, with a scripted model: OpenCode and Pi of the pinned releases are opened
 * from the install directory that the README's Install block makes, on one data root and one repository, and stay
 * open while the operator's commands are typed at a shell beside them. The seat is driven by one JSON object a
 * request, posted to the loopback port that it writes to `<control>/port`:
 *
 *     WALK_INSTALL=<install directory> WALK_CONTROL=<directory> bun scripts/erase-walk.ts
 *     curl -s 127.0.0.1:$(cat <control>/port) -d '{"op":"open","kind":"pi","name":"p1"}'
 *
 * `open`, `say`, `call`, `cmd`, `state`, `new`, `requests`, `close`, `info` and `quit` are its acts. No act asks a
 * model: every request of a harness goes to the mock provider of its terminal.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { ensurePiInstall, piClosureEntrypoint } from "../src/bedrock-peer/harness-runtime";
import { createIsolatedEnv } from "../src/opencode-runner/spawn";
import { PiTestHarness } from "../src/pi-harness";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { PayloadHost } from "../src/rust-runner/payload-host";
import { runScriptedPiToolCall } from "../src/scripted-pi-tool-call";
import { runScriptedToolCall } from "../src/scripted-tool-call";

type Json = Record<string, unknown>;
const need = (name: string): string => {
    const value = process.env[name];
    if (!value) throw new Error(`${name} is not set`);
    return value;
};
const INSTALL = need("WALK_INSTALL");
const CONTROL = need("WALK_CONTROL");
const modules = join(INSTALL, "node_modules", "@eidnara");
const payload = join(modules, "host-linux-x64-gnu", "payload");
const piCommand = piClosureEntrypoint(ensurePiInstall());

/** The directories of an earlier run of the seat, where `WALK_ROOT` names their parent, and new ones otherwise. */
const at = (base: string) => ({
    configDir: join(base, "config"),
    dataDir: join(base, "data"),
    cacheDir: join(base, "cache"),
    workdir: join(base, "work"),
});
const root = process.env.WALK_ROOT ? at(process.env.WALK_ROOT) : createIsolatedEnv();
if (!existsSync(join(root.workdir, ".git")))
    spawnSync("git", ["init", "-q"], { cwd: root.workdir });
const host = PayloadHost.startedByHarness(root.dataDir, payload);

interface UiEvent {
    method: string;
    text: string;
    options?: unknown;
}
interface Terminal {
    kind: "oc" | "pi";
    own: string;
    oc?: RustTestHarness<HarnessHost>;
    pi?: PiTestHarness;
    session?: string;
    /** What Pi's extension showed since the last `cmd`. */
    shown: UiEvent[];
    /** The answers that the next questions of Pi's extension get, in order. */
    answers: string[];
}
const terminals = new Map<string, Terminal>();
const terminal = (name: unknown): Terminal => {
    const found = terminals.get(String(name));
    if (!found) throw new Error(`no terminal ${name}`);
    return found;
};

/** Pi's process, which the harness keeps to itself. */
const piChild = (pi: PiTestHarness) =>
    (pi as unknown as { rpc: { process: { child: { stdin: { write(line: string): void } } } } }).rpc
        .process.child;

async function open(
    kind: "oc" | "pi",
    name: string,
    eidnaraConfig?: Json,
    reuse?: string,
): Promise<Json> {
    const { dataDir, workdir } = root;
    if (kind === "oc") {
        const own = reuse ? at(reuse) : createIsolatedEnv();
        const oc = await RustTestHarness.createWithHost<HarnessHost>(
            {
                env: { ...own, dataDir, workdir },
                installedPluginEntry: join(modules, "opencode"),
                eidnaraConfig,
            },
            async () => ({
                connectionFile: host.connectionFile,
                hostLog: () => host.hostLog(),
                stop: async () => undefined,
            }),
        );
        const session = await oc.createSession();
        terminals.set(name, {
            kind,
            own: dirname(own.dataDir),
            oc,
            session,
            shown: [],
            answers: [],
        });
        return { session, configDir: own.configDir, dataDir, workdir };
    }
    const own = reuse
        ? {
              ...at(reuse),
              baseDir: reuse,
              agentDir: join(reuse, ".pi", "agent"),
              pluginDir: join(reuse, ".pi", "agent", "extensions", "eidnara-pi"),
          }
        : createPiIsolatedEnv();
    const pi = await PiTestHarness.create({
        env: { ...own, dataDir, workdir, pluginDir: join(modules, "pi") },
        command: piCommand,
        eidnaraConfig,
    });
    const t: Terminal = { kind, own: own.baseDir, pi, shown: [], answers: [] };
    pi.onEvent((event) => {
        if (event.type !== "extension_ui_request") {
            // An answer that the extension draws as an entry of the session.
            const drawn = JSON.stringify(event);
            if (/^message_(start|end)$/.test(String(event.type)) && drawn.includes("Eidnara"))
                t.shown.push({ method: String(event.type), text: drawn.slice(0, 6_000) });
            return;
        }
        const method = String(event.method);
        const text = [event.title, event.message].filter((part) => part !== undefined).join("\n");
        t.shown.push({ method, text, options: event.options });
        const reply = (body: Json) =>
            piChild(pi).stdin.write(
                `${JSON.stringify({ type: "extension_ui_response", id: event.id, ...body })}\n`,
            );
        if (method === "select" || method === "input" || method === "editor") {
            const answer = t.answers.shift();
            reply(answer === undefined ? { cancelled: true } : { value: answer });
        } else if (method === "confirm") {
            const answer = t.answers.shift();
            reply({ confirmed: answer === "yes" });
        }
    });
    const state = await pi.getState();
    terminals.set(name, t);
    return { home: own.baseDir, agentDir: own.agentDir, configDir: own.configDir, state };
}

/** The mock's requests of a terminal that hold `needle`, by index, with the place of the first hit. */
function requests(t: Terminal, needle: string, since: number): Json {
    const all = t.kind === "oc" ? (t.oc?.requests() ?? []) : (t.pi?.mock.requests() ?? []);
    const hits: Json[] = [];
    all.forEach((request, index) => {
        if (index < since) return;
        const system = JSON.stringify(request.body.system ?? "");
        const messages = JSON.stringify(request.body.messages ?? "");
        const where = [
            ...(system.includes(needle) ? ["system"] : []),
            ...(messages.includes(needle) ? ["messages"] : []),
        ];
        if (where.length === 0) return;
        const at = (where[0] === "system" ? system : messages).indexOf(needle);
        const text = where[0] === "system" ? system : messages;
        hits.push({ index, where, around: text.slice(Math.max(0, at - 160), at + 200) });
    });
    return { total: all.length, hits };
}

async function act(body: Json): Promise<unknown> {
    switch (body.op) {
        case "info":
            return {
                root,
                payload,
                piCommand,
                connectionFile: host.connectionFile,
                terminals: [...terminals].map(([name, t]) => ({
                    name,
                    kind: t.kind,
                    session: t.session,
                    own: t.own,
                })),
            };
        case "open":
            return open(
                body.kind as "oc" | "pi",
                String(body.name),
                body.config as Json | undefined,
                body.own as string | undefined,
            );
        case "delete": {
            // What a person does who deletes the session in OpenCode.
            const t = terminal(body.name);
            if (!t.oc)
                throw new Error("delete is OpenCode's; in Pi remove the file of the session");
            const id = String(body.session ?? t.session);
            const session = t.oc.client.session as unknown as {
                delete(call: Json): Promise<{ error?: unknown; data?: unknown }>;
            };
            const answer = await session.delete({ path: { id } });
            return { id, error: answer.error, data: answer.data };
        }
        case "say": {
            const t = terminal(body.name);
            const timeoutMs = Number(body.timeoutMs ?? 300_000);
            if (t.oc) return t.oc.sendPrompt(t.session as string, String(body.text), { timeoutMs });
            const turn = await (t.pi as PiTestHarness).sendPrompt(String(body.text), { timeoutMs });
            return { assistantText: turn.assistantText, sessionId: turn.sessionId };
        }
        case "call": {
            const t = terminal(body.name);
            const tool = String(body.tool);
            const input = body.input as Json;
            if (t.oc) {
                const prompt = `Run ${tool}.`;
                const call = await runScriptedToolCall(t.oc, t.session as string, {
                    tool,
                    input,
                    prompt,
                });
                return call.resultText;
            }
            return runScriptedPiToolCall(t.pi as PiTestHarness, tool, input);
        }
        case "cmd": {
            const t = terminal(body.name);
            const line = String(body.line);
            if (t.oc) {
                const [command = "", ...rest] = line.replace(/^\//, "").split(" ");
                const session = t.oc.client.session as unknown as {
                    command(call: Json): Promise<{ error?: unknown; data?: unknown }>;
                };
                const model = "mock-anthropic/mock-sonnet";
                const answer = await session.command({
                    path: { id: t.session },
                    body: { command, arguments: rest.join(" "), model },
                });
                return { error: answer.error, data: answer.data };
            }
            t.shown = [];
            t.answers = ((body.answers as string[] | undefined) ?? []).slice();
            const rpc = (
                t.pi as unknown as {
                    rpc: { sendCommand(m: string, p: Json, o?: Json): Promise<unknown> };
                }
            ).rpc;
            const sent = await rpc
                .sendCommand(
                    "prompt",
                    { message: line },
                    { timeoutMs: Number(body.timeoutMs ?? 60_000) },
                )
                .catch((error: unknown) => ({ failed: String(error) }));
            await Bun.sleep(Number(body.settleMs ?? 1_500));
            // An answer that the extension draws as an entry of the session reaches no event of the stream.
            const listed = (await rpc.sendCommand("get_entries", {}).catch(() => undefined)) as
                | { data?: { entries?: unknown[] } }
                | undefined;
            const drawn = (listed?.data?.entries ?? [])
                .map((entry) => JSON.stringify(entry))
                .filter((entry) => entry.includes("Eidnara"))
                .slice(-Number(body.entries ?? 1));
            return { sent, shown: t.shown, drawn };
        }
        case "use": {
            // Goes on with a session of OpenCode that an earlier run of the seat began.
            const t = terminal(body.name);
            t.session = String(body.session);
            return { session: t.session };
        }
        case "rpc": {
            const t = terminal(body.name);
            const rpc = (
                t.pi as unknown as { rpc: { sendCommand(m: string, p: Json): Promise<unknown> } }
            ).rpc;
            return rpc.sendCommand(String(body.method), (body.params as Json | undefined) ?? {});
        }
        case "state": {
            const t = terminal(body.name);
            return t.pi ? t.pi.getState() : { session: t.session };
        }
        case "new": {
            const t = terminal(body.name);
            if (t.oc) {
                // A folder below the root is a project of its own to OpenCode where one is given.
                t.session = await t.oc.createSession(
                    body.directory === undefined ? undefined : String(body.directory),
                );
                return { session: t.session };
            }
            const rpc = (
                t.pi as unknown as { rpc: { sendCommand(m: string, p?: Json): Promise<unknown> } }
            ).rpc;
            await rpc.sendCommand("new_session");
            return (t.pi as PiTestHarness).getState();
        }
        case "requests":
            return requests(terminal(body.name), String(body.needle), Number(body.since ?? 0));
        case "log": {
            const t = terminal(body.name);
            if (t.oc) return t.oc.diagnosticLog().slice(-Number(body.chars ?? 4_000));
            const file = join(t.own, "eidnara.log");
            return existsSync(file)
                ? readFileSync(file, "utf8").slice(-Number(body.chars ?? 4_000))
                : "";
        }
        case "close": {
            const t = terminal(body.name);
            terminals.delete(String(body.name));
            await (t.oc ?? t.pi)?.dispose();
            return "closed";
        }
        case "quit": {
            for (const [name, t] of terminals) {
                terminals.delete(name);
                await (t.oc ?? t.pi)?.dispose().catch(() => undefined);
            }
            setTimeout(() => process.exit(0), 200);
            return "bye";
        }
        default:
            throw new Error(`no act ${body.op}`);
    }
}

mkdirSync(CONTROL, { recursive: true });
const server = Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    idleTimeout: 255,
    async fetch(request) {
        try {
            const body = (await request.json()) as Json;
            return Response.json({ ok: await act(body) });
        } catch (error) {
            return Response.json({
                failed: error instanceof Error ? (error.stack ?? error.message) : String(error),
            });
        }
    },
});
writeFileSync(join(CONTROL, "port"), `${server.port}\n`);
console.log(`erase-walk: port ${server.port}, data root ${root.dataDir}, project ${root.workdir}`);
