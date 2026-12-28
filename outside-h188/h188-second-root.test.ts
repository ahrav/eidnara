/**
 * The outside seat h188's driver, no part of the product: what a route at a second project root does to a Pi session
 * with folded history at a first root, under the same session id.
 *
 * It stands on the tree's own end-to-end stack, as `tests/other-root-reads-pi.test.ts` does: the direct-host fixture
 * over a store seeded with a folded session, that session opened in a Pi agent session with the built Pi extension at
 * the first root, and routes of the stack's own client at the second root. It prints one line a step, `H188-E2E`, and
 * appends it to the file that `H188_E2E_OUT` names. It asserts nothing of an answer.
 *
 * Run, from `packages/e2e-tests`, with the plugins built and Node.js 24 first on `PATH`:
 *   cp ../../outside-h188/h188-second-root.test.ts tests/
 *   EIDNARA_H188_PASS_RULE=off H188_E2E_OUT=/path/e2e.txt bun test tests/h188-second-root.test.ts --timeout 900000
 */
import { expect, it } from "bun:test";
import { appendFileSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";

import { buildBinaries, openPiSession, startFixture } from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs } from "../src/pi-runner/spawn";
import { detectRustModePrereqs } from "../src/rust-runner/hermetic-host";

const SESSION = "pi-first-root";
const OUT = process.env.H188_E2E_OUT;
const MODE = process.env.EIDNARA_H188_SESSION_NAMES ? "names" : (process.env.EIDNARA_H188_PASS_RULE ?? "rule");

function say(line: string) {
    console.log(`H188-E2E [${MODE}] ${line}`);
    if (OUT) appendFileSync(OUT, `[${MODE}] ${line}\n`);
}

it("a second root's calls on a folded Pi session of a first root", async () => {
    const rust = detectRustModePrereqs();
    const pi = detectPiPrereqs();
    expect(`${rust.skipReason ?? ""}${pi.skipReason ?? ""}`).toBe("");
    const binaries = await buildBinaries();
    const fixture = await startFixture(binaries, [SESSION]);
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    mkdirSync(rootB, { recursive: true });
    const first = await openPiSession(fixture.root, fixture.stack, SESSION, rootA);
    const own = { project_root: rootA, harness: "pi", session: SESSION };
    const other = { project_root: rootB, harness: "pi", session: SESSION };
    const ask = async (identity: typeof own, body: Record<string, unknown>) => {
        try {
            return await fixture.stack.contextRequest(identity, body);
        } catch (error) {
            const refused = error as { code?: string; message?: string };
            return { h188_refused: `${refused.code}: ${refused.message}`.slice(0, 160) };
        }
    };
    const brief = (answer: Record<string, unknown>) => JSON.stringify(answer).slice(0, 220);
    const status = { method: "session.status", session_id: SESSION, include_history_segments_after_seq: -1 };
    const held = async (identity: typeof own) => {
        const answer = await ask(identity, status);
        if (answer.h188_refused) return `refused ${answer.h188_refused}`;
        const served = (answer.history_segments as { content: string }[] | undefined) ?? [];
        const bytes = served.reduce((sum, segment) => sum + segment.content.length, 0);
        return `history_segment_count=${answer.history_segment_count}, ${served.length} segment(s) served with ${bytes} characters of content, row_version=${answer.row_version}`;
    };
    try {
        // The first pass of the real Pi session forms the session's lineage on the first root.
        await first.harness.session.prompt("in the first project");
        say(`the first root's own status, behind a turn of its Pi session: ${await held(own)}`);
        say(`the second root's session.status, ahead of any pass: ${await held(other)}`);
        const todo = '[{"content":"mail the heron ledger to globex","status":"in_progress","priority":"high"}]';
        const set = { method: "todo_state.set", session_id: SESSION, state_json: todo, owner_message_id: "m1" };
        say(`the second root's todo_state.set, ahead of any pass: ${brief(await ask(other, set))}`);
        say(`the second root's session.flush, ahead of any pass: ${brief(await ask(other, { method: "session.flush", session_id: SESSION }))}`);
        say(`the first root's own status then: ${await held(own)}`);
        const message = { role: "user", content: "Please tidy the README headings.", timestamp: 1_700_000_000_000 };
        const pass = {
            kind: "transform",
            boundary: null,
            base_revision: "base-h188",
            serializer_profile: "pi",
            session_id: SESSION,
            render_config: "config-1",
            messages: [],
            native_messages: [{ type: "message", id: "9f8e7d6c", parentId: null, message }],
        };
        const passed = await ask(other, pass);
        const word = passed.h188_refused
            ? `refused ${passed.h188_refused}`
            : `status=${passed.status} committed=${passed.committed} action=${passed.action}`;
        say(`the second root's pass of another conversation (one Pi row of its own): ${word}`);
        say(`the first root's own status then: ${await held(own)}`);
        say(`the second root's session.status then: ${await held(other)}`);
        const deleted = await ask(other, { method: "session.delete", session_id: SESSION });
        say(`the second root's session.delete: ${brief(deleted)}`);
        say(`the first root's own status then: ${await held(own)}`);
    } finally {
        await first.close().catch(() => undefined);
        await fixture.stack.stop();
        rmSync(fixture.root, { recursive: true, force: true });
    }
}, 900_000);

