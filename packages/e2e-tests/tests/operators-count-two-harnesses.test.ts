/**
 * Outside seat h422 (use, ergonomics; statement O5.1): the operator's count of an explicit write, read from a shell
 * with `eidnara projects`, across the two real harnesses on one daemon and one project. It stands on the seat's own
 * branch and belongs to no pull request.
 *
 * The agent of a real OpenCode session writes a note with `eidnara_memory`; the agent of a real Pi in the same
 * directory corrects it, is delivered the same call again, and asks again under a new call id. Behind each act the
 * operator's command is run from a process of its own with the daemon's data home, as a person runs it from a shell.
 * Then both harnesses are started in a subdirectory of the checkout, and each writes one note there.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { DEFAULT_MOCK_RESPONSE } from "../src/harness-primitives";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../src/pi-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { findToolResultText, runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();
const piPrereqs = detectPiPrereqs();
const active = prereqs.ok && piPrereqs.ok;

const CLI = resolve(import.meta.dir, "../../cli/dist/index.js");
const NOTE = "The wallabyquince service is deployed from the release branch.";
const CORRECTED = "The wallabyquince service is deployed from the main branch.";
const USAGE = {
    input_tokens: 2000,
    output_tokens: 20,
    cache_creation_input_tokens: 0,
    cache_read_input_tokens: 2000,
};
const idOf = (answer: string) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1] ?? "";

describe.skipIf(!active)("the operator's count of an explicit write, in OpenCode and in Pi", () => {
    let h: RustTestHarness<HermeticHostStack>;
    let mock: MockProvider;
    let mockURL: string;
    let piEnv: PiIsolatedEnv;
    let sub = "";

    /** A line for the seat's record, where `H422_RECORD` names a file. */
    const note = (line: string) => {
        if (process.env.H422_RECORD) appendFileSync(process.env.H422_RECORD, `${line}\n`);
    };

    /** `eidnara projects` from a process of its own with the daemon's data home: its lines on standard output. */
    function projects(label: string): string[] {
        const run = spawnSync(process.execPath, [CLI, "projects"], {
            env: {
                PATH: process.env.PATH ?? "",
                HOME: piEnv.baseDir,
                XDG_DATA_HOME: h.env.dataDir,
            },
            encoding: "utf8",
        });
        note(`## ${label}\n$ eidnara projects\n${run.stdout}${run.stderr}[status ${run.status}]`);
        expect(run.status, run.stderr).toBe(0);
        return run.stdout.trim().split("\n");
    }
    /** The one line of the command that names `path`, or "" where none does. */
    const lineOf = (lines: string[], path: string) =>
        lines.find((line) => line.startsWith(`${path}  directory: `)) ?? "";

    /** One call of the memory tool by the scripted model in an OpenCode session of its own, started in `directory`. */
    async function openCodeCalls(input: Record<string, unknown>, directory?: string) {
        const { resultText } = await runScriptedToolCall(h, await h.createSession(directory), {
            tool: "eidnara_memory",
            input,
            prompt: "Use the memory tool.",
        });
        h.resetMock();
        note(`OpenCode, eidnara_memory ${JSON.stringify(input)}\n  answer: ${resultText}`);
        return resultText;
    }

    /** Calls of the memory tool by the scripted model in one real Pi started in `directory`, each under its call id. */
    async function piCalls(
        directory: string,
        calls: { callId: string; input: Record<string, unknown> }[],
    ): Promise<string[]> {
        const rpc = new PiRpcClient({
            env: { ...piEnv, workdir: directory },
            mockProviderURL: mockURL,
            command: PI_CLI ?? undefined,
            extraEnv: { PWD: directory },
            eidnaraConfig: {
                host: { connection_file: h.host.connectionFile },
                memory: { enabled: true, auto_search: { enabled: false } },
            },
        });
        const answers: string[] = [];
        try {
            await rpc.start();
            for (const { callId, input } of calls) {
                mock.reset();
                let sent = false;
                mock.addMatcher(() => {
                    if (sent) return null;
                    sent = true;
                    return {
                        content: [{ type: "tool_use", id: callId, name: "eidnara_memory", input }],
                        stop_reason: "tool_use" as const,
                        usage: USAGE,
                    };
                });
                mock.setDefault({ text: "Done.", usage: USAGE });
                let begun = false;
                const off = rpc.onEvent((event) => {
                    if (event.type === "agent_start") begun = true;
                });
                const end = rpc.waitForEvent((event) => begun && event.type === "agent_end", {
                    timeoutMs: 120_000,
                    label: "agent_end",
                });
                end.catch(() => undefined);
                await rpc.sendCommand("prompt", { message: "Use the memory tool." });
                await end;
                off();
                const answer = findToolResultText({ mock }, callId) ?? "";
                note(
                    `Pi, eidnara_memory ${JSON.stringify(input)} toolCallId=${callId}\n  answer: ${answer}`,
                );
                answers.push(answer);
                projects(`behind Pi's call ${callId}`);
            }
        } finally {
            await rpc.shutdown().catch(() => undefined);
        }
        return answers;
    }

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost({ mockDefault: { text: "Done." } }, async (env) =>
            HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
            }),
        );
        mock = new MockProvider();
        mockURL = (await mock.start()).baseURL;
        mock.setDefault(DEFAULT_MOCK_RESPONSE);
        const own = createPiIsolatedEnv();
        noteFixtureRoot(own.baseDir);
        piEnv = { ...own, workdir: h.env.workdir };
        // The directory is a checkout with a subdirectory.
        mkdirSync(join(h.env.workdir, ".git"), { recursive: true });
        sub = join(h.env.workdir, "sub");
        mkdirSync(sub, { recursive: true });
    }, 600_000);

    afterAll(async () => {
        await mock?.stop();
        await h?.dispose();
        if (piEnv) removeFixtureRoot(piEnv.baseDir);
    });

    it("counts a note once across a write in OpenCode, its correction in Pi and the correction sent again", async () => {
        const root = h.env.workdir;
        const create = { action: "create", content: NOTE, category: "PROJECT_RULES" };
        const first = idOf(await openCodeCalls(create));
        expect(first).toMatch(/^mem_/);
        expect(lineOf(projects("behind OpenCode's create"), root)).toContain("memories stored: 1 ");

        const revise = {
            action: "revise",
            objectId: first,
            content: CORRECTED,
            category: "PROJECT_RULES",
            reason: "the branch was renamed",
        };
        const [applied, again, anew] = await piCalls(root, [
            { callId: "toolu_h422_revise", input: revise },
            { callId: "toolu_h422_revise", input: revise },
            { callId: "toolu_h422_revise_anew", input: revise },
        ]);
        expect(applied).toContain('"outcome":"applied"');
        expect(again).toBe(applied);
        expect(anew).toContain("the change stands, and nothing was written");
        expect(lineOf(projects("behind Pi's three sends of one correction"), root)).toContain(
            "memories stored: 1 ",
        );
    }, 600_000);

    it("shows one line with a path for the notes that both harnesses wrote from a subdirectory of the checkout", async () => {
        const root = h.env.workdir;
        const before = projects("before the subdirectory's writes");
        const stored = (lines: string[]) =>
            lines.reduce(
                (sum, line) => sum + Number(/memories stored: (\d+)/.exec(line)?.[1] ?? 0),
                0,
            );
        const wrote = await openCodeCalls(
            {
                action: "create",
                content: "The bilbyguava cache lives in sub/cache.",
                category: "ARCHITECTURE",
            },
            sub,
        );
        expect(idOf(wrote)).toMatch(/^mem_/);
        const behindOpenCode = projects("behind OpenCode's create from the subdirectory");
        const [piWrote] = await piCalls(sub, [
            {
                callId: "toolu_h422_sub",
                input: {
                    action: "create",
                    content: "The bilbyguava cache is cleared weekly.",
                    category: "PROJECT_RULES",
                },
            },
        ]);
        expect(idOf(piWrote)).toMatch(/^mem_/);
        const behind = projects("behind Pi's create from the subdirectory");
        expect(stored(behind)).toBe(stored(before) + 2);
        // Every memory is under a line that names a path, and the two notes are in the line of the checkout's root.
        expect(
            behindOpenCode.filter((line) => line.startsWith("project:")),
            behindOpenCode.join("\n"),
        ).toEqual([]);
        expect(
            behind.filter((line) => line.startsWith("project:")),
            behind.join("\n"),
        ).toEqual([]);
        expect(lineOf(behind, root), behind.join("\n")).toContain(
            `memories stored: ${Number(/memories stored: (\d+)/.exec(lineOf(before, root))?.[1] ?? 0) + 2} `,
        );
    }, 600_000);
});
