// Seat h351: one Pi user of an install made by the README's steps, with a file of settings of the seat's choosing.
// After `piUser` of packages/e2e-tests/src/installed-update.ts; it adds the settings and gives the RPC client out.
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import {
    AWS_ENV,
    isolateProviderEnv,
    MODEL,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import type { BedrockPeer } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/server";
import { Install } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import { createIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import {
    PiRpcClient,
    type PiRpcEvent,
} from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/rpc-client";
import {
    childEnv,
    createPiIsolatedEnv,
    type PiRunnerOptions,
    writeConfigs,
} from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";

export const INSTALL_DIR = "/data/tsw/tmp/h351-m5DNhH/install";
const TURN_MS = 300_000;

/** The install that `npm install` made, used where it stands. */
export class StandingInstall extends Install {
    package(name: string): string {
        return join(INSTALL_DIR, "node_modules/@eidnara", name);
    }
}

/** Leaves the children of this process nothing of the login's: no key, no Pi that it runs in, a home of their own. */
export function isolateLogin(): () => void {
    const restore = isolateProviderEnv();
    const home = mkdtempSync(join(tmpdir(), "h351-home-"));
    const saved = { ...process.env };
    for (const name of Object.keys(process.env)) if (/^PI_/.test(name)) delete process.env[name];
    process.env.HOME = home;
    return () => {
        Object.assign(process.env, saved);
        restore();
        rmSync(home, { recursive: true, force: true });
    };
}

export interface Sitting {
    rpc: PiRpcClient;
    sessionId: string;
    sessionFile: string;
    /** Each notice of Pi's and its extensions', in order. */
    told: string[];
    events: PiRpcEvent[];
    /** A message that starts a turn of the agent; answers behind the turn's end. */
    prompt(text: string): Promise<void>;
    /** A command that starts no turn; answers with the notices that came within `waitMs`. */
    command(text: string, waitMs?: number): Promise<string[]>;
    quit(): Promise<void>;
    stderr(): string;
}

export function piUser(
    install: Install,
    peer: BedrockPeer,
    command: string,
    eidnaraConfig: Record<string, unknown>,
    window = 30_000,
) {
    const { dataDir, workdir } = createIsolatedEnv();
    const env = { ...createPiIsolatedEnv(), dataDir, workdir, pluginDir: install.package("pi") };
    const options = (): PiRunnerOptions & { command: string } => ({
        mockProviderURL: "",
        env,
        command,
        modelContextLimit: window,
        bedrock: { model: MODEL, env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url } },
        eidnaraConfig,
    });
    let configured = false;
    return {
        dataDir,
        workdir,
        env,
        logFile: join(env.baseDir, "eidnara.log"),
        /** The variables of a Pi that this user starts by hand, as for `pi -p`. */
        childEnv: () => childEnv(env, options()),
        remove() {
            for (const dir of [env.baseDir, dirname(dataDir)])
                rmSync(dir, { recursive: true, force: true });
        },
        async open(sessionFile?: string): Promise<Sitting> {
            const told: string[] = [];
            const events: PiRpcEvent[] = [];
            if (!configured) writeConfigs(env, options());
            const rpc = new PiRpcClient({ ...options(), sessionFile, keepsConfigs: true });
            configured = true;
            rpc.onEvent((event) => {
                events.push(event);
                if (event.type !== "extension_ui_request") return;
                if (event.method === "notify") told.push(String(event.message));
                // A dialog of Pi's waits for its user. This user says yes to each, and the walk keeps what was asked.
                if (event.method === "confirm" || event.method === "select" || event.method === "input") {
                    told.push(`[dialog ${event.method}] ${JSON.stringify({ title: event.title, message: event.message, options: event.options })}`);
                    const answer =
                        event.method === "confirm"
                            ? { confirmed: true }
                            : event.method === "select"
                              ? { value: (event.options as string[] | undefined)?.[0] }
                              : { value: "yes" };
                    // biome-ignore lint/suspicious/noExplicitAny: the client keeps its child to itself
                    (rpc as any).process?.child?.stdin?.write(
                        `${JSON.stringify({ type: "extension_ui_response", id: event.id, ...answer })}\n`,
                    );
                }
            });
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>(
                "get_state",
                {},
                { timeoutMs: TURN_MS },
            );
            if (!data?.sessionId || !data.sessionFile) {
                await rpc.shutdown();
                throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-3000)}`);
            }
            return {
                rpc,
                sessionId: data.sessionId,
                sessionFile: data.sessionFile,
                told,
                events,
                stderr: () => rpc.getStderr(),
                quit: () => rpc.shutdown(30_000),
                async prompt(text) {
                    const end = rpc.waitForEvent(({ type }) => type === "agent_end", {
                        timeoutMs: TURN_MS,
                        label: "agent_end",
                    });
                    const [response] = await Promise.all([
                        rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }),
                        end,
                    ]);
                    if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
                },
                async command(text, waitMs = 8_000) {
                    const before = told.length;
                    const response = await rpc.sendCommand(
                        "prompt",
                        { message: text },
                        { timeoutMs: TURN_MS },
                    );
                    if (!response.success) throw new Error(`Pi took no command: ${response.error}`);
                    await Bun.sleep(waitMs);
                    return told.slice(before);
                },
            };
        },
    };
}
