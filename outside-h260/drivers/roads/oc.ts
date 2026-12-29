// Types sessions in OpenCode (mock model) against a running daemon, with the e2e harness of the repository `repo`.
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { log, type Root } from "./lib";

export interface Typed {
    n: number;
    session: string;
    workspace: string;
    texts: string[];
}

const NOUNS = ["pellam queue", "corvane ledger", "brindle export", "tamsin archive"];

/**
 * Starts OpenCode with the plugin of `repo` on the daemon of `root`, types `sessions` sessions of `messages`
 * messages over the workspaces `repos`, waits `settleMs`, and ends OpenCode. OpenCode's data home is the data root.
 */
export async function typeSessions(
    root: Root,
    repos: string[],
    tag: string,
    sessions: number,
    messages: number,
    config: Record<string, unknown>,
    repo = "/data/tsw/checkout",
    settleMs = 12_000,
): Promise<Typed[]> {
    const { RustTestHarness } = await import(join(repo, "packages/e2e-tests/src/rust-harness"));
    const host = { connectionFile: root.connectionFile, hostLog: () => "", stop: async () => undefined };
    const ocEnv = { configDir: join(root.base, `oc-${tag}/config`), dataDir: root.dataDir, cacheDir: join(root.base, `oc-${tag}/cache`), workdir: repos[0] as string };
    for (const dir of [ocEnv.configDir, ocEnv.cacheDir]) mkdirSync(dir, { recursive: true, mode: 0o700 });
    const h = await RustTestHarness.createWithHost({ env: ocEnv, modelContextLimit: 1_000_000, eidnaraConfig: config } as any, async () => host as any);
    const typed: Typed[] = [];
    try {
        for (let s = 0; s < sessions; s += 1) {
            const workspace = repos[s % repos.length] as string;
            const session = await h.createSession(workspace);
            const texts: string[] = [];
            for (let m = 0; m < messages; m += 1) {
                const say = `h260 ${tag} session ${String(s).padStart(2, "0")} message ${m}: the ${NOUNS[m % NOUNS.length]} was slow on day ${s * 10 + m}, I only mention it.`;
                await h.sendPrompt(session, say);
                texts.push(say);
            }
            typed.push({ n: s, session, workspace, texts });
        }
        log(`${tag} typed`, { sessions, messages: sessions * messages });
        await Bun.sleep(settleMs);
    } finally {
        await h.opencode.kill().catch(() => undefined);
        await h.mock.stop().catch(() => undefined);
    }
    return typed;
}