/**
 * A first Pi session at a first root takes a turn and is closed; a second Pi session is opened at a second root with
 * a home, a configuration and a session file of its own, under the first's session id, with words of its own and
 * either the first's message ids (`same`) or ids of its own (`own`). It takes a turn.
 */
async function secondPiSession(ids: "same" | "own") {
    const { MESSAGES, pluginModules, userConfig, writeTextSession } = await import("../src/pi-runner/rust-fixture");
    const { readFileSync, writeFileSync } = await import("node:fs");
    const binaries = await buildBinaries();
    const fixture = await startFixture(binaries, [SESSION]);
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    mkdirSync(rootB, { recursive: true });
    const own = { project_root: rootA, harness: "pi", session: SESSION };
    const status = { method: "session.status", session_id: SESSION, include_history_segments_after_seq: -1 };
    const read = async () => {
        try {
            const answer = await fixture.stack.contextRequest(own, status);
            return ((answer.history_segments as { content: string }[] | undefined) ?? []).map((segment) => segment.content);
        } catch (error) {
            say(`[${ids} ids] the first root's status is refused: ${(error as { message?: string }).message}`);
            return [];
        }
    };
    const saved = process.env.XDG_CONFIG_HOME;
    try {
        const first = await openPiSession(fixture.root, fixture.stack, SESSION, rootA);
        await first.harness.session.prompt("in the first project");
        const contents = await read();
        const sentFirst = JSON.stringify(first.harness.requests.at(-1)?.messages ?? []);
        const inFirst = contents.filter((content) => sentFirst.includes(JSON.stringify(content).slice(1, -1)));
        say(`[${ids} ids] the first Pi session's provider request holds ${inFirst.length} of its ${contents.length} history segments' contents; one begins ${JSON.stringify((contents[0] ?? "").slice(0, 70))}`);
        await first.close();

        const home = join(fixture.root, "second");
        const modules = await pluginModules();
        const configHome = join(home, `${SESSION}-config`);
        userConfig(configHome, fixture.stack.connectionFile);
        const file = join(home, `${SESSION}.jsonl`);
        writeTextSession(file, SESSION, rootB, MESSAGES);
        const renamed = (id: string | null) => (id === null || ids === "same" ? id : id.replace(/^m/, "x"));
        const rows = readFileSync(file, "utf8").trimEnd().split("\n").map((line) => {
            const row = JSON.parse(line);
            if (row.type !== "message") return line;
            const text = `globex line ${row.id} holds nothing of acme`;
            if (typeof row.message.content === "string") row.message.content = text;
            else for (const part of row.message.content) if (part.type === "text") part.text = text;
            row.id = renamed(row.id);
            row.parentId = renamed(row.parentId);
            return JSON.stringify(row);
        });
        writeFileSync(file, `${rows.join("\n")}\n`);
        process.env.XDG_CONFIG_HOME = configHome;
        modules.extension.__test.clearPiEidnaraActive();
        const notices: string[] = [];
        const harness = await modules.agent.createTestAgentSession({
            cwd: rootB,
            extensionFactories: [modules.extension.default],
            sessionManager: modules.agent.openSessionFile(file, rootB),
            contextWindow: 1_000_000,
            ui: { notify: (message: string, kind?: string) => void notices.push(`${kind ?? "info"}: ${message}`) },
        });
        try {
            await harness.session.prompt("in the second project");
            const sent = JSON.stringify(harness.requests.at(-1)?.messages ?? []);
            const given = contents.filter((content) => sent.includes(JSON.stringify(content).slice(1, -1)));
            const characters = given.reduce((sum, content) => sum + content.length, 0);
            const lines = sent.split("globex line").length - 1;
            say(`[${ids} ids] the second Pi session's provider request (${sent.length} characters, ${harness.requests.length} request(s)) holds ${given.length} of the first root's ${contents.length} history segments' contents (${characters} characters) and ${lines} of its own lines`);
            say(`[${ids} ids] the second Pi session was shown ${notices.length} notice(s): ${JSON.stringify(notices).slice(0, 600)}`);
            const after = await read();
            say(`[${ids} ids] the first root's status then serves ${after.length} history segment(s)`);
        } finally {
            await harness.dispose();
        }
    } finally {
        if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = saved;
        await fixture.stack.stop();
        rmSync(fixture.root, { recursive: true, force: true });
    }
}

