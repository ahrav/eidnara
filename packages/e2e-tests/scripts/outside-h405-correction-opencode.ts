#!/usr/bin/env bun
/**
 * Outside seat h405 (use, usability; statement O2.5). A research script of the seat, on the seat's own branch: no gate
 * and no lane runs it. The walk of `outside-h405-correction.ts` in OpenCode: a typed correction of an agent's note by a
 * second named person, by its own person and by a session that names nobody, with every toast that each person's
 * server shows and every text that the session holds behind the turn.
 *
 *     cd packages/e2e-tests && H405_OUT=<file> bun scripts/outside-h405-correction-opencode.ts
 */

import { mkdirSync, mkdtempSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { disposeAll } from "../src/harness-primitives";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../src/opencode-runner/spawn";
import { awaitStore, untagged } from "../src/pi-runner/rust-fixture";
import { type HarnessHost, RustTestHarness } from "../src/rust-harness";
import { noteFixtureRoot, removeFixtureRoot } from "../src/rust-runner/fixture-root";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { DEFAULT_SCRIPTED_TOOL_USAGE } from "../src/scripted-tool-call";
import { git } from "../src/source-corpus/materialize";
import { awaitCapture, captureConfig, ScriptedModel } from "../src/statement-roads";

const OUT = process.env.H405_OUT ?? join(tmpdir(), "h405-correction-opencode.md");
const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;

const FIXES = [
    {
        typed: "The nightly build writes every log below the directory hz20 now, and no longer below hz02.",
        old: "hz02",
    },
    {
        typed: "Open every report for me in the viewer hz21 now, and no longer in hz01.",
        old: "hz01",
    },
    {
        typed: "The staging host of the project is named hz22 now, and no longer hz03.",
        old: "hz03",
    },
];

const lines: string[] = [
    "# Outside seat h405: a typed correction of an agent's note, in OpenCode",
    "",
];
const say = (label: string, text: string) =>
    lines.push(`**${label}**`, "", "~~~text", text, "~~~", "");
const roots: string[] = [];
const root = realpathSync(mkdtempSync(join(tmpdir(), "opencode-e2e-h405d-")));
roots.push(noteFixtureRoot(root));
const workdir = join(root, "work");
mkdirSync(workdir);
git(workdir, ["init", "-q"]);
const { plugin, daemon } = captureConfig(MODEL_REF);
const host = await HermeticHostStack.start({
    dataDir: join(root, "data"),
    fixtureBin: await buildDirectHostFixture(),
    startTimeoutMs: 120_000,
    daemonConfig: daemon,
});
const servers: RustTestHarness<HarnessHost>[] = [];
const ended = new AbortController();
type Command = { command(call: object): Promise<{ error?: unknown }> };
type Events = {
    event: {
        subscribe(call: object): Promise<{
            stream: AsyncIterable<{
                type?: string;
                properties?: { title?: string; message?: string };
            }>;
        }>;
    };
};
try {
    await awaitStore(host, workdir);
    const model = new ScriptedModel([]);
    const shared = {
        connectionFile: host.connectionFile,
        hostLog: () => host.hostLog(),
        stop: async () => {},
    };
    /** A server of its own for `who`, under `principal` or under no name. */
    const start = async (who: string, principal?: string) => {
        const env = { ...createIsolatedEnv(), workdir };
        roots.push(noteFixtureRoot(dirname(env.dataDir)));
        const server = await RustTestHarness.createWithHost(
            { env, eidnaraConfig: { ...plugin, ...(principal ? { principal } : {}) } },
            async () => shared,
        );
        servers.push(server);
        // Ahead of the lane's own extractor: the first matcher that answers a request is the one that counts.
        server.mock.addMatcher((body) => {
            const turns = (Array.isArray(body.messages) ? body.messages : []) as {
                role?: string;
                content?: unknown;
            }[];
            const last = turns.filter(({ role }) => role === "user").at(-1);
            const plain =
                typeof last?.content === "string"
                    ? last.content
                    : ((last?.content as { text?: string }[] | undefined) ?? [])
                          .map((part) => part.text ?? "")
                          .join("");
            const at = plain.indexOf("{");
            if (at < 0 || !plain.includes("existing_memories")) return null;
            let prompt: {
                messages?: { id: string; role: string; text: string }[];
                existing_memories?: Record<string, unknown>[];
            };
            try {
                prompt = JSON.parse(plain.slice(at));
            } catch {
                return null;
            }
            const messages = prompt.messages ?? [];
            const existing = prompt.existing_memories ?? [];
            const fix = FIXES.find(({ typed }) =>
                messages.some(({ text }) => text.includes(typed)),
            );
            if (!fix) return null;
            const target = existing.find(({ content }) => String(content).includes(fix.old));
            say(
                `the reading model is shown, beside the message \`${fix.typed}\`, these stored memories`,
                existing.map((memory) => JSON.stringify(memory)).join("\n") || "(none)",
            );
            const decisions = messages.map(({ id, role, text }) => ({
                message_id: id,
                memories: text.includes(fix.typed)
                    ? [
                          {
                              category: "PROJECT_RULES",
                              content: fix.typed,
                              quote: fix.typed,
                              speaker: role === "user" ? "user" : undefined,
                              ...(target ? { replaces: target.id } : {}),
                          },
                      ]
                    : [],
            }));
            return {
                text: JSON.stringify({ version: 1, decisions }),
                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
            };
        });
        model.install(server.mock);
        const toasts: string[] = [];
        const events = await (server.client as unknown as Events).event.subscribe({
            query: { directory: workdir },
            signal: ended.signal,
        });
        void (async () => {
            for await (const { type, properties } of events.stream)
                if (type === "tui.toast.show")
                    toasts.push(`[toast] ${properties?.title ?? ""}: ${properties?.message ?? ""}`);
        })().catch(() => undefined);
        const id = await server.createSession();
        const session = {
            id,
            mock: server.mock,
            prompt: (text: string) => server.sendPrompt(id, text),
        };
        const identity = {
            project_root: workdir,
            harness: "opencode",
            session: id,
            ...(principal ? { principal } : {}),
        };
        return {
            async tool(label: string, name: string, input: Record<string, unknown>) {
                const answer = untagged(
                    await model.call(session, name, input).catch((error) => String(error)),
                );
                say(`${who}'s agent, ${label}: \`${name} ${JSON.stringify(input)}\``, answer);
            },
            async type(text: string) {
                const from = toasts.length;
                await session.prompt(text);
                await awaitCapture(model, host, identity, session).catch((error) =>
                    toasts.push(`(the wait on capture ended: ${String(error).slice(0, 300)})`),
                );
                await session.prompt("What is left to do here?");
                await Bun.sleep(3_000);
                say(
                    `${who} types \`${text}\`; the toasts of the server up to the end of the next turn`,
                    toasts.slice(from).join("\n----\n") || "(none)",
                );
            },
            async list() {
                const body = {
                    command: "eidnara-memory-mark",
                    arguments: "list",
                    model: MODEL_REF,
                };
                const { error } = await (server.client.session as unknown as Command).command({
                    path: { id },
                    body,
                });
                const list = typeof error === "string" ? error : JSON.stringify(error);
                say(
                    `${who} types \`/eidnara-memory-mark list\``,
                    list.split("\n\n").slice(0, 3).join("\n\n"),
                );
            },
        };
    };
    const create = (content: string, more: Record<string, unknown> = {}) => ({
        action: "create",
        category: "PROJECT_RULES",
        content,
        ...more,
    });

    lines.push("## 1. mirel's agent writes two notes for the project and one for her", "");
    const mirel = await start("mirel", "mirel");
    await mirel.tool(
        "for the project",
        "eidnara_memory",
        create("The nightly build writes every log below the directory hz02.", {
            forProject: true,
        }),
    );
    await mirel.tool(
        "for the project",
        "eidnara_memory",
        create("The staging host of the project is named hz03.", { forProject: true }),
    );
    await mirel.tool(
        "nothing said",
        "eidnara_memory",
        create("Open every report for me in the viewer hz01."),
    );

    lines.push("## 2. tovik types a correction of the first note of the project's", "");
    const tovik = await start("tovik", "tovik");
    await tovik.type(FIXES[0]?.typed ?? "");
    await tovik.list();

    lines.push("## 3. mirel types a correction of her own note", "");
    await mirel.type(FIXES[1]?.typed ?? "");
    await mirel.list();

    lines.push(
        "## 4. A session that names nobody types a correction of the second note of the project's",
        "",
    );
    const nobody = await start("nobody");
    await nobody.type(FIXES[2]?.typed ?? "");
    await nobody.list();

    lines.push("## 5. What each named person lists at the end", "");
    await tovik.list();
    await mirel.list();
} finally {
    writeFileSync(OUT, `${lines.join("\n")}\n`);
    ended.abort();
    try {
        await disposeAll(servers);
    } finally {
        await host.stop();
    }
    for (const made of roots) removeFixtureRoot(made);
}
console.log(`written: ${OUT}`);
process.exit(0);
