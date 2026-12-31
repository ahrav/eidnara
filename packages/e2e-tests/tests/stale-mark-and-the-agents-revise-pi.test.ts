/**
 * Outside seat h395 (use, usability): a person's `mark_stale` on a note of the agent's, and the agent's next read and
 * revise of that note. It stands on the seat's own branch and belongs to no pull request.
 *
 * The README's section "A rule file beside memory" sends a person who changed the rule file to
 * `/eidnara-memory-mark list WORDS` and `/eidnara-memory-mark mark_stale <object_id>`. The memory found there is, in
 * the ordinary case, a note that the agent wrote with `eidnara_memory`. The mark's answer says "it no longer holds".
 * The agent's `get` of the note then gives its text with no word of the mark, and the agent's `revise` puts a new
 * version in its place that is not stale: the person's mark is gone, and neither is told.
 *
 * Real Pi in RPC mode over the fixture daemon for the person's commands; the agent's calls are the plugin's own tool
 * body, as an agent in OpenCode makes them.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync } from "node:fs";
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
import { createPiIsolatedEnv, detectPiPrereqs } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { git } from "../src/source-corpus/materialize";

const piPrereqs = detectPiPrereqs();
const active = rustPrereqs.ok && piPrereqs.ok;

const NOTE = "Run the linter before each commit.";
const REVISED = "Run the linter and the formatter before each commit.";
const HEADING = "## Eidnara Memory";

describe.skipIf(!active)("a person's mark_stale on a note of the agent's, in Pi", () => {
    let root: string | undefined;
    let workdir = "";
    let host: HermeticHostStack | undefined;
    let mock: MockProvider | undefined;
    let pi: PiRpcClient | undefined;
    let id = "";

    /** One call of the agent's memory tool, in a session of its own. */
    const agent = (
        session: string,
        call: string,
        action: "create" | "get" | "revise",
        args: object,
    ) => {
        if (!host) throw new Error("no daemon was started");
        const client = kernelClientResolver({ host: { connection_file: host.connectionFile } })({
            sessionId: session,
            projectRoot: workdir,
        });
        return executeEidnaraMemory({
            client,
            action,
            args: { ...args, action },
            identity: { sessionId: session, toolCallId: call },
            actor: "agent:opencode",
            disputeAdmitted: false,
        });
    };

    /** What Pi shows under Eidnara's heading for `line`, typed as a person types it: a notice, or an entry of the session. */
    const typed = async (line: string): Promise<string> => {
        if (!pi) throw new Error("Pi was not started");
        const isNotice = (event: PiRpcEvent) => String(event.message).startsWith(HEADING);
        const shown = pi.waitForEvent(
            (event: PiRpcEvent) =>
                isNotice(event) || JSON.stringify(event).includes(`${HEADING}: `),
            { timeoutMs: 120_000, label: line },
        );
        shown.catch(() => undefined);
        await pi.sendCommand("prompt", { message: line }, { timeoutMs: 120_000 });
        const event = await shown;
        if (isNotice(event)) return String(event.message);
        const text = JSON.stringify(event);
        const at = text.indexOf(HEADING);
        let until = at;
        while (until < text.length && text[until] !== '"') until += text[until] === "\\" ? 2 : 1;
        return JSON.parse(`"${text.slice(at, until)}"`);
    };

    beforeAll(async () => {
        root = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h395-"))));
        workdir = join(root, "work");
        mkdirSync(workdir);
        git(workdir, ["init", "-q"]);
        host = await HermeticHostStack.start({
            dataDir: join(root, "data"),
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
        });
        await awaitStore(host, workdir);
        id = createdId(
            await agent("ses-writes", "call-h395-1", "create", {
                content: NOTE,
                category: "PROJECT_RULES",
            }),
        );

        mock = new MockProvider();
        const { baseURL } = await mock.start();
        const env = { ...createPiIsolatedEnv(), workdir };
        noteFixtureRoot(env.baseDir);
        pi = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { host: { connection_file: host.connectionFile } },
        });
        await pi.start();
        // The person finds the note by a word of the changed line and marks it, as the section says.
        expect(await typed("/eidnara-memory-mark list linter")).toContain(`- ${id}\n`);
        const marked = await typed(`/eidnara-memory-mark mark_stale ${id}`);
        expect(marked).toContain("Applied");
        expect(marked).toContain("it no longer holds");
        expect(await typed("/eidnara-memory-mark list linter")).toContain(`- ${id}\n  stale, `);
    }, 900_000);

    afterAll(async () => {
        try {
            await pi?.shutdown();
        } finally {
            disconnectKernelTransports();
            try {
                await mock?.stop();
            } finally {
                await host?.stop();
            }
        }
        if (pi) removeFixtureRoot(pi.env.baseDir);
        if (root) removeFixtureRoot(root);
    });

    it("tells the agent that reads the note by its id that the person marked it stale", async () => {
        const got = await agent("ses-reads", "call-h395-2", "get", { objectIds: [id] });
        expect(got).toContain(NOTE);
        expect(got, got).toMatch(/stale/i);
    }, 300_000);

    it("keeps the person's mark behind the agent's revise of the note", async () => {
        let answer: string;
        try {
            answer = await agent("ses-revises", "call-h395-3", "revise", {
                objectId: id,
                content: REVISED,
            });
        } catch (refusal) {
            // A refusal that leaves the stale note as it is keeps the mark.
            answer = `Error: ${String(refusal)}`;
        }
        const listed = await typed("/eidnara-memory-mark list linter");
        const rows = listed.split("\n- ").slice(1);
        expect(rows, listed).toHaveLength(1);
        // The one memory with the word is listed as stale, whichever version of it stands.
        expect(rows[0], `the revise answered: ${answer}\n\n${listed}`).toContain("\n  stale, ");
    }, 300_000);
});
