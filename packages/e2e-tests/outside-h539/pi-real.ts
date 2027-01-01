/**
 * Outside seat h539 (explore, fields; O5.3): one conversation in a real Pi (the repository's pinned Pi in RPC mode,
 * the repository's plugin, the fixture daemon, a scripted provider), after seat h365's `outside-h365/real-pi.ts`
 * (the same pieces of the repository: `PiRpcClient`, `HermeticHostStack`, `MockProvider`). One prompt a turn with
 * about 2,000 tokens of ballast; the provider answers "ok" and counts what each request holds. The script prints,
 * behind each turn, what the provider was sent and the boundary that the daemon has rendered.
 *
 * The fixture takes its arm from `H539_UNDECLARED_ADVANCE`, and the client loses the answers that
 * `H539_LOSE_ADVANCING_ANSWERS` names (an instrument of the seat's branch); this process hands both on.
 * Run from packages/e2e-tests: H539_UNDECLARED_ADVANCE=<arm> [H539_LOSE_ADVANCING_ANSWERS=3:3] bun outside-h539/pi-real.ts
 *
 * No part of a tree that lands. The provider is a script; no model is called.
 */
import { existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { ballastProse } from "../src/ballast";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const arm = process.env.H539_UNDECLARED_ADVANCE ?? "(unset: held)";
const TURNS = Number(process.env.H539_TURNS ?? 36);
const FROM = Number(process.env.H539_PRINT_FROM ?? 17);
/** The tokens of ballast in each prompt. */
const BALLAST = Number(process.env.H539_BALLAST ?? 2_000);
/** The wait behind each turn before the next prompt, in milliseconds: the time a person takes to type. */
const THINK = Number(process.env.H539_THINK_MS ?? 300);
const modelContextLimit = 60_000;

mkdirSync(tmpdir(), { recursive: true });
const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h539-pi-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true, mode: 0o700 });

interface Asked {
    tokens: number;
    summaries: number;
    ranges: string;
    messages: number;
}
const asked: Asked[] = [];
let stack: HermeticHostStack | undefined;
let rpc: PiRpcClient | undefined;
const mock = new MockProvider();
const env = createPiIsolatedEnv();
let failed = false;
try {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: await buildDirectHostFixture(),
        startTimeoutMs: 120_000,
    });
    await awaitStore(stack, env.workdir);
    const { baseURL } = await mock.start();
    mock.addMatcher(({ system, tools, messages }) => {
        if (!Array.isArray(messages)) return null;
        const bytes = Buffer.byteLength(JSON.stringify({ system, tools, messages }));
        const tokens = Math.ceil(bytes / 4);
        const whole = JSON.stringify(messages);
        const headings = [...whole.matchAll(/## (\d+-\d+) ·/g)].map((match) => match[1] as string);
        asked.push({
            tokens,
            summaries: whole.includes("<session-history") ? headings.length : -1,
            ranges: headings.length > 0 ? `${headings[0]}..${headings.at(-1)}` : "-",
            messages: messages.length,
        });
        return { text: "ok", usage: { input_tokens: tokens, output_tokens: 10 } };
    });
    mock.setDefault({ text: "ok", usage: { input_tokens: 1_000, output_tokens: 10 } });
    rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        modelContextLimit,
        eidnaraConfig: {
            host: { connection_file: stack.connectionFile },
            execute_threshold_percentage: 65,
            history_summarizer: { model: "fixture/deterministic" },
            memory: {
                enabled: true,
                auto_capture: false,
                auto_search: { enabled: false },
                git_commit_indexing: { enabled: false },
            },
        },
    });
    await rpc.start();
    const client = rpc;
    const host = stack;
    const command = async (name: string, params: Record<string, unknown> = {}): Promise<unknown> =>
        requireSuccessfulResponse(await client.sendCommand(name, params, { timeoutMs: 120_000, label: name }));
    const prompt = async (text: string): Promise<void> => {
        let started = false;
        const off = client.onEvent((event: PiRpcEvent) => {
            if (event.type === "agent_start") started = true;
        });
        const ended = client.waitForEvent((event) => started && event.type === "agent_end", {
            timeoutMs: 120_000,
            label: "agent_end",
        });
        try {
            await command("prompt", { message: text });
            await ended;
        } finally {
            off();
        }
    };
    const state = (await command("get_state")) as { sessionId?: string };
    const identity = { project_root: env.workdir, harness: "pi", session: String(state.sessionId) };
    const rendered = async (): Promise<string> => {
        try {
            const page = (await host.contextRequest(
                identity,
                { method: "transform.boundary", session_id: identity.session },
                4_000,
            )) as { anchors?: { sequence: number }[] };
            const status = (await host.contextRequest(
                identity,
                { method: "session.status", session_id: identity.session, include_history_segments_after_seq: -1 },
                4_000,
            )) as { history_segments?: unknown[] };
            const newest = page.anchors?.[0];
            return `${newest ? `seq ${newest.sequence}` : "none"}, stored segments ${status.history_segments?.length ?? "?"}`;
        } catch (error) {
            return `not read: ${String(error).slice(0, 80)}`;
        }
    };
    for (let turn = 1; turn <= TURNS; turn += 1) {
        await host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const before = asked.length;
        await prompt(`turn ${turn}: ${ballastProse(BALLAST)}`);
        await Bun.sleep(THINK);
        if (turn < FROM) continue;
        const requests =
            asked
                .slice(before)
                .map(
                    (each) =>
                        `${each.tokens} tokens, ${each.messages} messages, ${each.summaries < 0 ? "no history block" : `${each.summaries} summaries (${each.ranges})`}`,
                )
                .join(" || ") || "no request reached the provider";
        console.log(`h539pi arm=${arm} turn ${turn} | provider: ${requests} | daemon rendered: ${await rendered()}`);
    }
    // The plugin's own lines of its passes, from its log: the last twelve, which are those of the turns around the loss.
    if (process.env.H539_PASS_LINES === "1") {
        const log = join(env.baseDir, "eidnara.log");
        const passes = existsSync(log)
            ? readFileSync(log, "utf8")
                  .split("\n")
                  .filter((line) => line.includes("rust pass:"))
            : [];
        console.log(`h539pi arm=${arm} the plugin logged ${passes.length} passes; the last of them:`);
        for (const line of passes.slice(-Number(process.env.H539_PASS_TAIL ?? "12"))) {
            const told = /decision=\S+|served_from=\S+|applied=\S+|row_version=\S+|in=\d+|out=\d+/g;
            console.log(`h539pi arm=${arm}   pass: ${(line.match(told) ?? []).join(" ")}`);
        }
    }
} catch (error) {
    failed = true;
    console.log(`h539pi arm=${arm} failed: ${(error as Error).message.slice(0, 600)}`);
} finally {
    await rpc?.shutdown().catch(() => undefined);
    await mock.stop().catch(() => undefined);
    await stack?.stop().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
    rmSync(hostRoot, { recursive: true, force: true });
}
process.exit(failed ? 1 : 0);
