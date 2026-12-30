// Seat h351: one OpenCode user of the README's install. After `openCodeUser` of
// packages/e2e-tests/src/installed-update.ts; it gives the client out and takes a command's answer as it comes.
import { existsSync, readFileSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import {
    AWS_ENV,
    CREDENTIALS,
    MODEL,
    MODEL_REF,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import type { TlsFront } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/tls-front";
import type { Install } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import {
    createIsolatedEnv,
    spawnOpencode,
} from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";

// biome-ignore lint/suspicious/noExplicitAny: the SDK's client as it is
type Client = any;

export interface OcSitting {
    sessionId: string;
    /** The address of the OpenCode server of this sitting. */
    url: string;
    client: Client;
    told: string[];
    prompt(text: string): Promise<void>;
    /** One of the plugin's commands; what the request answered, its error text or its data. */
    command(name: string, args: string): Promise<string>;
    /** The session's messages with their parts, as OpenCode stores them. */
    messages(): Promise<unknown>;
    log(): string;
    close(): Promise<void>;
}

export function openCodeUser(
    install: Install,
    front: TlsFront,
    eidnaraConfig: Record<string, unknown>,
    window = 30_000,
) {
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
        async open(session?: string, keepsConfigs = false): Promise<OcSitting> {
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
                openCodeConfigExtra: process.env.H351_OC_MODEL ? { model: process.env.H351_OC_MODEL } : {},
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
                const client: Client = createOpencodeClient({ baseUrl: opencode.url });
                const query = { directory: env.workdir };
                const events = await client.event.subscribe({ query, signal: ended.signal });
                void (async () => {
                    for await (const { type, properties } of events.stream)
                        if (type === "tui.toast.show")
                            told.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
                })().catch(() => undefined);
                const id = session ?? (await client.session.create({ query })).data?.id;
                if (!id) throw new Error("OpenCode began no session");
                return {
                    sessionId: id,
                    url: opencode.url,
                    client,
                    told,
                    log,
                    close,
                    async prompt(text) {
                        const { error } = await client.session.prompt({
                            path: { id },
                            query,
                            body: {
                                model: { providerID: "amazon-bedrock", modelID: MODEL },
                                parts: [{ type: "text", text }],
                            },
                        });
                        if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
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
