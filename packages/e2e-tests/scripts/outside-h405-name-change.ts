#!/usr/bin/env bun
/**
 * Outside seat h405 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The README's road for sharing a rule ("state it in a new session with the name taken out") taken
 * in one Pi process: the name leaves the user file, `/new` opens the next session, and the agent is asked to remember a
 * preference. It writes down what the model is told of `eidnara_memory` in each session, what the tool answers, and
 * what a second named person then finds. Then the other way round: a Pi started with no name, a name set, `/new`.
 *
 *     cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-name-change.ts
 */

import { mkdirSync, mkdtempSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore, untagged } from "../src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "../src/pi-runner/spawn";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { git } from "../src/source-corpus/materialize";
import { captureConfig, ScriptedModel } from "../src/statement-roads";

const OUT = process.env.H405_OUT ?? join(tmpdir(), "h405-name-change-pi.md");
const TURN = { timeoutMs: 180_000 };

const lines: string[] = [
    "# Outside seat h405: the name changed under one Pi process, and the agent's note",
    "",
];
const say = (label: string, text: string) =>
    lines.push(`**${label}**`, "", "~~~text", text, "~~~", "");
const roots: string[] = [];
const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h405n-")));
roots.push(noteFixtureRoot(root));
const workdir = join(root, "work");
mkdirSync(workdir);
git(workdir, ["init", "-q"]);
const { plugin, daemon } = captureConfig("anthropic/claude-haiku-4-5");
const host = await HermeticHostStack.start({
    dataDir: join(root, "data"),
    fixtureBin: await buildDirectHostFixture(),
    startTimeoutMs: 120_000,
    daemonConfig: daemon,
});
const mock = new MockProvider();
const started: PiRpcClient[] = [];
try {
    await awaitStore(host, workdir);
    const { baseURL } = await mock.start();
    const model = new ScriptedModel([]);
    model.install(mock);
    const connection = { host: { connection_file: host.connectionFile } };
    /** A Pi of its own home, started under `principal` or under no name. */
    const start = async (who: string, principal?: string) => {
        const env = { ...createPiIsolatedEnv(), workdir };
        roots.push(noteFixtureRoot(env.baseDir));
        const pi = new PiRpcClient({
            env,
            mockProviderURL: baseURL,
            eidnaraConfig: { ...plugin, ...(principal ? { principal } : {}), ...connection },
        });
        started.push(pi);
        await pi.start();
        const file = join(env.configDir, "eidnara", "eidnara.jsonc");
        const session = {
            get id() {
                return "";
            },
            mock,
            async prompt(message: string) {
                const end = pi.waitForEvent(({ type }) => type === "agent_end", {
                    ...TURN,
                    label: message,
                });
                end.catch(() => undefined);
                requireSuccessfulResponse(await pi.sendCommand("prompt", { message }, TURN));
                await end;
            },
        };
        return {
            /** Writes the user file with `name`, or with none. */
            names(name?: string) {
                const { principal: _, ...rest } = JSON.parse(readFileSync(file, "utf8"));
                writeFileSync(file, JSON.stringify(name ? { ...rest, principal: name } : rest));
                lines.push(
                    `- ${who} ${name ? `sets "principal": "${name}" in` : "takes the name out of"} the user file.`,
                    "",
                );
            },
            async newSession() {
                requireSuccessfulResponse(await pi.sendCommand("new_session"));
                lines.push(`- ${who} types \`/new\`.`, "");
            },
            /** The name line of `/eidnara-status`. */
            async status() {
                const shown = pi.waitForEvent(
                    (event) =>
                        event.type === "extension_ui_request" &&
                        String(event.message).startsWith("## Eidnara Status"),
                    { label: "status" },
                );
                void pi
                    .sendCommand("prompt", { message: "/eidnara-status" })
                    .catch(() => undefined);
                const name =
                    /^Name: .*$/m.exec(String((await shown).message))?.[0] ?? "(no Name line)";
                say(`${who} types \`/eidnara-status\`; its line on the name`, name);
            },
            /** One tool call of the agent, and what the session's model was told of the tool in that request. */
            async tool(label: string, name: string, input: Record<string, unknown>) {
                const before = mock.requests().length;
                const answer = untagged(
                    await model.call(session, name, input).catch((error) => String(error)),
                );
                const offered = mock
                    .requests()
                    .slice(before)
                    .flatMap(({ body }) =>
                        Array.isArray(body.tools) ? (body.tools as Record<string, unknown>[]) : [],
                    )
                    .find((tool) => tool.name === "eidnara_memory");
                const schema = JSON.stringify(offered?.input_schema ?? {});
                const description = String(offered?.description ?? "");
                const told = /Where this session's route names the user[^\n]*/.exec(
                    description,
                )?.[0];
                say(
                    `what ${who}'s model is told of \`eidnara_memory\` in this session's request`,
                    `${told ?? "(the description has no sentence on a session that names the user)"}\n${/"forProject":\{/.test(schema) ? "the schema has forProject" : "the schema has no forProject"}`,
                );
                say(`${who}'s agent, ${label}: \`${name} ${JSON.stringify(input)}\``, answer);
                return answer;
            },
            stop: () => pi.shutdown(),
        };
    };
    const create = (content: string, more: Record<string, unknown> = {}) => ({
        action: "create",
        category: "PROJECT_RULES",
        content,
        ...more,
    });

    lines.push("## 1. Started as mirel; the name is taken out; `/new`", "");
    const mirel = await start("mirel", "mirel");
    await mirel.status();
    await mirel.tool(
        "remember this (nothing said), under her name",
        "eidnara_memory",
        create("Open every report for me in the viewer hy01."),
    );
    mirel.names();
    await mirel.newSession();
    await mirel.status();
    await mirel.tool(
        "remember this (nothing said), as the description tells for a preference of the user's",
        "eidnara_memory",
        create("Address me as Captain Zarnok in every answer hy02."),
    );
    await mirel.stop();
    const tovik = await start("tovik", "tovik");
    await tovik.tool("search", "eidnara_search", { query: "hy01" });
    await tovik.tool("search", "eidnara_search", { query: "hy02" });
    await tovik.stop();

    lines.push("## 2. Started with no name; a name is set; `/new`", "");
    const late = await start("the person who sets a name late");
    await late.status();
    late.names("orsol");
    await late.newSession();
    await late.status();
    await late.tool(
        "remember this for the project, by a member that the schema may not show",
        "eidnara_memory",
        create("The release notes are written in the file hy03.", { forProject: true }),
    );
    await late.tool(
        "remember this (nothing said)",
        "eidnara_memory",
        create("Keep my scratch files below the directory hy04."),
    );
    await late.stop();
    const reader = await start("tovik", "tovik");
    await reader.tool("search", "eidnara_search", { query: "hy03" });
    await reader.tool("search", "eidnara_search", { query: "hy04" });
    await reader.stop();
} finally {
    writeFileSync(OUT, `${lines.join("\n")}\n`);
    try {
        for (const pi of started) await pi.shutdown().catch(() => undefined);
        await mock.stop();
    } finally {
        await host.stop();
    }
    for (const made of roots) removeFixtureRoot(made);
}
console.log(`written: ${OUT}`);
process.exit(0);