it("a second Pi session at a second root, the first's session id and message ids, words of its own", () => secondPiSession("same"), 900_000);

it("a second Pi session at a second root, the first's session id, message ids and words of its own", () => secondPiSession("own"), 900_000);

/**
 * The same with OpenCode's plugin: its transform adapter (`createRustModeTransform`), as the tree's own folding test
 * drives it, at a first root and then at a second root under the first's session id, with words of its own and
 * either the first's message ids or ids of its own. No `opencode` process runs.
 */
async function secondOpenCodeSession(ids: "same" | "own") {
    const { BASE_MS, MESSAGES, openCodeTranscript, pluginModules, textOf } = await import("../src/pi-runner/rust-fixture");
    const session = "oc-first-root";
    const binaries = await buildBinaries();
    const fixture = await startFixture(binaries, [session]);
    const rootA = join(fixture.root, "a", "proj");
    const rootB = join(fixture.root, "b", "proj");
    mkdirSync(rootA, { recursive: true });
    mkdirSync(rootB, { recursive: true });
    const modules = await pluginModules();
    const open = (project: string) => {
        const client = modules.transport.createHostModuleClient(fixture.stack.connectionFile);
        const contextUsageMap = new modules.maps.BoundedSessionMap(8);
        contextUsageMap.set(session, {
            usage: { percentage: 0, inputTokens: 0 },
            updatedAt: BASE_MS + MESSAGES * 1_000,
            lastResponseTime: BASE_MS + MESSAGES * 1_000,
        });
        const transform = modules.adapter.createRustModeTransform(
            {
                client: {
                    app: { agents: async () => ({ data: [] }) },
                    session: { get: async () => ({ data: { directory: project } }) },
                },
                contextUsageMap,
                clearReasoningAge: 50,
                cacheTtl: "5m",
                directory: project,
                sessionDirectoryBySession: new Map(),
                isSubagentSession: () => false,
                systemPromptHashFor: () => "",
            },
            { moduleClient: client, projectRoot: project },
        );
        return { transform, client };
    };
    const own = { project_root: rootA, harness: "opencode", session };
    const status = { method: "session.status", session_id: session, include_history_segments_after_seq: -1 };
    const read = async () => {
        try {
            const answer = await fixture.stack.contextRequest(own, status);
            return ((answer.history_segments as { content: string }[] | undefined) ?? []).map((segment) => segment.content);
        } catch (error) {
            say(`[opencode, ${ids} ids] the first root's status is refused: ${(error as { message?: string }).message}`);
            return [];
        }
    };
    const holds = (served: string, contents: string[]) => contents.filter((content) => served.includes(JSON.stringify(content).slice(1, -1)));
    try {
        const first = open(rootA);
        const outA = { messages: openCodeTranscript(session, MESSAGES + 1) };
        await first.transform.run(session, outA);
        first.client.disconnect();
        const contents = await read();
        const servedA = JSON.stringify(outA.messages.map(textOf));
        say(`[opencode, ${ids} ids] the first session's served window holds ${holds(servedA, contents).length} of its ${contents.length} history segments' contents`);

        const second = open(rootB);
        const transcript = openCodeTranscript(session, MESSAGES + 1).map((message: { info: { id: string }; parts: { id: string; text: string }[] }) => {
            const number = message.info.id.slice(1);
            if (ids === "own") message.info.id = `x${number}`;
            for (const part of message.parts) {
                if (ids === "own") part.id = `q${number}`;
                part.text = `globex line ${number} holds nothing of acme`;
            }
            return message;
        });
        const outB = { messages: transcript };
        let failed = "";
        try {
            await second.transform.run(session, outB);
        } catch (error) {
            failed = String((error as { message?: string }).message ?? error).slice(0, 200);
        }
        second.client.disconnect();
        const servedB = JSON.stringify(outB.messages.map(textOf));
        const given = holds(servedB, contents);
        const characters = given.reduce((sum, content) => sum + content.length, 0);
        say(`[opencode, ${ids} ids] the second session's served window (${servedB.length} characters, ${outB.messages.length} messages${failed ? `, the run threw: ${failed}` : ""}) holds ${given.length} of the first root's ${contents.length} history segments' contents (${characters} characters) and ${servedB.split("globex line").length - 1} of its own lines`);
        const after = await read();
        say(`[opencode, ${ids} ids] the first root's status then serves ${after.length} history segment(s)`);
    } finally {
        await fixture.stack.stop();
        rmSync(fixture.root, { recursive: true, force: true });
    }
}

it("a second OpenCode session at a second root, the first's session id and message ids, words of its own", () => secondOpenCodeSession("same"), 900_000);

it("a second OpenCode session at a second root, the first's session id, message ids and words of its own", () => secondOpenCodeSession("own"), 900_000);
