/**
 * Outside seat h422 (use, ergonomics; statement O5.1): three places where the operator cannot read an explicit write
 * or a correction from `eidnara projects`. Each test states what a person expects of the line and fails at the tip
 * `4a6ff1b9eb`. It stands on the seat's own branch and belongs to no pull request.
 *
 * Real Pi in RPC mode over the fixture daemon, with the suite's mock provider in the model's place; the operator's
 * commands are `packages/cli/dist/index.js` under the `node` of the path, as its own first line asks, and `eidnara-host`
 * (a release build, or the file that `H422_EIDNARA_HOST` names), each in a process of its own with the daemon's data
 * home.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { findToolResultText } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";

const CLI = resolve(import.meta.dir, "../../cli/dist/index.js");
const HOST_BIN =
    process.env.H422_EIDNARA_HOST ??
    resolve(import.meta.dir, "../../../target/release/eidnara-host");
const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok && existsSync(CLI) && existsSync(HOST_BIN);

const USAGE = {
    input_tokens: 2000,
    output_tokens: 20,
    cache_creation_input_tokens: 0,
    cache_read_input_tokens: 2000,
};
const idOf = (answer: string) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(answer)?.[1] ?? "";

describe.skipIf(!active)("what the operator cannot read from eidnara projects", () => {
    let root: string | undefined;
    let dataDir = "";
    let host: HermeticHostStack | undefined;
    let mock: MockProvider | undefined;
    let mockURL = "";
    let piEnv: PiIsolatedEnv | undefined;

    /** The operator's shell: the daemon's data home and nothing else of this process. */
    const shell = () => ({
        PATH: process.env.PATH ?? "",
        HOME: piEnv?.baseDir ?? "",
        XDG_DATA_HOME: dataDir,
    });
    /** `eidnara projects`: its lines on standard output. */
    function projects(): string[] {
        const run = spawnSync("node", [CLI, "projects"], {
            env: shell(),
            encoding: "utf8",
        });
        expect(run.status, run.stderr).toBe(0);
        return run.stdout.trim().split("\n");
    }
    const lineOf = (lines: string[], path: string) =>
        lines.find((line) => line.startsWith(`${path}  directory: `)) ?? "";
    /** `eidnara-host <args>`: what it printed on standard output. */
    function hostRuns(args: string[]): string {
        const run = spawnSync(HOST_BIN, args, { env: shell(), encoding: "utf8" });
        expect(run.status, run.stderr).toBe(0);
        return run.stdout;
    }
    /** Whether a file under the data home holds `word`. */
    function storeHolds(word: string): boolean {
        return readdirSync(dataDir, { recursive: true, encoding: "utf8" }).some((name) => {
            const file = join(dataDir, name);
            return statSync(file).isFile() && readFileSync(file).includes(word);
        });
    }

    /** Calls of the memory tool by the scripted model in one real Pi started in `directory`. */
    async function piCalls(
        directory: string,
        inputs: Record<string, unknown>[],
    ): Promise<string[]> {
        if (!host || !mock || !piEnv) throw new Error("the fixture was not started");
        const rpc = new PiRpcClient({
            env: { ...piEnv, workdir: directory },
            mockProviderURL: mockURL,
            extraEnv: { PWD: directory },
            eidnaraConfig: { host: { connection_file: host.connectionFile } },
        });
        const answers: string[] = [];
        try {
            await rpc.start();
            for (const [at, input] of inputs.entries()) {
                const callId = `toolu_h422_${Date.now()}_${at}`;
                // A later call can name the object that an earlier one of this list was answered with.
                const filled = JSON.parse(
                    JSON.stringify(input).replace("${first}", idOf(answers[0] ?? "")),
                );
                mock.reset();
                let sent = false;
                mock.addMatcher(() => {
                    if (sent) return null;
                    sent = true;
                    return {
                        content: [
                            { type: "tool_use", id: callId, name: "eidnara_memory", input: filled },
                        ],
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
                answers.push(findToolResultText({ mock }, callId) ?? "");
            }
        } finally {
            await rpc.shutdown().catch(() => undefined);
        }
        return answers;
    }

    /** A directory that is a Git checkout of its own. */
    function checkout(path: string): string {
        mkdirSync(path, { recursive: true });
        git(path, ["init", "-q"]);
        return path;
    }

    beforeAll(async () => {
        root = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h422-"))));
        dataDir = join(root, "data");
        host = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
        });
        await awaitStore(host, root);
        mock = new MockProvider();
        mockURL = (await mock.start()).baseURL;
        piEnv = createPiIsolatedEnv();
        noteFixtureRoot(piEnv.baseDir);
    }, 900_000);

    afterAll(async () => {
        try {
            await mock?.stop();
        } finally {
            await host?.stop();
        }
        if (piEnv) removeFixtureRoot(piEnv.baseDir);
        if (root) removeFixtureRoot(root);
    });

    it("does not read 0 for a project whose archived note still has its text in the store", async () => {
        if (!root) throw new Error("no root");
        const project = checkout(join(root, "archived"));
        const [created, archived] = await piCalls(project, [
            {
                action: "create",
                content: "The quokkaberry cluster is reached through bastion-7.",
                category: "CONFIG_VALUES",
            },
            { action: "archive", objectId: "${first}", reason: "wrong" },
        ]);
        expect(idOf(created)).toMatch(/^mem_/);
        // The tool's own words: the archive hides the memory, and its text stays stored until the user erases it.
        expect(archived).toContain("Its text stays stored until the user erases it.");
        expect(storeHolds("quokkaberry")).toBe(true);
        const line = lineOf(projects(), project);
        expect(line, "the project has a line").not.toBe("");
        // "memories stored" is "what is stored" (README, wire Section 7.24): a stored text is counted, or named beside the count.
        expect(line).not.toContain("memories stored: 0  waiting: none");
    }, 600_000);

    it("reaches the memories of a nested checkout by the advice that the command prints for a gone directory", async () => {
        if (!root) throw new Error("no root");
        const outer = checkout(join(root, "outer"));
        const inner = checkout(join(outer, "inner"));
        const [created] = await piCalls(inner, [
            {
                action: "create",
                content: "The pademelonkiwi job runs nightly.",
                category: "PROJECT_RULES",
            },
        ]);
        expect(idOf(created)).toMatch(/^mem_/);
        expect(lineOf(projects(), inner)).toContain("directory: here  memories stored: 1 ");

        renameSync(inner, join(root, "inner-moved"));
        const gone = projects();
        const at = gone.indexOf(lineOf(gone, inner));
        expect(gone[at]).toContain("directory: gone  memories stored: 1 ");
        const advice = gone[at + 1];
        expect(advice).toContain("An empty directory at that path");
        // The advice is followed to the letter, and only where it asks for more than the directory is more made.
        mkdirSync(inner);
        if (advice.includes(".git")) mkdirSync(join(inner, ".git"));
        const shown = JSON.parse(
            hostRuns(["workspace", "show", "--workspace", "any", "--directory", inner]),
        );
        expect(shown, `the advice was: ${advice}`).toMatchObject({ memories: 1, root: inner });
    }, 600_000);

    it("names by its path a project that a host with tool access alone wrote to by its directory", async () => {
        if (!root) throw new Error("no root");
        const project = checkout(join(root, "tool-only"));
        writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
        const statement = {
            workspace: "any",
            directory: project,
            existing_project: true,
            write: {
                put: {
                    name: "h422",
                    memory: {
                        category: "FACT",
                        summary: "The dunnartpear index is rebuilt on deploy.",
                        rationale: "",
                        source_kind: "assistant",
                        lineage: "eidnara_memory",
                    },
                },
            },
        };
        expect(hostRuns(["gateway", "--seed", JSON.stringify(statement)])).toContain(
            '"object_id":"mem_',
        );
        const shown = JSON.parse(
            hostRuns(["workspace", "show", "--workspace", "any", "--directory", project]),
        );
        expect(shown).toMatchObject({ memories: 1, root: project });
        // The write named the directory, and the store's own `workspace show` prints it as the root. The operator finds
        // the project by that path: in a line of the list, or in the line that the command prints for the directory.
        const lines = projects();
        const asked = spawnSync("node", [CLI, "projects", "--directory", project], {
            env: shell(),
            encoding: "utf8",
        });
        const named = [...lines, ...(asked.status === 0 ? asked.stdout.split("\n") : [])].find(
            (line) => line.startsWith(`${project}  `) && line.includes("memories stored: 1 "),
        );
        expect(
            named,
            `${lines.join("\n")}\n--directory: status ${asked.status}: ${asked.stdout}${asked.stderr}`,
        ).toBeDefined();
    }, 600_000);
});
