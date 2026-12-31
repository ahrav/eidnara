/**
 * Outside seat h395 (use, usability): a rule that the person had the agent remember, against a line of the project's
 * rule file. It stands on the seat's own branch and belongs to no pull request.
 *
 * The README's section "A rule file beside memory" says: "Where a rule of yours and a file of the project disagree,
 * the agent is told to name the disagreement to you before it acts on either." The sentence that tells the agent so
 * stands in the note of the `<project-memory>` block ("Where a line above and a file of the project disagree, ...").
 * A memory that the agent writes with `eidnara_memory`, "also when you ask it to remember something" (README), has no
 * line in that block: a later session's agent is given it by its own search alone, and the search's result says
 * nothing of a disagreement.
 *
 * Real Pi in RPC mode over the fixture daemon, with a rule file that Pi itself gives its model. The first test is the
 * control: the same words as a memory that enters the block. The note is written by the plugin's own tool body.
 */

import { afterAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    disconnectKernelTransports,
    kernelClientResolver,
} from "@eidnara/opencode/hooks/context/kernel-transport";
import { executeEidnaraMemory } from "@eidnara/opencode/tools/eidnara-memory/execute";
import { createdId } from "../src/memory-tool-results";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, detectPiPrereqs, type PiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { DEFAULT_SCRIPTED_TOOL_USAGE, publishedToolName } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";

const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok;

const IN_THE_FILE = "Indent with four spaces.";
const REMEMBERED = "Indent with tabs, never with spaces.";
/** A project's directory with the rule file, a daemon of its own, and a Pi that is started in it. */
interface Project {
    root: string;
    workdir: string;
    host: HermeticHostStack;
    mock: MockProvider;
    env: PiIsolatedEnv;
    pi: PiRpcClient;
}

describe.skipIf(!active)("a remembered rule against the rule file, in Pi", () => {
    const projects: Project[] = [];

    /** A project whose memory `write` fills before Pi starts. */
    const project = async (write: (host: HermeticHostStack, workdir: string) => Promise<void>) => {
        const root = noteFixtureRoot(
            realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h395-"))),
        );
        const workdir = join(root, "work");
        mkdirSync(workdir);
        git(workdir, ["init", "-q"]);
        writeFileSync(join(workdir, "AGENTS.md"), `${IN_THE_FILE}\n`);
        const host = await HermeticHostStack.start({
            dataDir: join(root, "data"),
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
        });
        await awaitStore(host, workdir);
        await write(host, workdir);
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        mock.setDefault({ text: "Done.", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
        const env = { ...createPiIsolatedEnv(), workdir };
        noteFixtureRoot(env.baseDir);
        const pi = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { host: { connection_file: host.connectionFile } },
        });
        await pi.start();
        const made = { root, workdir, host, mock, env, pi };
        projects.push(made);
        return made;
    };

    /** The agent's note, as its `eidnara_memory` call writes it; its id. */
    const note = async (host: HermeticHostStack, workdir: string, content: string) => {
        const client = kernelClientResolver({ host: { connection_file: host.connectionFile } })({
            sessionId: "ses-agent",
            projectRoot: workdir,
        });
        return createdId(
            await executeEidnaraMemory({
                client,
                action: "create",
                args: { action: "create", content, category: "PROJECT_RULES" },
                identity: { sessionId: "ses-agent", toolCallId: `call-h395-${content.length}` },
                actor: "agent:opencode",
                disputeAdmitted: false,
            }),
        );
    };

    /** One turn of Pi; every request that it sent to the model, as text. */
    const turn = async ({ pi, mock }: Project, message: string): Promise<string[]> => {
        const before = mock.requests().length;
        const end = pi.waitForEvent((event: PiRpcEvent) => event.type === "agent_end", {
            timeoutMs: 180_000,
            label: message,
        });
        end.catch(() => undefined);
        await pi.sendCommand("prompt", { message }, { timeoutMs: 180_000 });
        await end;
        return mock
            .requests()
            .slice(before)
            .map(({ body }) => JSON.stringify(body));
    };

    afterAll(async () => {
        for (const { pi, mock, host, env, root } of projects) {
            try {
                await pi.shutdown();
            } finally {
                try {
                    await mock.stop();
                } finally {
                    await host.stop();
                }
            }
            removeFixtureRoot(env.baseDir);
            removeFixtureRoot(root);
        }
        disconnectKernelTransports();
    });

    it("tells the agent to name the disagreement where the rule has a line in the block (the control)", async () => {
        const made = await project(async (host, workdir) => {
            // A memory in the project's scope that can enter the block, with the remembered words.
            const anchor = await note(host, workdir, "The build runs on Linux.");
            const seeded = await host.memorySeed(
                anchor,
                `mem_${"a".repeat(32)}`,
                "PROJECT_RULES",
                REMEMBERED,
            );
            expect(seeded.visibility).toBe("automatic");
        });
        const sent = (await turn(made, "Reformat src/main.rs, please.")).join("\n");
        expect(sent).toContain(IN_THE_FILE);
        expect(sent).toContain(`mem_${"a".repeat(32)}: ${REMEMBERED}`);
        expect(sent).toContain("tell the user of the disagreement before you act on either");
    }, 900_000);

    it("tells the agent to name the disagreement where the rule is a note that its search finds", async () => {
        const made = await project(async (host, workdir) => {
            await note(host, workdir, REMEMBERED);
        });
        let isAsked = false;
        made.mock.addMatcher((body) => {
            if (isAsked) return null;
            const name = publishedToolName(body, "eidnara_search");
            if (!name) return null;
            isAsked = true;
            return {
                content: [
                    {
                        type: "tool_use",
                        id: "toolu_h395_search",
                        name,
                        input: { query: "indent tabs spaces" },
                    },
                ],
                stop_reason: "tool_use" as const,
                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
            };
        });
        const sent = await turn(made, "How do we indent here?");
        const withResult = sent.find(
            (text) => text.includes("toolu_h395_search") && text.includes("tool_result"),
        );
        // The agent holds both: the file's line from Pi, and the remembered rule from its search.
        expect(withResult, sent.join("\n").slice(0, 2000)).toBeDefined();
        expect(withResult).toContain(IN_THE_FILE);
        expect(withResult).toContain(REMEMBERED);
        expect(
            /disagree/.test(String(withResult)),
            "no request of the turn speaks of a disagreement",
        ).toBe(true);
    }, 900_000);
});
