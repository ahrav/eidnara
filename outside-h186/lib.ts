// lib.ts: helpers of seat h186's runs, over the e2e package's own harness code (after h181's lab).
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import type { IsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn";
import type { PiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import type { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";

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

export function mkOcEnv(base: string, workdir: string): IsolatedEnv {
    mkdirSync(base, { recursive: true, mode: 0o700 });
    const env = { configDir: join(base, "config"), dataDir: join(base, "data"), cacheDir: join(base, "cache"), workdir };
    for (const dir of [env.configDir, env.dataDir, env.cacheDir, workdir, join(env.dataDir, "eidnara")])
        mkdirSync(dir, { recursive: true });
    return env;
}

export interface Identity {
    project_root: string;
    harness: string;
    session: string;
}

/** Every row that `kernel.read` serves the explicit-search surface, ungated, for `identity`. */
export async function kernelRows(host: HermeticHostStack, identity: Identity): Promise<any[]> {
    const read = await host.contextRequest(identity as never, {
        method: "kernel.read",
        session_id: identity.session,
        project_root: identity.project_root,
        surface: "explicit_search",
        gated: false,
    });
    return (read.rows ?? []) as any[];
}

export async function captureStatus(host: HermeticHostStack, identity: Identity): Promise<any> {
    return host.contextRequest(identity as never, { method: "memory.capture.status", session_id: identity.session });
}

export const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
