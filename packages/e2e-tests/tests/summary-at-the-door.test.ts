/**
 * A long session of Pi whose history a daemon under a user of its own folds. Root starts that daemon, so what the daemon
 * needs for a model call comes by the README's two steps: the login writes `eidnara daemon start-file`, and root lays it.
 *
 * The daemon takes the summarizer's model from the login's own settings file, so the test writes one and takes it away. It
 * runs where `EIDNARA_E2E_DOOR`, and `EIDNARA_E2E_INSTALL` for other packages than the workspace's, are as `key-in-reach` has them, the pinned Pi and Node
 * are on the path, and `EIDNARA_E2E_LAY` is a shell command that hands its standard input to root's `own-user.sh models`
 * and has it laid. The model is the scripted Bedrock peer, whose keys are made up.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import {
    AWS_ENV,
    MODEL,
    MODEL_REF,
    type Peers,
    peerDiagnostics,
    served,
    startPeers,
    stopPeers,
    waitFor,
} from "../src/bedrock-peer/scenario";
import { installAt } from "../src/installed-release";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { createPiIsolatedEnv, type PiIsolatedEnv, REPO_ROOT } from "../src/pi-runner/spawn";

const { EIDNARA_E2E_DOOR: DOOR, EIDNARA_E2E_INSTALL: INSTALL, EIDNARA_E2E_LAY: LAY } = process.env;
const bedrockAt = ({ http1Url }: { http1Url: string }): Record<string, string> => ({
    ...AWS_ENV,
    AWS_ENDPOINT_URL_BEDROCK_RUNTIME: http1Url,
    AWS_BEDROCK_FORCE_HTTP1: "1",
});
const TURN_MS = 180_000;
const SUITE_TIMEOUT_MS = 600_000;

const packages = INSTALL
    ? installAt(INSTALL)
    : { cli: join(REPO_ROOT, "packages/cli/dist/index.js"), piDir: undefined };

describe.skipIf(!DOOR || !LAY)("a long session of Pi at the door", () => {
    const door = DOOR as string;
    let peers: Peers;
    let env: PiIsolatedEnv;
    let rpc: PiRpcClient;
    let session: string;
    const settings = join(homedir(), ".config", "eidnara", "eidnara.jsonc");
    let wroteSettings = false;
    const diagnostics = () =>
        `${peerDiagnostics(peers)}\npi stderr:\n${rpc?.getStderr().slice(-3_000)}`;
    const daemon = (): string => JSON.stringify(JSON.parse(readFileSync(door, "utf8")).daemon_id);

    async function prompt(message: string): Promise<void> {
        const end = rpc.waitForEvent((event) => event.type === "agent_end", {
            timeoutMs: TURN_MS,
            label: "agent_end",
        });
        await rpc.sendCommand("prompt", { message }, { timeoutMs: TURN_MS });
        await end;
    }

    async function status(): Promise<Record<string, unknown>> {
        const identity = { project_root: env.workdir, harness: "pi", session } as const;
        const target = { kind: "tool_provider", module_id: "context" } as const;
        const client = await HostClient.connect({
            connectionFile: door,
            identity,
            targetKind: "tool_provider",
        });
        try {
            const route = await client.routeOpen(target, identity);
            const body = { method: "session.status", session_id: session };
            return (await client.request(route, body)) as Record<string, unknown>;
        } finally {
            await client.closeAsync().catch(() => undefined);
        }
    }

    beforeAll(async () => {
        expect(existsSync(settings), `${settings} is there already`).toBe(false);
        mkdirSync(dirname(settings), { recursive: true });
        writeFileSync(settings, JSON.stringify({ history_summarizer: { model: MODEL_REF } }));
        wroteSettings = true;
        peers = await startPeers();
        const before = daemon();
        const written = spawnSync("node", [packages.cli, "daemon", "start-file"], {
            encoding: "utf8",
            env: {
                PATH: process.env.PATH,
                HOME: process.env.HOME,
                ...bedrockAt(peers.live),
            },
        });
        expect(written.status, written.stderr).toBe(0);
        // Without the files of Pi the daemon can have no copy to fold with.
        expect(written.stderr).toMatch(/^Pi: \//m);
        const laid = spawnSync("sh", ["-c", LAY as string], {
            input: written.stdout,
            encoding: "utf8",
        });
        expect(laid.status, laid.stderr).toBe(0);
        for (const secret of [AWS_ENV.AWS_SECRET_ACCESS_KEY, AWS_ENV.AWS_SESSION_TOKEN])
            expect(laid.stdout.includes(secret as string)).toBe(false);
        expect(laid.stdout).toContain(peers.live.http1Url);
        await waitFor(
            "the daemon that root has started with the file",
            () => {
                try {
                    return daemon() === before ? undefined : true;
                } catch {
                    return undefined;
                }
            },
            120_000,
            () => laid.stdout,
        );

        const own = createPiIsolatedEnv();
        env = { ...own, pluginDir: packages.piDir ?? own.pluginDir };
        rpc = new PiRpcClient({
            mockProviderURL: peers.sentinel.http1Url,
            env,
            // The login's own Pi, started as its user starts it: one that runs without the user's extensions does not say
            // where it calls a provider, and then the daemon calls none for it.
            command: realpathSync(execFileSync("sh", ["-c", "command -v pi"]).toString().trim()),
            modelContextLimit: 30_000,
            // By its environment alone, and at the daemon's own address: where the session's calls go elsewhere, the
            // daemon makes none for it.
            bedrock: { model: MODEL, env: bedrockAt(peers.live) },
            eidnaraConfig: {
                host: { connection_file: door },
                execute_threshold_percentage: 25,
                history_summarizer: { model: MODEL_REF },
                memory: { auto_capture: false, auto_search: { enabled: false } },
            },
        });
        await rpc.start();
        const state = await rpc.sendCommand<{ sessionId?: string }>("get_state");
        session = state.data?.sessionId as string;
        expect(session).toBeString();
    }, SUITE_TIMEOUT_MS);

    afterAll(async () => {
        await rpc?.shutdown().catch(() => undefined);
        await stopPeers(peers);
        if (env) rmSync(env.baseDir, { recursive: true, force: true });
        if (wroteSettings) rmSync(settings);
    });

    it(
        "is folded by the daemon's own copy of Pi, with the key and at the address that root laid",
        async () => {
            peers.live.conversationInputTokens = 3_000;
            for (let turn = 1; turn <= 10; turn += 1)
                await prompt(`history turn ${turn}: ${"ballast words ".repeat(400)}`);
            peers.live.conversationInputTokens = 27_000;
            await prompt(`history trigger: ${"ballast words ".repeat(400)}`);
            peers.live.conversationInputTokens = 500;
            await prompt("history follow-up");
            let seen: Record<string, unknown> = {};
            await waitFor(
                "a published history segment",
                async () => {
                    seen = await status();
                    return Number(seen.history_segment_count ?? 0) > 0 ? true : undefined;
                },
                120_000,
                () => `${JSON.stringify(seen.history_summarizer)}\n${diagnostics()}`,
            );
            // Pi itself asks for no summary, so the daemon's Pi did. The peer checks each signature against the key.
            expect(served(peers.live, "history_summarizer")).toBeGreaterThanOrEqual(1);
        },
        SUITE_TIMEOUT_MS,
    );
});
