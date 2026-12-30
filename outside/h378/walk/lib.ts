// Seat h378 (use, usability; O5.3): one OpenCode user of the README's install, who can be asked a question by the
// agent's `question` tool and answers it as OpenCode's own clients do (POST /question/<id>/reply).
// After seat h351's walk/oc-user.ts and walk/pi-user.ts (borrowed and said so in the bet). No part of a tree that a ticket lands.
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
    AWS_ENV,
    CREDENTIALS,
    isolateProviderEnv,
    MODEL,
    MODEL_REF,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import type { TlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import { Install } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import {
    createIsolatedEnv,
    spawnOpencode,
} from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";

export const INSTALL_DIR = process.env.H378_INSTALL ?? "/data/tsw/tmp/h378.Y28aEd/install";
export { CREDENTIALS, MODEL, MODEL_REF };

/** The install that `npm install` made by the README's steps, used where it stands. */
export class StandingInstall extends Install {
    package(name: string): string {
        return join(INSTALL_DIR, "node_modules/@eidnara", name);
    }
}

/** Leaves the children of this process nothing of the login's: no key, no Pi that it runs in, a home of their own. */
export function isolateLogin(): () => void {
    const restore = isolateProviderEnv();
    const home = mkdtempSync(join(tmpdir(), "h378-home-"));
    const saved = { ...process.env };
    for (const name of Object.keys(process.env)) if (/^PI_/.test(name)) delete process.env[name];
    process.env.HOME = home;
    return () => {
        Object.assign(process.env, saved);
        restore();
        rmSync(home, { recursive: true, force: true });
    };
}

// biome-ignore lint/suspicious/noExplicitAny: the SDK's client and OpenCode's JSON as they are
type Any = any;

export interface Asked {
    id: string;
    sessionID: string;
    questions: { question: string; header: string; options: { label: string; description: string }[]; multiple?: boolean; custom?: boolean }[];
}

export interface OcSitting {
    sessionId: string;
    url: string;
    client: Any;
    told: string[];
    /** A typed message; answers behind the agent's turn. */
    prompt(text: string, parts?: Any[]): Promise<void>;
    /** A typed message during whose turn the agent asks; `answer` gets what the person is shown and gives the answers, or `null` to dismiss. */
    promptAsked(text: string, answer: (asked: Asked) => string[][] | null | Promise<string[][] | null>, permit?: (request: Any) => { reply: "once" | "always" | "reject"; message?: string }): Promise<Any[]>;
    command(name: string, args: string): Promise<string>;
    messages(): Promise<Any>;
    /** GET or POST on the server of this sitting, as OpenCode's own clients send it. */
    http(method: string, path: string, body?: unknown): Promise<{ status: number; text: string }>;
    log(): string;
    close(): Promise<void>;
}

export function openCodeUser(install: Install, front: TlsFront, eidnaraConfig: Record<string, unknown>, window = 30_000) {
    const env = createIsolatedEnv();
    const base = dirname(env.dataDir);
    let opened = 0;
    return {
        dataDir: env.dataDir,
        workdir: env.workdir,
        base,
        remove: () => rmSync(base, { recursive: true, force: true }),
        configFile: join(env.configDir, "eidnara", "eidnara.jsonc"),
        env,
        async open(session?: string, keepsConfigs = false, extraConfig: Record<string, unknown> = {}): Promise<OcSitting> {
            opened += 1;
            const logFile = join(base, `eidnara-${opened}.log`);
            const told: string[] = [];
            const opencode = await spawnOpencode({
                mockProviderURL: "",
                existingEnv: env,
                provisionHost: false,
                keepsConfigs,
                pluginEntry: install.package("opencode"),
                modelContextLimit: window,
                bedrock: { region: CREDENTIALS.region, model: MODEL },
                eidnaraConfig,
                openCodeConfigExtra: extraConfig,
                extraEnv: { ...AWS_ENV, ...front.env, EIDNARA_LOG_PATH: logFile },
            });
            const log = () =>
                `${opencode.stderr().slice(-3_000)}\n${existsSync(logFile) ? readFileSync(logFile, "utf8").slice(-8_000) : ""}`;
            const ended = new AbortController();
            const close = async (): Promise<void> => {
                ended.abort();
                await opencode.kill();
            };
            try {
                const { createOpencodeClient } = await import(
                    "/data/tsw/checkout/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js"
                );
                const client: Any = createOpencodeClient({ baseUrl: opencode.url });
                const query = { directory: env.workdir };
                const events = await client.event.subscribe({ query, signal: ended.signal });
                void (async () => {
                    for await (const { type, properties } of events.stream)
                        if (type === "tui.toast.show") told.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
                })().catch(() => undefined);
                const id = session ?? (await client.session.create({ query })).data?.id;
                if (!id) throw new Error("OpenCode began no session");
                const where = `directory=${encodeURIComponent(env.workdir)}`;
                const http = async (method: string, path: string, body?: unknown) => {
                    const response = await fetch(`${opencode.url}${path}${path.includes("?") ? "&" : "?"}${where}`, {
                        method,
                        headers: body === undefined ? {} : { "content-type": "application/json" },
                        body: body === undefined ? undefined : JSON.stringify(body),
                    });
                    return { status: response.status, text: await response.text() };
                };
                const prompt = async (text: string, parts?: Any[]) => {
                    const { error } = await client.session.prompt({
                        path: { id },
                        query,
                        body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: parts ?? [{ type: "text", text }] },
                    });
                    if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
                };
                return {
                    sessionId: id,
                    url: opencode.url,
                    client,
                    told,
                    log,
                    close,
                    http,
                    prompt,
                    async promptAsked(text, answer, permit) {
                        const seen: Any[] = [];
                        let done = false;
                        const turn = prompt(text).finally(() => {
                            done = true;
                        });
                        const answered = new Set<string>();
                        for (const end = Date.now() + 240_000; !done && Date.now() < end; await Bun.sleep(300)) {
                            if (permit) {
                                const pending = await http("GET", "/permission");
                                if (pending.status === 200)
                                    for (const request of JSON.parse(pending.text) as Any[]) {
                                        if (answered.has(request.id)) continue;
                                        answered.add(request.id);
                                        const reply = permit(request);
                                        seen.push({ permission: request, reply });
                                        const sent = await http("POST", `/permission/${request.id}/reply`, reply);
                                        if (sent.status !== 200) throw new Error(`the permission reply was not taken: ${sent.status} ${sent.text}`);
                                    }
                            }
                            const { status, text: body } = await http("GET", "/question");
                            if (status !== 200) continue;
                            for (const asked of JSON.parse(body) as Asked[]) {
                                if (asked.sessionID !== id && !answered.has(asked.id)) seen.push(asked);
                                if (answered.has(asked.id)) continue;
                                answered.add(asked.id);
                                if (asked.sessionID === id) seen.push(asked);
                                const answers = await answer(asked);
                                const reply =
                                    answers === null
                                        ? await http("POST", `/question/${asked.id}/reject`)
                                        : await http("POST", `/question/${asked.id}/reply`, { answers });
                                if (reply.status !== 200) throw new Error(`the answer was not taken: ${reply.status} ${reply.text}`);
                            }
                        }
                        await turn;
                        return seen;
                    },
                    async command(name, args) {
                        const { error, data } = await client.session.command({
                            path: { id },
                            query,
                            body: { command: name, arguments: args, model: MODEL_REF },
                        });
                        return typeof error === "string"
                            ? error
                            : `[no error text] error=${JSON.stringify(error)} data=${JSON.stringify(data)?.slice(0, 2000)}`;
                    },
                    async messages() {
                        return (await client.session.messages({ path: { id }, query })).data;
                    },
                };
            } catch (error) {
                await close().catch(() => undefined);
                throw new Error(`${error}\n${log()}`, { cause: error });
            }
        },
    };
}
