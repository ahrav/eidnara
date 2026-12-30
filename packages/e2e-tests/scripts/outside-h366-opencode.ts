/**
 * Outside seat h366 (explore, system; statement O2.5). OpenCode's server for the seat's walk "the name out again": it
 * is started anew at each change of the name, as the README asks, over one isolated home; after the walk of the
 * outside seat h359 that goes the opposite way. No gate and no lane runs it.
 */

import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { opencodeTalk } from "../src/bedrock-peer/opencode-talk";
import type { BedrockProduct } from "../src/bedrock-peer/product";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../src/bedrock-peer/scenario";
import { type IsolatedEnv, spawnOpencode } from "../src/opencode-runner/spawn";
import type { HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { memoryBlock, requestsFor } from "../src/standing-rules";

export interface Served {
    /** Begins a session of the project and returns its id. */
    open(): Promise<string>;
    /** Types `text` in the session `id`, which can be one of an earlier server, and returns the block of its request. */
    say(id: string, text: string): Promise<string>;
    end(): Promise<void>;
}

/** A starter of OpenCode's server over `env`, with `principal` in the user's file of Eidnara or with no name there. */
export function servers(
    product: BedrockProduct,
    host: HermeticHostStack,
    env: IsolatedEnv,
    own: string,
) {
    const { live, sentinel } = product.peers;
    const home = dirname(env.dataDir);
    const log = join(own, "plugin.log");
    const extraEnv = {
        ...AWS_ENV,
        PWD: env.workdir,
        HOME: home,
        OPENCODE_TEST_HOME: home,
        XDG_STATE_HOME: join(home, "state"),
        EIDNARA_LOG_PATH: log,
    };
    let logged = 0;
    /** The plugin's log since the last reading: its lines on capture, a refusal or a name. */
    const logSince = (): string => {
        const lines = existsSync(log) ? readFileSync(log, "utf8").split("\n") : [];
        const fresh = lines.slice(logged);
        logged = lines.length;
        const kept = fresh.filter((line) =>
            /mismatch|another folder|refus|not queued|principal|foreign/i.test(line),
        );
        return kept.map((line) => line.slice(0, 400)).join("\n") || "(no such line)";
    };
    const serve = async (principal?: string): Promise<Served> => {
        const opencode = await spawnOpencode({
            mockProviderURL: sentinel.http1Url,
            existingEnv: env,
            userHostConnectionFile: host.connectionFile,
            bedrock: {
                baseURL: live.http1Url,
                region: CREDENTIALS.region,
                model: MODEL,
                anthropicSentinelURL: sentinel.http1Url,
            },
            eidnaraConfig: {
                ...(principal ? { principal } : {}),
                history_summarizer: { model: MODEL_REF },
                memory: { auto_capture: true, auto_search: { enabled: false } },
            },
            extraEnv,
        });
        const talk = await opencodeTalk(product.peers, opencode.env, host, opencode).catch(
            async (error) => {
                await opencode.kill();
                throw error;
            },
        );
        const { createOpencodeClient } = await import("@opencode-ai/sdk");
        const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as {
            session: { prompt(args: unknown): Promise<{ error?: unknown }> };
        };
        const say = async (id: string, text: string): Promise<string> => {
            const { error } = await client.session.prompt({
                path: { id },
                signal: AbortSignal.timeout(180_000),
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                },
            });
            const [request] = requestsFor(live, text).slice(-1);
            const failed = error ? `prompt failed: ${JSON.stringify(error).slice(0, 600)}\n` : "";
            return `${failed}block of its request: ${request ? memoryBlock(request) || "(no block)" : "(no request)"}`;
        };
        return { open: () => talk.open(), say, end: opencode.kill };
    };
    return { serve, logSince };
}
