// lib.ts: helpers of seat h181's lab steps, over the e2e package's own harness code.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { BindIdentity } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-client";
import type { ScriptedCapture } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/answers";
import { waitFor } from "/data/tsw/checkout/packages/e2e-tests/src/harness-primitives";
import type { PiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import type { IsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import type { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
import type { Talk } from "/data/tsw/checkout/packages/e2e-tests/src/standing-rules";

export function mkPiEnv(base: string, workdir: string): PiIsolatedEnv {
    const env = {
        baseDir: base,
        configDir: join(base, "config"),
        dataDir: join(base, "data"),
        cacheDir: join(base, "cache"),
        workdir,
        agentDir: join(base, ".pi", "agent"),
        pluginDir: join(base, ".pi", "agent", "extensions", "eidnara-pi"),
    };
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir, join(env.agentDir, "extensions")])
        mkdirSync(dir, { recursive: true });
    return env;
}

export function mkOcEnv(base: string, dataDir: string, workdir: string): IsolatedEnv {
    mkdirSync(base, { recursive: true, mode: 0o700 });
    const env = { configDir: join(base, "config"), dataDir, cacheDir: join(base, "cache"), workdir };
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir]) mkdirSync(dir, { recursive: true });
    return env;
}

export interface Typed {
    readonly typed: string;
    readonly capture?: ScriptedCapture;
}

/** Types each text in one new session of `talk` and waits until every message was read for memory. */
export async function typeAll(talk: Talk, texts: readonly string[], waitMs = 420_000): Promise<{ sessionId: string; status: unknown; ms: number }> {
    const started = Date.now();
    const sessionId = await talk.open();
    const identity = talk.identity(sessionId);
    for (const text of texts) await talk.prompt(text);
    const status = await waitFor(
        "each message read for memory",
        async () => {
            const status = await talk.host.contextRequest(identity, {
                method: "memory.capture.status",
                session_id: sessionId,
            });
            if (Number(status.failed) > 0) throw new Error(`a message was not read: ${JSON.stringify(status)}`);
            return status.pending === 0 && Number(status.completed) >= texts.length ? status : undefined;
        },
        waitMs,
        talk.diagnostics,
    );
    return { sessionId, status, ms: Date.now() - started };
}

/** Every row that `kernel.read` serves the explicit-search surface, ungated, for `identity`. */
export async function kernelRows(host: HermeticHostStack, identity: BindIdentity): Promise<unknown[]> {
    const read = await host.contextRequest(identity, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
    });
    return (read.rows ?? []) as unknown[];
}
